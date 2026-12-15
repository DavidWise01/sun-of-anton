//! SPARK-004: persistent signed governance receipt custody.
//! A trusted single-writer directory is assumed. Reviewer signature proves
//! control of the configured Ed25519 key, not legal role or entitlement authority.
//! Human governance and external retention of the returned Pin remain separate.

#[cfg(unix)]
pub mod persistent {
    use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};
    use sha2::{Digest, Sha256};
    use std::{
        fs::{self, OpenOptions},
        io::{self, Read, Write},
        path::{Path, PathBuf},
    };

    pub const LIMIT: usize = 1024;
    pub const RECEIPT_SIZE: usize = 218;
    const DOMAIN: &[u8; 8] = b"SPARK004";
    pub type Receipt = [u8; RECEIPT_SIZE];

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct Pin {
        pub count: usize,
        pub head: [u8; 32],
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    #[repr(u8)]
    pub enum Decision {
        Advance = 1,
        ReturnForCorrection = 2,
        Decline = 3,
        Defer = 4,
    }

    impl TryFrom<u8> for Decision {
        type Error = io::Error;
        fn try_from(value: u8) -> Result<Self, Self::Error> {
            match value {
                1 => Ok(Self::Advance),
                2 => Ok(Self::ReturnForCorrection),
                3 => Ok(Self::Decline),
                4 => Ok(Self::Defer),
                _ => Err(invalid()),
            }
        }
    }

    fn invalid() -> io::Error {
        io::Error::new(io::ErrorKind::InvalidData, "SPARK-004 custody mismatch")
    }

    fn receipt_path(root: &Path, sequence: u64) -> PathBuf {
        root.join("receipts").join(format!("{sequence:020}.receipt"))
    }

    fn challenge_path(root: &Path, challenge: &[u8; 32]) -> PathBuf {
        let name = challenge.iter().map(|b| format!("{b:02x}")).collect::<String>();
        root.join("challenges").join(name)
    }

    fn sync_dir(path: &Path) -> io::Result<()> {
        fs::File::open(path)?.sync_all()
    }

    fn ensure_store(root: &Path) -> io::Result<()> {
        if !root.exists() {
            fs::create_dir_all(root)?;
            sync_dir(root.parent().unwrap_or_else(|| Path::new(".")))?;
        }
        if !fs::symlink_metadata(root)?.file_type().is_dir() {
            return Err(invalid());
        }
        for name in ["receipts", "challenges"] {
            let path = root.join(name);
            if !path.exists() {
                fs::create_dir(&path)?;
                sync_dir(root)?;
            }
            if !fs::symlink_metadata(&path)?.file_type().is_dir() {
                return Err(invalid());
            }
        }
        Ok(())
    }

    pub fn initialize(root: &Path) -> io::Result<Pin> {
        ensure_store(root)?;
        observe(root, None)
    }

    fn reviewer_from(receipt: &Receipt) -> Result<VerifyingKey, io::Error> {
        let bytes: [u8; 32] = receipt[48..80].try_into().map_err(|_| invalid())?;
        VerifyingKey::from_bytes(&bytes).map_err(|_| invalid())
    }

    fn receipt_hash(receipt: &Receipt) -> [u8; 32] {
        Sha256::digest(receipt).into()
    }

    fn make_receipt(
        sequence: u64,
        proposal: [u8; 32],
        challenge: [u8; 32],
        decision: Decision,
        reason_code: u8,
        tick: u64,
        previous: [u8; 32],
        key: &SigningKey,
    ) -> Receipt {
        let mut receipt = [0u8; RECEIPT_SIZE];
        receipt[..8].copy_from_slice(DOMAIN);
        receipt[8..16].copy_from_slice(&sequence.to_be_bytes());
        receipt[16..48].copy_from_slice(&proposal);
        receipt[48..80].copy_from_slice(key.verifying_key().as_bytes());
        receipt[80..112].copy_from_slice(&challenge);
        receipt[112] = decision as u8;
        receipt[113] = reason_code;
        receipt[114..122].copy_from_slice(&tick.to_be_bytes());
        receipt[122..154].copy_from_slice(&previous);
        let signature = key.sign(&receipt[..154]);
        receipt[154..].copy_from_slice(&signature.to_bytes());
        receipt
    }

    pub fn verify_receipt(receipt: &Receipt, trusted: &VerifyingKey) -> bool {
        if &receipt[..8] != DOMAIN || receipt[16..48] == [0; 32]
            || receipt[80..112] == [0; 32] || receipt[113] == 0
            || Decision::try_from(receipt[112]).is_err()
            || receipt[48..80] != trusted.as_bytes()[..]
        {
            return false;
        }
        let Ok(signature_bytes) = <[u8; 64]>::try_from(&receipt[154..]) else {
            return false;
        };
        let signature = Signature::from_bytes(&signature_bytes);
        trusted.verify_strict(&receipt[..154], &signature).is_ok()
    }

    fn read_receipt(path: &Path, trusted: &VerifyingKey) -> io::Result<Receipt> {
        let metadata = fs::symlink_metadata(path)?;
        if !metadata.file_type().is_file() || metadata.len() != RECEIPT_SIZE as u64 {
            return Err(invalid());
        }
        let mut bytes = Vec::with_capacity(RECEIPT_SIZE);
        fs::File::open(path)?.take((RECEIPT_SIZE + 1) as u64).read_to_end(&mut bytes)?;
        let receipt: Receipt = bytes.try_into().map_err(|_| invalid())?;
        if !verify_receipt(&receipt, trusted) {
            return Err(invalid());
        }
        Ok(receipt)
    }

    fn scan_receipts(root: &Path, trusted: &VerifyingKey) -> io::Result<Vec<Receipt>> {
        ensure_store(root)?;
        let mut files = Vec::new();
        for entry in fs::read_dir(root.join("receipts"))? {
            let entry = entry?;
            if !entry.file_type()?.is_file() { return Err(invalid()); }
            let name = entry.file_name().into_string().map_err(|_| invalid())?;
            if name.len() != 28 || !name.ends_with(".receipt")
                || !name[..20].bytes().all(|b| b.is_ascii_digit())
            {
                return Err(invalid());
            }
            let sequence: u64 = name[..20].parse().map_err(|_| invalid())?;
            files.push((sequence, entry.path()));
        }
        files.sort_by_key(|(sequence, _)| *sequence);
        if files.len() > LIMIT { return Err(invalid()); }
        let mut receipts = Vec::with_capacity(files.len());
        let mut previous = [0u8; 32];
        let mut last_tick = 0u64;
        let mut proposals = std::collections::BTreeSet::new();
        let mut challenges = std::collections::BTreeSet::new();
        for (index, (sequence, path)) in files.into_iter().enumerate() {
            let expected = index as u64 + 1;
            if sequence != expected { return Err(invalid()); }
            let receipt = read_receipt(&path, trusted)?;
            let seq = u64::from_be_bytes(receipt[8..16].try_into().map_err(|_| invalid())?);
            let tick = u64::from_be_bytes(receipt[114..122].try_into().map_err(|_| invalid())?);
            let proposal: [u8; 32] = receipt[16..48].try_into().map_err(|_| invalid())?;
            let challenge: [u8; 32] = receipt[80..112].try_into().map_err(|_| invalid())?;
            let prior: [u8; 32] = receipt[122..154].try_into().map_err(|_| invalid())?;
            if seq != expected || prior != previous || tick <= last_tick
                || !proposals.insert(proposal) || !challenges.insert(challenge)
            {
                return Err(invalid());
            }
            previous = receipt_hash(&receipt);
            last_tick = tick;
            receipts.push(receipt);
        }
        Ok(receipts)
    }

    fn pin_of(receipts: &[Receipt]) -> Pin {
        Pin {
            count: receipts.len(),
            head: receipts.last().map(receipt_hash).unwrap_or([0; 32]),
        }
    }

    fn verify_challenge_markers(
        root: &Path,
        receipts: &[Receipt],
        allow_one_orphan: bool,
        trusted: &VerifyingKey,
    ) -> io::Result<Option<Receipt>> {
        let mut expected = std::collections::BTreeMap::new();
        for receipt in receipts {
            let challenge: [u8; 32] = receipt[80..112].try_into().map_err(|_| invalid())?;
            expected.insert(challenge, *receipt);
        }
        let mut orphan = None;
        let mut found = 0usize;
        for entry in fs::read_dir(root.join("challenges"))? {
            let entry = entry?;
            if !entry.file_type()?.is_file() { return Err(invalid()); }
            let name = entry.file_name().into_string().map_err(|_| invalid())?;
            if name.len() != 64 || !name.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)) {
                return Err(invalid());
            }
            let mut raw = Vec::new();
            fs::File::open(entry.path())?.take((RECEIPT_SIZE + 1) as u64).read_to_end(&mut raw)?;
            let receipt: Receipt = raw.try_into().map_err(|_| invalid())?;
            if !verify_receipt(&receipt, trusted) { return Err(invalid()); }
            let challenge: [u8; 32] = receipt[80..112].try_into().map_err(|_| invalid())?;
            let expected_name = challenge.iter().map(|b| format!("{b:02x}")).collect::<String>();
            if name != expected_name { return Err(invalid()); }
            match expected.get(&challenge) {
                Some(existing) if existing == &receipt => { found += 1; }
                Some(_) => return Err(invalid()),
                None => {
                    if !allow_one_orphan || orphan.is_some() { return Err(invalid()); }
                    orphan = Some(receipt);
                }
            }
        }
        if found != receipts.len() { return Err(invalid()); }
        Ok(orphan)
    }

    pub fn observe(root: &Path, trusted: Option<&VerifyingKey>) -> io::Result<Pin> {
        ensure_store(root)?;
        let receipts_dir = root.join("receipts");
        let mut files = Vec::new();
        for entry in fs::read_dir(&receipts_dir)? {
            let entry = entry?;
            if !entry.file_type()?.is_file() { return Err(invalid()); }
            files.push(entry.path());
        }
        if files.is_empty() {
            if fs::read_dir(root.join("challenges"))?.next().is_some() { return Err(invalid()); }
            return Ok(Pin { count: 0, head: [0; 32] });
        }
        let key = trusted.ok_or_else(invalid)?;
        let receipts = scan_receipts(root, key)?;
        if verify_challenge_markers(root, &receipts, false, key)?.is_some() { return Err(invalid()); }
        Ok(pin_of(&receipts))
    }

    fn write_new(path: &Path, bytes: &[u8]) -> io::Result<()> {
        let mut file = OpenOptions::new().write(true).create_new(true).open(path)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        drop(file);
        if fs::read(path)? != bytes { return Err(invalid()); }
        sync_dir(path.parent().ok_or_else(invalid)?)?;
        Ok(())
    }

    pub fn append(
        root: &Path,
        expected: Pin,
        proposal: [u8; 32],
        challenge: [u8; 32],
        decision: Decision,
        reason_code: u8,
        review_tick: u64,
        key: &SigningKey,
    ) -> io::Result<(Pin, Receipt)> {
        ensure_store(root)?;
        let trusted = key.verifying_key();
        if observe(root, Some(&trusted))? != expected || expected.count >= LIMIT
            || proposal == [0; 32] || challenge == [0; 32] || reason_code == 0
        {
            return Err(invalid());
        }
        let receipts = scan_receipts(root, &trusted)?;
        let next_tick = receipts.last().map(|r| u64::from_be_bytes(r[114..122].try_into().unwrap())).unwrap_or(0);
        if review_tick <= next_tick || receipts.iter().any(|r| r[16..48] == proposal) {
            return Err(invalid());
        }
        let receipt = make_receipt(
            (expected.count + 1) as u64,
            proposal,
            challenge,
            decision,
            reason_code,
            review_tick,
            expected.head,
            key,
        );
        // Consume the challenge first. An interrupted write burns the challenge;
        // recover() can promote exactly one complete orphan marker, never retry it.
        write_new(&challenge_path(root, &challenge), &receipt)?;
        write_new(&receipt_path(root, (expected.count + 1) as u64), &receipt)?;
        sync_dir(&root.join("receipts"))?;
        let next = observe(root, Some(&trusted))?;
        Ok((next, receipt))
    }

    pub fn recover(root: &Path, retained: Pin, trusted: &VerifyingKey) -> io::Result<Pin> {
        if retained.count > LIMIT { return Err(invalid()); }
        ensure_store(root)?;
        let receipts = scan_receipts(root, trusted)?;
        if receipts.len() < retained.count || receipts.len() > retained.count + 1 {
            return Err(invalid());
        }
        if pin_of(&receipts[..retained.count]) != retained { return Err(invalid()); }
        let orphan = verify_challenge_markers(root, &receipts, true, trusted)?;
        if let Some(receipt) = orphan {
            if receipts.len() != retained.count { return Err(invalid()); }
            let sequence = u64::from_be_bytes(receipt[8..16].try_into().map_err(|_| invalid())?);
            let prior: [u8; 32] = receipt[122..154].try_into().map_err(|_| invalid())?;
            let tick = u64::from_be_bytes(receipt[114..122].try_into().map_err(|_| invalid())?);
            let previous_tick = receipts.last().map(|r| u64::from_be_bytes(r[114..122].try_into().unwrap())).unwrap_or(0);
            let proposal: [u8; 32] = receipt[16..48].try_into().map_err(|_| invalid())?;
            if sequence != (retained.count + 1) as u64 || prior != retained.head || tick <= previous_tick
                || receipts.iter().any(|existing| existing[16..48] == proposal)
            {
                return Err(invalid());
            }
            let path = receipt_path(root, sequence);
            write_new(&path, &receipt)?;
            sync_dir(&root.join("receipts"))?;
        } else if receipts.len() == retained.count {
            return Ok(retained);
        }
        observe(root, Some(trusted))
    }

    /// Verify a receipt against the root-authority-signed reviewer lifecycle
    /// at the receipt's own logical review tick.
    pub fn verify_receipt_with_registry(
        receipt: &Receipt,
        registry_root: &Path,
        authority: &VerifyingKey,
        registry_pin: crate::spark_authority::persistent::Pin,
    ) -> bool {
        if crate::spark_authority::persistent::observe_registry(registry_root,authority).map(|s|s.pin).ok()!=Some(registry_pin) {
            return false;
        }
        if &receipt[..8] != DOMAIN || receipt[16..48] == [0;32]
            || receipt[80..112] == [0;32] || receipt[113] == 0
            || Decision::try_from(receipt[112]).is_err()
        { return false; }
        let Ok(reviewer)=reviewer_from(receipt) else { return false; };
        let tick=u64::from_be_bytes(receipt[114..122].try_into().unwrap());
        let Ok(active)=crate::spark_authority::persistent::key_active_at(
            registry_root, authority,
            crate::spark_authority::persistent::Role::Reviewer,
            &reviewer, tick
        ) else { return false; };
        if !active { return false; }
        let Ok(sig_bytes)=<[u8;64]>::try_from(&receipt[154..]) else { return false; };
        reviewer.verify_strict(&receipt[..154], &Signature::from_bytes(&sig_bytes)).is_ok()
    }

    fn read_registered_receipt(path:&Path,registry_root:&Path,authority:&VerifyingKey,registry_pin:crate::spark_authority::persistent::Pin)->io::Result<Receipt>{
        let metadata=fs::symlink_metadata(path)?;
        if !metadata.file_type().is_file() || metadata.len()!=RECEIPT_SIZE as u64 { return Err(invalid()); }
        let mut raw=Vec::with_capacity(RECEIPT_SIZE);
        fs::File::open(path)?.take((RECEIPT_SIZE+1) as u64).read_to_end(&mut raw)?;
        let receipt:Receipt=raw.try_into().map_err(|_|invalid())?;
        if !verify_receipt_with_registry(&receipt,registry_root,authority,registry_pin){return Err(invalid())}
        Ok(receipt)
    }

    fn scan_registered_receipts(root:&Path,registry_root:&Path,authority:&VerifyingKey,registry_pin:crate::spark_authority::persistent::Pin)->io::Result<Vec<Receipt>>{
        ensure_store(root)?;
        let mut files=Vec::new();
        for entry in fs::read_dir(root.join("receipts"))?{
            let entry=entry?;
            if !entry.file_type()?.is_file(){return Err(invalid())}
            let name=entry.file_name().into_string().map_err(|_|invalid())?;
            if name.len()!=28||!name.ends_with(".receipt")||!name[..20].bytes().all(|b|b.is_ascii_digit()){return Err(invalid())}
            let seq:u64=name[..20].parse().map_err(|_|invalid())?;
            files.push((seq,entry.path()));
        }
        files.sort_by_key(|x|x.0);
        if files.len()>LIMIT{return Err(invalid())}
        let mut out=Vec::new();let mut previous=[0u8;32];let mut last_tick=0u64;
        let mut proposals=std::collections::BTreeSet::new();let mut challenges=std::collections::BTreeSet::new();
        for (i,(seq,path)) in files.into_iter().enumerate(){
            let expected=i as u64+1;if seq!=expected{return Err(invalid())}
            let r=read_registered_receipt(&path,registry_root,authority,registry_pin)?;
            let actual=u64::from_be_bytes(r[8..16].try_into().unwrap());
            let tick=u64::from_be_bytes(r[114..122].try_into().unwrap());
            let proposal:[u8;32]=r[16..48].try_into().unwrap();
            let challenge:[u8;32]=r[80..112].try_into().unwrap();
            let prior:[u8;32]=r[122..154].try_into().unwrap();
            if actual!=expected||prior!=previous||tick<=last_tick||!proposals.insert(proposal)||!challenges.insert(challenge){return Err(invalid())}
            previous=receipt_hash(&r);last_tick=tick;out.push(r);
        }
        Ok(out)
    }

    fn verify_registered_challenge_markers(
        root:&Path,registry_root:&Path,receipts:&[Receipt],allow_one_orphan:bool,authority:&VerifyingKey,registry_pin:crate::spark_authority::persistent::Pin
    )->io::Result<Option<Receipt>>{
        let mut expected=std::collections::BTreeMap::new();
        for r in receipts{let c:[u8;32]=r[80..112].try_into().unwrap();expected.insert(c,*r);}
        let mut orphan=None;let mut found=0usize;
        for entry in fs::read_dir(root.join("challenges"))?{
            let entry=entry?;if !entry.file_type()?.is_file(){return Err(invalid())}
            let name=entry.file_name().into_string().map_err(|_|invalid())?;
            if name.len()!=64||!name.bytes().all(|b|b.is_ascii_digit()||(b'a'..=b'f').contains(&b)){return Err(invalid())}
            let mut raw=Vec::new();fs::File::open(entry.path())?.take((RECEIPT_SIZE+1) as u64).read_to_end(&mut raw)?;
            let r:Receipt=raw.try_into().map_err(|_|invalid())?;
            if !verify_receipt_with_registry(&r,registry_root,authority,registry_pin){return Err(invalid())}
            let c:[u8;32]=r[80..112].try_into().unwrap();
            let expected_name=c.iter().map(|b|format!("{b:02x}")).collect::<String>();
            if name!=expected_name{return Err(invalid())}
            match expected.get(&c){
                Some(existing) if existing==&r=>found+=1,
                Some(_)=>return Err(invalid()),
                None=>{if !allow_one_orphan||orphan.is_some(){return Err(invalid())}orphan=Some(r);}
            }
        }
        if found!=receipts.len(){return Err(invalid())}
        Ok(orphan)
    }

    pub fn observe_with_registry(root:&Path,registry_root:&Path,authority:&VerifyingKey,registry_pin:crate::spark_authority::persistent::Pin)->io::Result<Pin>{
        ensure_store(root)?;
        if crate::spark_authority::persistent::observe_registry(registry_root,authority)?.pin!=registry_pin{return Err(invalid())}
        let receipts=scan_registered_receipts(root,registry_root,authority,registry_pin)?;
        if verify_registered_challenge_markers(root,registry_root,&receipts,false,authority,registry_pin)?.is_some(){return Err(invalid())}
        Ok(pin_of(&receipts))
    }

    pub fn append_with_registry(
        root:&Path,registry_root:&Path,expected:Pin,proposal:[u8;32],challenge:[u8;32],
        registry_pin:crate::spark_authority::persistent::Pin,decision:Decision,reason_code:u8,review_tick:u64,key:&SigningKey,authority:&VerifyingKey
    )->io::Result<(Pin,Receipt)>{
        ensure_store(root)?;
        if observe_with_registry(root,registry_root,authority,registry_pin)?!=expected||expected.count>=LIMIT
            ||proposal==[0;32]||challenge==[0;32]||reason_code==0
            ||review_tick<=crate::spark_authority::persistent::latest_event_tick(registry_root,authority)?
            ||!crate::spark_authority::persistent::key_active_at(
                registry_root,authority,crate::spark_authority::persistent::Role::Reviewer,
                &key.verifying_key(),review_tick
            )? {return Err(invalid())}
        let receipts=scan_registered_receipts(root,registry_root,authority,registry_pin)?;
        let last=receipts.last().map(|r|u64::from_be_bytes(r[114..122].try_into().unwrap())).unwrap_or(0);
        if review_tick<=last||receipts.iter().any(|r|r[16..48]==proposal){return Err(invalid())}
        let r=make_receipt((expected.count+1) as u64,proposal,challenge,decision,reason_code,review_tick,expected.head,key);
        write_new(&challenge_path(root,&challenge),&r)?;
        write_new(&receipt_path(root,(expected.count+1) as u64),&r)?;
        sync_dir(&root.join("receipts"))?;
        let next=observe_with_registry(root,registry_root,authority,registry_pin)?;
        Ok((next,r))
    }

    pub fn recover_with_registry(
        root:&Path,registry_root:&Path,retained:Pin,registry_pin:crate::spark_authority::persistent::Pin,authority:&VerifyingKey
    )->io::Result<Pin>{
        if retained.count>LIMIT{return Err(invalid())}
        ensure_store(root)?;
        if crate::spark_authority::persistent::observe_registry(registry_root,authority)?.pin!=registry_pin{return Err(invalid())}
        let receipts=scan_registered_receipts(root,registry_root,authority,registry_pin)?;
        if receipts.len()<retained.count||receipts.len()>retained.count+1{return Err(invalid())}
        if pin_of(&receipts[..retained.count])!=retained{return Err(invalid())}
        let orphan=verify_registered_challenge_markers(root,registry_root,&receipts,true,authority,registry_pin)?;
        if let Some(r)=orphan{
            if receipts.len()!=retained.count{return Err(invalid())}
            let seq=u64::from_be_bytes(r[8..16].try_into().unwrap());
            let prior:[u8;32]=r[122..154].try_into().unwrap();
            let tick=u64::from_be_bytes(r[114..122].try_into().unwrap());
            let last=receipts.last().map(|x|u64::from_be_bytes(x[114..122].try_into().unwrap())).unwrap_or(0);
            let proposal:[u8;32]=r[16..48].try_into().unwrap();
            if seq!=(retained.count+1) as u64||prior!=retained.head||tick<=last
                ||receipts.iter().any(|x|x[16..48]==proposal){return Err(invalid())}
            write_new(&receipt_path(root,seq),&r)?;
            sync_dir(&root.join("receipts"))?;
        }else if receipts.len()==retained.count{return Ok(retained)}
        observe_with_registry(root,registry_root,authority,registry_pin)
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use std::time::{SystemTime, UNIX_EPOCH};

        fn base() -> PathBuf {
            std::env::temp_dir().join(format!(
                "spark004-{}-{}",
                std::process::id(),
                SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()
            ))
        }

        #[test]
        fn persistent_signed_chain_and_reopen() {
            let dir = base();
            let key = SigningKey::from_bytes(&[41; 32]);
            let p0 = initialize(&dir).unwrap();
            let (p1, r1) = append(&dir, p0, [1;32], [11;32], Decision::Advance, 1, 10, &key).unwrap();
            let (p2, r2) = append(&dir, p1, [2;32], [12;32], Decision::ReturnForCorrection, 2, 20, &key).unwrap();
            assert_eq!(p2.count, 2);
            assert!(verify_receipt(&r1, &key.verifying_key()));
            assert!(verify_receipt(&r2, &key.verifying_key()));
            assert_eq!(observe(&dir, Some(&key.verifying_key())).unwrap(), p2);
            assert_eq!(recover(&dir, p1, &key.verifying_key()).unwrap(), p2);
            fs::remove_dir_all(dir).unwrap();
        }

        #[test]
        fn one_use_challenge_replay_and_wrong_key_rejected() {
            let dir = base();
            let key = SigningKey::from_bytes(&[42; 32]);
            let wrong = SigningKey::from_bytes(&[43; 32]);
            let p0 = initialize(&dir).unwrap();
            let (p1, _) = append(&dir, p0, [1;32], [21;32], Decision::Defer, 1, 1, &key).unwrap();
            assert!(append(&dir, p0, [2;32], [22;32], Decision::Defer, 1, 2, &key).is_err());
            assert!(append(&dir, p1, [2;32], [21;32], Decision::Defer, 1, 2, &key).is_err());
            assert!(observe(&dir, Some(&wrong.verifying_key())).is_err());
            fs::remove_dir_all(dir).unwrap();
        }

        #[test]
        fn signature_mutation_and_marker_mutation_detected() {
            let dir = base();
            let key = SigningKey::from_bytes(&[44; 32]);
            let p0 = initialize(&dir).unwrap();
            let (p1, receipt) = append(&dir, p0, [1;32], [31;32], Decision::Decline, 2, 1, &key).unwrap();
            let path = receipt_path(&dir, 1);
            let mut bad = receipt;
            bad[200] ^= 1;
            fs::write(&path, bad).unwrap();
            assert!(observe(&dir, Some(&key.verifying_key())).is_err());
            assert_ne!(p1.head, [0;32]);
            fs::remove_dir_all(dir).unwrap();
        }

        #[test]
        fn recover_one_complete_challenge_marker_after_interrupted_receipt_write() {
            let dir = base();
            let key = SigningKey::from_bytes(&[45; 32]);
            let p0 = initialize(&dir).unwrap();
            let receipt = make_receipt(1, [1;32], [41;32], Decision::Advance, 1, 10, p0.head, &key);
            write_new(&challenge_path(&dir, &[41;32]), &receipt).unwrap();
            let recovered = recover(&dir, p0, &key.verifying_key()).unwrap();
            assert_eq!(recovered.count, 1);
            assert_eq!(observe(&dir, Some(&key.verifying_key())).unwrap(), recovered);
            fs::remove_dir_all(dir).unwrap();
        }

        #[test]
        fn recovery_rejects_orphan_for_already_reviewed_proposal() {
            let dir = base();
            let key = SigningKey::from_bytes(&[47; 32]);
            let p0 = initialize(&dir).unwrap();
            let (p1, _) = append(&dir, p0, [1;32], [61;32], Decision::Advance, 1, 10, &key).unwrap();
            let duplicate = make_receipt(2, [1;32], [62;32], Decision::Defer, 2, 20, p1.head, &key);
            write_new(&challenge_path(&dir, &[62;32]), &duplicate).unwrap();
            assert!(recover(&dir, p1, &key.verifying_key()).is_err());
            fs::remove_dir_all(dir).unwrap();
        }

        #[test]
        fn multiple_reviewers_share_one_chain_and_historical_receipts_survive_revocation() {
            use crate::spark_authority::persistent::{Action,Role,observe_registry,append_key_event};
            let base=base();let registry=base.join("reviewer-registry");let journal=base.join("multi-reviewer-journal");
            let root=SigningKey::from_bytes(&[71;32]);let first=SigningKey::from_bytes(&[72;32]);let second=SigningKey::from_bytes(&[73;32]);
            let mut rp=observe_registry(&registry,&root.verifying_key()).unwrap().pin;
            rp=append_key_event(&registry,rp,Action::Enroll,Role::Reviewer,&first.verifying_key(),10,&root).unwrap();
            let old_registry_pin=rp;
            let p0=initialize(&journal).unwrap();
            let (p1,first_receipt)=append_with_registry(&journal,&registry,p0,[1;32],[11;32],rp,Decision::Advance,1,15,&first,&root.verifying_key()).unwrap();
            rp=append_key_event(&registry,rp,Action::Enroll,Role::Reviewer,&second.verifying_key(),20,&root).unwrap();
            rp=append_key_event(&registry,rp,Action::Revoke,Role::Reviewer,&first.verifying_key(),30,&root).unwrap();
            let (p2,_)=append_with_registry(&journal,&registry,p1,[2;32],[12;32],rp,Decision::Defer,2,35,&second,&root.verifying_key()).unwrap();
            assert_eq!(p2.count,2);
            assert!(verify_receipt_with_registry(&first_receipt,&registry,&root.verifying_key(),rp));
            assert!(observe_with_registry(&journal,&registry,&root.verifying_key(),old_registry_pin).is_err());
            assert_eq!(observe_with_registry(&journal,&registry,&root.verifying_key(),rp).unwrap(),p2);
            assert!(append_with_registry(&journal,&registry,p2,[3;32],[13;32],rp,Decision::Advance,1,40,&first,&root.verifying_key()).is_err());
            assert_eq!(recover_with_registry(&journal,&registry,p2,rp,&root.verifying_key()).unwrap(),p2);
            assert!(verify_receipt_with_registry(&read_receipt(&receipt_path(&journal,1),&first.verifying_key()).unwrap(),&registry,&root.verifying_key(),rp));
            assert_eq!(observe_registry(&registry,&root.verifying_key()).unwrap().pin,rp);
            fs::remove_dir_all(base).unwrap();
        }

        #[test]
        fn rejects_receipt_from_key_not_enrolled_at_its_review_tick() {
            use crate::spark_authority::persistent::{Action,Role,observe_registry,append_key_event};
            let base=base();let registry=base.join("reviewer-registry");let journal=base.join("journal");
            let root=SigningKey::from_bytes(&[74;32]);let reviewer=SigningKey::from_bytes(&[75;32]);
            let p=observe_registry(&registry,&root.verifying_key()).unwrap().pin;
            let registry_pin=append_key_event(&registry,p,Action::Enroll,Role::Reviewer,&reviewer.verifying_key(),20,&root).unwrap();
            let pin=initialize(&journal).unwrap();
            assert!(append_with_registry(&journal,&registry,pin,[4;32],[14;32],registry_pin,Decision::Advance,1,19,&reviewer,&root.verifying_key()).is_err());
            let outsider=SigningKey::from_bytes(&[78;32]);
            assert!(append_with_registry(&journal,&registry,pin,[5;32],[15;32],registry_pin,Decision::Advance,1,21,&outsider,&root.verifying_key()).is_err());
            assert_eq!(observe_with_registry(&journal,&registry,&root.verifying_key(),registry_pin).unwrap(),pin);
            fs::remove_dir_all(base).unwrap();
        }

        #[test]
        fn external_pin_and_mutated_history_rejected() {
            let dir = base();
            let key = SigningKey::from_bytes(&[46; 32]);
            let p0 = initialize(&dir).unwrap();
            let (p1, _) = append(&dir, p0, [1;32], [51;32], Decision::Advance, 1, 10, &key).unwrap();
            assert!(recover(&dir, p0, &key.verifying_key()).is_ok());
            assert!(recover(&dir, Pin{count:0,head:[9;32]}, &key.verifying_key()).is_err());
            assert!(recover(&dir, Pin{count:LIMIT + 1,head:[0;32]}, &key.verifying_key()).is_err());
            assert_eq!(observe(&dir, Some(&key.verifying_key())).unwrap(), p1);
            fs::remove_dir_all(dir).unwrap();
        }
    }
}
