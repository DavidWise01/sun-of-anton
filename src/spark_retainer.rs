//! SPARK-005R4: independent retainer acknowledgements.
//! Each signed retainer record binds the reviewer-registry, review-journal and
//! witness-log pins. This proves key-signed retention receipts, not physical
//! separation or external-host independence.

#[cfg(unix)]
pub mod persistent {
    use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};
    use sha2::{Digest, Sha256};
    use std::{
        collections::BTreeSet,
        fs::{self, OpenOptions},
        io::{self, Read, Write},
        path::{Path, PathBuf},
    };
    use crate::{
        spark_authority::persistent::{self as authority, Pin as AuthorityPin, Role},
        spark_custody::persistent::Pin as CustodyPin,
    };

    pub const RETAINER_RECORD_SIZE:usize=304;
    pub const LIMIT:usize=1024;
    const DOMAIN:&[u8;8]=b"SPKRET01";

    #[derive(Clone,Copy,Debug,PartialEq,Eq)]
    pub struct RetainerPin{pub count:usize,pub head:[u8;32]}

    #[derive(Clone,Debug,PartialEq,Eq)]
    pub struct RetainerReceipt{
        pub sequence:u64,
        pub review_pin:CustodyPin,
        pub registry_pin:AuthorityPin,
        pub witness_pin:AuthorityPin,
        pub retainer_key:[u8;32],
        pub tick:u64,
        pub challenge:[u8;32],
        pub previous_hash:[u8;32],
        pub bytes:[u8;RETAINER_RECORD_SIZE],
    }

    fn invalid()->io::Error{io::Error::new(io::ErrorKind::InvalidData,"SPARK-005R4 retainer custody mismatch")}
    fn digest(bytes:&[u8])->[u8;32]{Sha256::digest(bytes).into()}
    fn sync_dir(path:&Path)->io::Result<()>{fs::File::open(path)?.sync_all()}
    fn ensure(root:&Path)->io::Result<()>{
        if !root.exists(){fs::create_dir_all(root)?;sync_dir(root.parent().unwrap_or(Path::new(".")))?;}
        if !fs::symlink_metadata(root)?.file_type().is_dir(){return Err(invalid())}
        for n in ["records","challenges"]{let p=root.join(n);if !p.exists(){fs::create_dir(&p)?;sync_dir(root)?;}if !fs::symlink_metadata(p)?.file_type().is_dir(){return Err(invalid())}}
        Ok(())
    }
    fn record_path(root:&Path,n:u64)->PathBuf{root.join("records").join(format!("{n:020}.ret"))}
    fn challenge_path(root:&Path,c:&[u8;32])->PathBuf{root.join("challenges").join(c.iter().map(|b|format!("{b:02x}")).collect::<String>())}
    fn write_new(path:&Path,bytes:&[u8])->io::Result<()>{
        let mut f=OpenOptions::new().write(true).create_new(true).open(path)?;
        f.write_all(bytes)?;f.sync_all()?;drop(f);
        if fs::read(path)?.as_slice()!=bytes{return Err(invalid())}
        sync_dir(path.parent().ok_or_else(invalid)?)?;Ok(())
    }
    fn review_fields(pin:CustodyPin)->(u64,[u8;32]){(pin.count as u64,pin.head)}
    fn auth_fields(pin:AuthorityPin)->(u64,[u8;32]){(pin.count as u64,pin.head)}
    fn parse(bytes:[u8;RETAINER_RECORD_SIZE])->RetainerReceipt{
        RetainerReceipt{
            sequence:u64::from_be_bytes(bytes[8..16].try_into().unwrap()),
            review_pin:CustodyPin{count:u64::from_be_bytes(bytes[16..24].try_into().unwrap()) as usize,head:bytes[24..56].try_into().unwrap()},
            registry_pin:AuthorityPin{count:u64::from_be_bytes(bytes[56..64].try_into().unwrap()) as usize,head:bytes[64..96].try_into().unwrap()},
            witness_pin:AuthorityPin{count:u64::from_be_bytes(bytes[96..104].try_into().unwrap()) as usize,head:bytes[104..136].try_into().unwrap()},
            retainer_key:bytes[136..168].try_into().unwrap(),
            tick:u64::from_be_bytes(bytes[168..176].try_into().unwrap()),
            challenge:bytes[176..208].try_into().unwrap(),
            previous_hash:bytes[208..240].try_into().unwrap(),
            bytes,
        }
    }
    fn make(
        seq:u64,review:CustodyPin,registry:AuthorityPin,witness:AuthorityPin,
        key:&SigningKey,tick:u64,challenge:[u8;32],previous:[u8;32]
    )->[u8;RETAINER_RECORD_SIZE]{
        let mut b=[0u8;RETAINER_RECORD_SIZE];b[..8].copy_from_slice(DOMAIN);b[8..16].copy_from_slice(&seq.to_be_bytes());
        let (n,h)=review_fields(review);b[16..24].copy_from_slice(&n.to_be_bytes());b[24..56].copy_from_slice(&h);
        let (n,h)=auth_fields(registry);b[56..64].copy_from_slice(&n.to_be_bytes());b[64..96].copy_from_slice(&h);
        let (n,h)=auth_fields(witness);b[96..104].copy_from_slice(&n.to_be_bytes());b[104..136].copy_from_slice(&h);
        b[136..168].copy_from_slice(key.verifying_key().as_bytes());b[168..176].copy_from_slice(&tick.to_be_bytes());
        b[176..208].copy_from_slice(&challenge);b[208..240].copy_from_slice(&previous);
        let sig=key.sign(&b[..240]);b[240..].copy_from_slice(&sig.to_bytes());b
    }

    fn verify_one(
        bytes:&[u8;RETAINER_RECORD_SIZE],registry_root:&Path,root_authority:&VerifyingKey
    )->io::Result<RetainerReceipt>{
        if &bytes[..8]!=DOMAIN{return Err(invalid())}
        let r=parse(*bytes);
        if r.review_pin.count>LIMIT||r.registry_pin.count>LIMIT||r.witness_pin.count>LIMIT
            ||r.challenge==[0;32]||r.retainer_key==[0;32]||r.tick==0{return Err(invalid())}
        let registry_at_tick=authority::pin_at_tick(registry_root,root_authority,r.tick)?;
        if registry_at_tick!=r.registry_pin{return Err(invalid())}
        let key=VerifyingKey::from_bytes(&r.retainer_key).map_err(|_|invalid())?;
        if !authority::key_active_at(registry_root,root_authority,Role::Retainer,&key,r.tick)?{return Err(invalid())}
        let sig=Signature::from_bytes(bytes[240..].try_into().unwrap());
        key.verify_strict(&bytes[..240],&sig).map_err(|_|invalid())?;
        Ok(r)
    }

    fn scan_with_orphan(
        root:&Path,registry_root:&Path,root_authority:&VerifyingKey,allow_one_orphan:bool
    )->io::Result<(Vec<RetainerReceipt>,Option<RetainerReceipt>)>{
        ensure(root)?;
        let mut files=Vec::new();
        for entry in fs::read_dir(root.join("records"))?{
            let entry=entry?;
            if !entry.file_type()?.is_file(){return Err(invalid())}
            let name=entry.file_name().into_string().map_err(|_|invalid())?;
            if name.len()!=24||!name.ends_with(".ret")||!name[..20].bytes().all(|b|b.is_ascii_digit()){return Err(invalid())}
            let seq:u64=name[..20].parse().map_err(|_|invalid())?;
            files.push((seq,entry.path()));
        }
        files.sort_by_key(|x|x.0);
        if files.len()>LIMIT{return Err(invalid())}
        let mut out=Vec::new();
        let mut prior=[0u8;32];
        let mut last_tick=0u64;
        let mut challenges=BTreeSet::new();
        let mut identities=BTreeSet::new();
        for (i,(seq,path)) in files.into_iter().enumerate(){
            let expected=i as u64+1;
            if seq!=expected{return Err(invalid())}
            let mut raw=Vec::new();
            fs::File::open(path)?.take((RETAINER_RECORD_SIZE+1) as u64).read_to_end(&mut raw)?;
            let bytes:[u8;RETAINER_RECORD_SIZE]=raw.try_into().map_err(|_|invalid())?;
            let r=verify_one(&bytes,registry_root,root_authority)?;
            let mut identity=Vec::with_capacity(152);
            identity.extend_from_slice(&r.retainer_key);
            identity.extend_from_slice(&(r.review_pin.count as u64).to_be_bytes());
            identity.extend_from_slice(&r.review_pin.head);
            identity.extend_from_slice(&(r.registry_pin.count as u64).to_be_bytes());
            identity.extend_from_slice(&r.registry_pin.head);
            identity.extend_from_slice(&(r.witness_pin.count as u64).to_be_bytes());
            identity.extend_from_slice(&r.witness_pin.head);
            if r.sequence!=expected||r.previous_hash!=prior||r.tick<=last_tick
                ||!challenges.insert(r.challenge)||!identities.insert(digest(&identity)){return Err(invalid())}
            prior=digest(&bytes);
            last_tick=r.tick;
            out.push(r);
        }

        let mut expected_markers=std::collections::BTreeMap::new();
        for r in &out{expected_markers.insert(r.challenge,r.bytes);}
        let mut orphan:Option<RetainerReceipt>=None;
        let mut found=0usize;
        for entry in fs::read_dir(root.join("challenges"))?{
            let entry=entry?;
            if !entry.file_type()?.is_file(){return Err(invalid())}
            let name=entry.file_name().into_string().map_err(|_|invalid())?;
            if name.len()!=64||!name.bytes().all(|b|b.is_ascii_digit()||(b'a'..=b'f').contains(&b)){return Err(invalid())}
            let mut raw=Vec::new();
            fs::File::open(entry.path())?.take((RETAINER_RECORD_SIZE+1) as u64).read_to_end(&mut raw)?;
            let bytes:[u8;RETAINER_RECORD_SIZE]=raw.try_into().map_err(|_|invalid())?;
            let r=verify_one(&bytes,registry_root,root_authority)?;
            let expected_name=r.challenge.iter().map(|b|format!("{b:02x}")).collect::<String>();
            if name!=expected_name{return Err(invalid())}
            match expected_markers.get(&r.challenge){
                Some(existing) if existing==&bytes=>{found+=1;}
                Some(_)=>return Err(invalid()),
                None=>{
                    if !allow_one_orphan||orphan.is_some(){return Err(invalid())}
                    let expected_sequence=(out.len()+1) as u64;
                    let previous=out.last().map(|x|digest(&x.bytes)).unwrap_or([0;32]);
                    let previous_tick=out.last().map(|x|x.tick).unwrap_or(0);
                    let mut identity=Vec::with_capacity(144);
                    identity.extend_from_slice(&r.retainer_key);
                    identity.extend_from_slice(&(r.review_pin.count as u64).to_be_bytes());
                    identity.extend_from_slice(&r.review_pin.head);
                    identity.extend_from_slice(&(r.registry_pin.count as u64).to_be_bytes());
                    identity.extend_from_slice(&r.registry_pin.head);
                    identity.extend_from_slice(&(r.witness_pin.count as u64).to_be_bytes());
                    identity.extend_from_slice(&r.witness_pin.head);
                    if r.sequence!=expected_sequence||r.previous_hash!=previous||r.tick<=previous_tick
                        ||identities.contains(&digest(&identity)){return Err(invalid())}
                    orphan=Some(r);
                }
            }
        }
        if found!=out.len(){return Err(invalid())}
        let marker_count=fs::read_dir(root.join("challenges"))?.count();
        let allowed_markers=out.len()+if orphan.is_some(){1}else{0};
        if marker_count!=allowed_markers{return Err(invalid())}
        Ok((out,orphan))
    }

    fn scan(root:&Path,registry_root:&Path,root_authority:&VerifyingKey)->io::Result<Vec<RetainerReceipt>>{
        let (entries,orphan)=scan_with_orphan(root,registry_root,root_authority,false)?;
        if orphan.is_some(){return Err(invalid())}
        Ok(entries)
    }

    fn pin_of(entries:&[RetainerReceipt])->RetainerPin{
        RetainerPin{count:entries.len(),head:entries.last().map(|r|digest(&r.bytes)).unwrap_or([0;32])}
    }

    /// Recover at most one complete, signed challenge marker that was durably
    /// consumed before its numbered receipt file was committed. Partial markers,
    /// multiple orphans, stale pins and competing successors fail closed.
    pub fn recover(
        root:&Path,registry_root:&Path,root_authority:&VerifyingKey,
        retained:RetainerPin,current_registry_pin:AuthorityPin
    )->io::Result<RetainerPin>{
        if retained.count>LIMIT||authority::observe_registry(registry_root,root_authority)?.pin!=current_registry_pin{
            return Err(invalid())
        }
        let (entries,orphan)=scan_with_orphan(root,registry_root,root_authority,true)?;
        if entries.len()<retained.count||entries.len()>retained.count+1{
            return Err(invalid())
        }
        if pin_of(&entries[..retained.count])!=retained{return Err(invalid())}
        if let Some(r)=orphan{
            if entries.len()!=retained.count{return Err(invalid())}
            let expected=(retained.count+1) as u64;
            if r.sequence!=expected||r.previous_hash!=retained.head
                ||r.tick<=entries.last().map(|x|x.tick).unwrap_or(0){return Err(invalid())}
            write_new(&record_path(root,expected),&r.bytes)?;
            sync_dir(&root.join("records"))?;
        }else if entries.len()==retained.count{
            return Ok(retained)
        }
        let recovered=observe(root,registry_root,root_authority,current_registry_pin)?;
        if recovered.count<retained.count||recovered.count>retained.count+1{return Err(invalid())}
        Ok(recovered)
    }

    pub fn observe(
        root:&Path,registry_root:&Path,root_authority:&VerifyingKey,current_registry_pin:AuthorityPin
    )->io::Result<RetainerPin>{
        if authority::observe_registry(registry_root,root_authority)?.pin!=current_registry_pin{return Err(invalid())}
        let receipts=scan(root,registry_root,root_authority)?;
        Ok(RetainerPin{count:receipts.len(),head:receipts.last().map(|r|digest(&r.bytes)).unwrap_or([0;32])})
    }

    pub fn append(
        root:&Path,registry_root:&Path,root_authority:&VerifyingKey,expected:RetainerPin,
        review_pin:CustodyPin,registry_pin:AuthorityPin,witness_pin:AuthorityPin,
        challenge:[u8;32],tick:u64,key:&SigningKey
    )->io::Result<(RetainerPin,RetainerReceipt)>{
        ensure(root)?;
        if expected.count>=LIMIT||challenge==[0;32]||review_pin.count>LIMIT||witness_pin.count>LIMIT
            ||observe(root,registry_root,root_authority,registry_pin)?!=expected
            ||authority::pin_at_tick(registry_root,root_authority,tick)?!=registry_pin
            ||tick<=authority::latest_event_tick(registry_root,root_authority)?
            ||!authority::key_active_at(registry_root,root_authority,Role::Retainer,&key.verifying_key(),tick)?{return Err(invalid())}
        let entries=scan(root,registry_root,root_authority)?;
        if entries.last().is_some_and(|r|tick<=r.tick)
            ||entries.iter().any(|r|r.review_pin==review_pin&&r.registry_pin==registry_pin&&r.witness_pin==witness_pin&&r.retainer_key==*key.verifying_key().as_bytes()){
            return Err(invalid())
        }
        let bytes=make((expected.count+1) as u64,review_pin,registry_pin,witness_pin,key,tick,challenge,expected.head);
        write_new(&challenge_path(root,&challenge),&bytes)?;
        write_new(&record_path(root,(expected.count+1) as u64),&bytes)?;
        let next=observe(root,registry_root,root_authority,registry_pin)?;
        Ok((next,parse(bytes)))
    }

    pub fn verify_quorum(
        root:&Path,registry_root:&Path,root_authority:&VerifyingKey,
        current_registry_pin:AuthorityPin,review_pin:CustodyPin,witness_pin:AuthorityPin,required:usize
    )->io::Result<Vec<[u8;32]>>{
        if required<2||authority::observe_registry(registry_root,root_authority)?.pin!=current_registry_pin{return Err(invalid())}
        let entries=scan(root,registry_root,root_authority)?;let mut distinct=BTreeSet::new();
        for r in entries{
            if r.review_pin==review_pin&&r.registry_pin==current_registry_pin&&r.witness_pin==witness_pin{
                distinct.insert(r.retainer_key);
            }
        }
        if distinct.len()<required{return Err(invalid())}
        Ok(distinct.into_iter().collect())
    }

    #[cfg(test)]
    mod tests{
        use super::*;
        use crate::spark_authority::persistent::{Action,append_key_event,observe_registry};
        use ed25519_dalek::SigningKey;
        use std::{fs,time::{SystemTime,UNIX_EPOCH}};
        fn base()->PathBuf{std::env::temp_dir().join(format!("sparkret-{}-{}",std::process::id(),SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()))}
        fn setup()->(PathBuf,PathBuf,SigningKey,SigningKey,SigningKey,AuthorityPin){
            let b=base();let keys=b.join("keys");let log=b.join("retainers");let root=SigningKey::from_bytes(&[111;32]);let r1=SigningKey::from_bytes(&[112;32]);let r2=SigningKey::from_bytes(&[113;32]);
            let p=observe_registry(&keys,&root.verifying_key()).unwrap().pin;
            let p=append_key_event(&keys,p,Action::Enroll,Role::Retainer,&r1.verifying_key(),10,&root).unwrap();
            let p=append_key_event(&keys,p,Action::Enroll,Role::Retainer,&r2.verifying_key(),20,&root).unwrap();
            (keys,log,root,r1,r2,p)
        }
        #[test]fn signed_retainer_acks_bind_all_three_upstream_pins_and_reopen(){
            let (keys,log,root,r1,r2,rp)=setup();let review=CustodyPin{count:7,head:[7;32]};let witness=AuthorityPin{count:2,head:[8;32]};
            let p0=observe(&log,&keys,&root.verifying_key(),rp).unwrap();
            let (p1,_)=append(&log,&keys,&root.verifying_key(),p0,review,rp,witness,[1;32],30,&r1).unwrap();
            let (p2,_)=append(&log,&keys,&root.verifying_key(),p1,review,rp,witness,[2;32],40,&r2).unwrap();
            assert_eq!(p2.count,2);assert_eq!(observe(&log,&keys,&root.verifying_key(),rp).unwrap(),p2);
            assert_eq!(verify_quorum(&log,&keys,&root.verifying_key(),rp,review,witness,2).unwrap().len(),2);
            fs::remove_dir_all(keys.parent().unwrap()).unwrap();
        }
        #[test]fn rejects_missing_retainer_stale_registry_and_single_key_quorum(){
            let (keys,log,root,r1,_r2,rp)=setup();let review=CustodyPin{count:1,head:[1;32]};let witness=AuthorityPin{count:1,head:[2;32]};
            let p=observe(&log,&keys,&root.verifying_key(),rp).unwrap();
            assert!(append(&log,&keys,&root.verifying_key(),p,review,rp,witness,[3;32],30,&SigningKey::from_bytes(&[114;32])).is_err());
            assert!(observe(&log,&keys,&root.verifying_key(),AuthorityPin{count:0,head:[0;32]}).is_err());
            assert!(verify_quorum(&log,&keys,&root.verifying_key(),AuthorityPin{count:0,head:[0;32]},review,witness,2).is_err());
            let (p,_)=append(&log,&keys,&root.verifying_key(),p,review,rp,witness,[4;32],30,&r1).unwrap();
            assert!(verify_quorum(&log,&keys,&root.verifying_key(),rp,review,witness,2).is_err());
            assert_eq!(p.count,1);fs::remove_dir_all(keys.parent().unwrap()).unwrap();
        }
        #[test]fn rejects_wrong_upstream_pins_replayed_challenges_and_backdated_ticks(){
            let (keys,log,root,r1,_r2,rp)=setup();let review=CustodyPin{count:3,head:[3;32]};let witness=AuthorityPin{count:1,head:[4;32]};
            let p=observe(&log,&keys,&root.verifying_key(),rp).unwrap();
            assert!(append(&log,&keys,&root.verifying_key(),p,review,AuthorityPin{count:0,head:[0;32]},witness,[5;32],30,&r1).is_err());
            assert!(append(&log,&keys,&root.verifying_key(),p,review,rp,witness,[5;32],19,&r1).is_err());
            let (p,_)=append(&log,&keys,&root.verifying_key(),p,review,rp,witness,[6;32],30,&r1).unwrap();
            assert!(append(&log,&keys,&root.verifying_key(),p,review,rp,witness,[6;32],40,&r1).is_err());
            fs::remove_dir_all(keys.parent().unwrap()).unwrap();
        }
        #[test]fn historical_retainer_ack_survives_revocation_but_new_ack_is_rejected(){
            let (keys,log,root,r1,r2,rp)=setup();
            let review=CustodyPin{count:5,head:[5;32]};
            let witness=AuthorityPin{count:2,head:[6;32]};
            let p=observe(&log,&keys,&root.verifying_key(),rp).unwrap();
            let (p1,_)=append(&log,&keys,&root.verifying_key(),p,review,rp,witness,[8;32],30,&r1).unwrap();
            let current=crate::spark_authority::persistent::append_key_event(
                &keys,rp,crate::spark_authority::persistent::Action::Revoke,
                Role::Retainer,&r1.verifying_key(),40,&root
            ).unwrap();
            assert_eq!(observe(&log,&keys,&root.verifying_key(),current).unwrap(),p1);
            assert!(append(&log,&keys,&root.verifying_key(),p1,review,current,witness,[9;32],50,&r1).is_err());
            let (p2,_)=append(&log,&keys,&root.verifying_key(),p1,review,current,witness,[10;32],50,&r2).unwrap();
            assert_eq!(p2.count,2);
            fs::remove_dir_all(keys.parent().unwrap()).unwrap();
        }

        #[test]fn recovers_one_complete_orphan_challenge_marker_and_reopens(){
            let (keys,log,root,r1,_r2,rp)=setup();
            let review=CustodyPin{count:4,head:[4;32]};
            let witness=AuthorityPin{count:2,head:[5;32]};
            let retained=observe(&log,&keys,&root.verifying_key(),rp).unwrap();
            let bytes=make(1,review,rp,witness,&r1,30,[21;32],retained.head);
            write_new(&challenge_path(&log,&[21;32]),&bytes).unwrap();
            assert!(observe(&log,&keys,&root.verifying_key(),rp).is_err());
            let recovered=recover(&log,&keys,&root.verifying_key(),retained,rp).unwrap();
            assert_eq!(recovered.count,1);
            assert_eq!(observe(&log,&keys,&root.verifying_key(),rp).unwrap(),recovered);
            assert_eq!(recover(&log,&keys,&root.verifying_key(),retained,rp).unwrap(),recovered);
            fs::remove_dir_all(keys.parent().unwrap()).unwrap();
        }

        #[test]fn rejects_partial_or_multiple_competing_orphan_markers(){
            let (keys,log,root,r1,_r2,rp)=setup();
            let review=CustodyPin{count:4,head:[4;32]};
            let witness=AuthorityPin{count:2,head:[5;32]};
            let retained=observe(&log,&keys,&root.verifying_key(),rp).unwrap();
            let partial=challenge_path(&log,&[22;32]);
            fs::write(&partial,b"partial signed receipt").unwrap();
            assert!(recover(&log,&keys,&root.verifying_key(),retained,rp).is_err());
            fs::remove_file(&partial).unwrap();
            let a=make(1,review,rp,witness,&r1,30,[23;32],retained.head);
            let b=make(1,review,rp,witness,&r1,31,[24;32],retained.head);
            write_new(&challenge_path(&log,&[23;32]),&a).unwrap();
            write_new(&challenge_path(&log,&[24;32]),&b).unwrap();
            assert!(recover(&log,&keys,&root.verifying_key(),retained,rp).is_err());
            assert!(!record_path(&log,1).exists());
            fs::remove_dir_all(keys.parent().unwrap()).unwrap();
        }

        #[test]fn recover_returns_one_already_committed_successor_of_retained_pin(){
            let (keys,log,root,r1,_r2,rp)=setup();
            let review=CustodyPin{count:2,head:[2;32]};
            let witness=AuthorityPin{count:1,head:[3;32]};
            let retained=observe(&log,&keys,&root.verifying_key(),rp).unwrap();
            let (successor,_)=append(&log,&keys,&root.verifying_key(),retained,review,rp,witness,[25;32],30,&r1).unwrap();
            assert_eq!(recover(&log,&keys,&root.verifying_key(),retained,rp).unwrap(),successor);
            assert_eq!(successor.count,1);
            fs::remove_dir_all(keys.parent().unwrap()).unwrap();
        }

        #[test]fn detects_record_and_challenge_marker_mutation(){
            let (keys,log,root,r1,_r2,rp)=setup();let review=CustodyPin{count:1,head:[1;32]};let witness=AuthorityPin{count:1,head:[2;32]};
            let p=observe(&log,&keys,&root.verifying_key(),rp).unwrap();append(&log,&keys,&root.verifying_key(),p,review,rp,witness,[7;32],30,&r1).unwrap();
            let record=record_path(&log,1);let old=fs::read(&record).unwrap();let mut bad=old.clone();bad[250]^=1;fs::write(&record,&bad).unwrap();assert!(observe(&log,&keys,&root.verifying_key(),rp).is_err());
            fs::write(&record,&old).unwrap();let marker=challenge_path(&log,&[7;32]);fs::write(&marker,b"substituted").unwrap();assert!(observe(&log,&keys,&root.verifying_key(),rp).is_err());
            fs::remove_dir_all(keys.parent().unwrap()).unwrap();
        }
    }
}
