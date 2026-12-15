//! SPARK-005R1: signed reviewer/witness key lifecycle and independent custody witnesses.
//! Trusted single-writer Unix directories. Root authority and external pins are
//! supplied out-of-band. A signature proves key possession, not legal authority.

#[cfg(unix)]
pub mod persistent {
    use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};
    use sha2::{Digest, Sha256};
    use std::{
        collections::{BTreeMap, BTreeSet},
        fs::{self, OpenOptions},
        io::{self, Read, Write},
        path::{Path, PathBuf},
    };

    pub const KEY_EVENT_SIZE: usize = 186;
    pub const WITNESS_ACK_SIZE: usize = 264;
    pub const LIMIT: usize = 1024;
    const KEY_DOMAIN: &[u8; 8] = b"SPKKEY01";
    const ACK_DOMAIN: &[u8; 8] = b"SPKWIT01";

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct Pin { pub count: usize, pub head: [u8; 32] }

    #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
    #[repr(u8)]
    pub enum Role { Reviewer = 1, Witness = 2, Retainer = 3 }

    impl TryFrom<u8> for Role {
        type Error = io::Error;
        fn try_from(v:u8)->Result<Self,Self::Error>{match v{1=>Ok(Self::Reviewer),2=>Ok(Self::Witness),3=>Ok(Self::Retainer),_=>Err(invalid())}}
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    #[repr(u8)]
    pub enum Action { Enroll = 1, Revoke = 2 }

    impl TryFrom<u8> for Action {
        type Error = io::Error;
        fn try_from(v:u8)->Result<Self,Self::Error>{match v{1=>Ok(Self::Enroll),2=>Ok(Self::Revoke),_=>Err(invalid())}}
    }

    #[derive(Clone, Debug, PartialEq, Eq)]
    struct Event {
        action: Action, role: Role, key: [u8;32], tick: u64,
    }

    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct RegistrySnapshot {
        pub pin: Pin,
        pub active_reviewers: Vec<[u8;32]>,
        pub active_witnesses: Vec<[u8;32]>,
        pub active_retainers: Vec<[u8;32]>,
    }

    fn invalid()->io::Error{io::Error::new(io::ErrorKind::InvalidData,"SPARK-005 authority registry mismatch")}
    fn sync_dir(p:&Path)->io::Result<()>{fs::File::open(p)?.sync_all()}
    fn create_dir(p:&Path)->io::Result<()>{if !p.exists(){fs::create_dir_all(p)?;sync_dir(p.parent().unwrap_or(Path::new(".")))?;}if !fs::symlink_metadata(p)?.file_type().is_dir(){return Err(invalid())}Ok(())}
    fn digest(b:&[u8])->[u8;32]{Sha256::digest(b).into()}
    fn key_dir(root:&Path)->PathBuf{root.join("keys")}
    fn ack_dir(root:&Path)->PathBuf{root.join("witness-acks")}
    fn key_path(root:&Path,n:u64)->PathBuf{key_dir(root).join(format!("{n:020}.key"))}
    fn ack_path(root:&Path,n:u64)->PathBuf{ack_dir(root).join(format!("{n:020}.ack"))}
    fn challenge_path(root:&Path,c:&[u8;32])->PathBuf{ack_dir(root).join(c.iter().map(|b|format!("{b:02x}")).collect::<String>())}
    fn write_new(path:&Path,bytes:&[u8])->io::Result<()>{
        let mut f=OpenOptions::new().write(true).create_new(true).open(path)?;
        f.write_all(bytes)?;f.sync_all()?;drop(f);
        if fs::read(path)?!=bytes{return Err(invalid())}
        sync_dir(path.parent().ok_or_else(invalid)?)?;Ok(())
    }

    fn encode_key_event(seq:u64,action:Action,role:Role,key:&[u8;32],tick:u64,prev:&[u8;32],authority:&SigningKey)->[u8;KEY_EVENT_SIZE]{
        let mut b=[0;KEY_EVENT_SIZE];b[..8].copy_from_slice(KEY_DOMAIN);b[8..16].copy_from_slice(&seq.to_be_bytes());
        b[16]=action as u8;b[17]=role as u8;b[18..50].copy_from_slice(key);b[50..58].copy_from_slice(&tick.to_be_bytes());
        b[58..90].copy_from_slice(prev);b[90..122].copy_from_slice(authority.verifying_key().as_bytes());
        let sig=authority.sign(&b[..122]);b[122..].copy_from_slice(&sig.to_bytes());b
    }

    fn read_events(root:&Path,authority:&VerifyingKey)->io::Result<Vec<([u8;KEY_EVENT_SIZE],Event)>>{
        let dir=key_dir(root);create_dir(&dir)?;
        let mut files=Vec::new();
        for e in fs::read_dir(&dir)?{let e=e?;if !e.file_type()?.is_file(){return Err(invalid())}let n=e.file_name().into_string().map_err(|_|invalid())?;if n.len()!=24||!n.ends_with(".key")||!n[..20].bytes().all(|x|x.is_ascii_digit()){return Err(invalid())}let seq:u64=n[..20].parse().map_err(|_|invalid())?;files.push((seq,e.path()));}
        files.sort_by_key(|x|x.0);if files.len()>LIMIT{return Err(invalid())}
        let mut result=Vec::new();let mut prev=[0;32];let mut tick=0;let mut active=BTreeMap::<(Role,[u8;32]),bool>::new();
        for (i,(seq,path)) in files.into_iter().enumerate(){
            if seq!=(i as u64)+1{return Err(invalid())}
            let mut raw=Vec::new();fs::File::open(path)?.take((KEY_EVENT_SIZE+1) as u64).read_to_end(&mut raw)?;
            let b:[u8;KEY_EVENT_SIZE]=raw.try_into().map_err(|_|invalid())?;
            if &b[..8]!=KEY_DOMAIN||u64::from_be_bytes(b[8..16].try_into().unwrap())!=seq||b[58..90]!=prev||b[90..122]!=authority.as_bytes()[..]{return Err(invalid())}
            let action=Action::try_from(b[16])?;let role=Role::try_from(b[17])?;let key:[u8;32]=b[18..50].try_into().unwrap();let t=u64::from_be_bytes(b[50..58].try_into().unwrap());
            if key==[0;32]||key==*authority.as_bytes()||t<=tick{return Err(invalid())}
            let sig=Signature::from_bytes(b[122..].try_into().unwrap());if authority.verify_strict(&b[..122],&sig).is_err(){return Err(invalid())}
            let state=active.entry((role,key)).or_insert(false);
            match action{Action::Enroll=>{if *state{return Err(invalid())}*state=true},Action::Revoke=>{if !*state{return Err(invalid())}*state=false}}
            tick=t;prev=digest(&b);result.push((b,Event{action,role,key,tick:t}));
        }Ok(result)
    }

    /// Latest signed lifecycle event tick. New governance actions must
    /// advance beyond this value to prevent logical backdating.
    pub fn latest_event_tick(root:&Path,authority:&VerifyingKey)->io::Result<u64>{
        Ok(read_events(root,authority)?.last().map(|(_,event)|event.tick).unwrap_or(0))
    }

    /// Exact signed registry high-water effective at a logical event tick.
    pub fn pin_at_tick(root:&Path,authority:&VerifyingKey,tick:u64)->io::Result<Pin>{
        if tick==0{return Ok(Pin{count:0,head:[0;32]})}
        let events=read_events(root,authority)?;
        let count=events.iter().take_while(|(_,event)|event.tick<=tick).count();
        Ok(Pin{count,head:if count==0{[0;32]}else{digest(&events[count-1].0)}})
    }

    /// Historical role lookup: a key is active at tick T when its latest
    /// signed lifecycle event at or before T is Enroll. Later revocation does
    /// not rewrite the historical validity of earlier signed receipts.
    pub fn key_active_at(root:&Path,authority:&VerifyingKey,role:Role,key:&VerifyingKey,tick:u64)->io::Result<bool>{
        if tick==0 || key.as_bytes()==authority.as_bytes(){return Ok(false)}
        let events=read_events(root,authority)?;
        let mut active=false;
        for (_,event) in events {
            if event.tick>tick { break; }
            if event.role==role && event.key==*key.as_bytes() {
                active=event.action==Action::Enroll;
            }
        }
        Ok(active)
    }

    pub fn observe_registry(root:&Path,authority:&VerifyingKey)->io::Result<RegistrySnapshot>{
        let events=read_events(root,authority)?;let mut active=BTreeMap::<(Role,[u8;32]),bool>::new();
        for (_,e) in &events{active.insert((e.role,e.key),e.action==Action::Enroll);}
        let collect=|role:Role|->Vec<[u8;32]>{active.iter().filter_map(|((r,k),yes)|if *r==role&&*yes{Some(*k)}else{None}).collect()};
        let pin=Pin{count:events.len(),head:events.last().map(|(b,_)|digest(b)).unwrap_or([0;32])};
        Ok(RegistrySnapshot{pin,active_reviewers:collect(Role::Reviewer),active_witnesses:collect(Role::Witness),active_retainers:collect(Role::Retainer)})
    }

    pub fn append_key_event(root:&Path,expected:Pin,action:Action,role:Role,key:&VerifyingKey,tick:u64,authority:&SigningKey)->io::Result<Pin>{
        create_dir(&key_dir(root))?;let vk=authority.verifying_key();let snap=observe_registry(root,&vk)?;
        if snap.pin!=expected||expected.count>=LIMIT||key.as_bytes()==vk.as_bytes()||tick==0{return Err(invalid())}
        let prior_tick=read_events(root,&vk)?.last().map(|(_,e)|e.tick).unwrap_or(0);if tick<=prior_tick{return Err(invalid())}
        let active_in_role=match role {
            Role::Reviewer=>snap.active_reviewers.contains(key.as_bytes()),
            Role::Witness=>snap.active_witnesses.contains(key.as_bytes()),
            Role::Retainer=>snap.active_retainers.contains(key.as_bytes()),
        };
        let active_in_any=active_in_role
            ||snap.active_reviewers.contains(key.as_bytes())
            ||snap.active_witnesses.contains(key.as_bytes())
            ||snap.active_retainers.contains(key.as_bytes());
        match action {
            Action::Enroll if active_in_any=>return Err(invalid()),
            Action::Revoke if !active_in_role=>return Err(invalid()),
            _=>{}
        }
        let b=encode_key_event((expected.count+1) as u64,action,role,key.as_bytes(),tick,&expected.head,authority);
        write_new(&key_path(root,(expected.count+1) as u64),&b)?;
        let next=observe_registry(root,&vk)?;if next.pin.count!=expected.count+1{return Err(invalid())}Ok(next.pin)
    }

    fn registry_pin_at(events:&[([u8;KEY_EVENT_SIZE],Event)],count:usize)->Option<Pin>{
        if count>events.len(){return None}
        Some(Pin{count,head:if count==0{[0;32]}else{digest(&events[count-1].0)}})
    }
    fn registry_pin_at_tick(events:&[([u8;KEY_EVENT_SIZE],Event)],tick:u64)->Pin{
        let count=events.iter().take_while(|(_,event)|event.tick<=tick).count();
        Pin{count,head:if count==0{[0;32]}else{digest(&events[count-1].0)}}
    }

    fn active_witness_at(events:&[([u8;KEY_EVENT_SIZE],Event)],count:usize,key:&[u8;32],tick:u64)->bool{
        if count>events.len(){return false}
        let mut active=false;
        for (_,e) in events.iter().take(count){
            if e.tick>tick{break}
            if e.role==Role::Witness && &e.key==key { active=e.action==Action::Enroll; }
        }
        active
    }

    #[derive(Clone,Debug,PartialEq,Eq)]
    pub struct WitnessReceipt {
        pub sequence:u64,pub custody_pin:Pin,pub registry_pin:Pin,pub witness_key:[u8;32],
        pub review_tick:u64,pub challenge:[u8;32],pub previous_hash:[u8;32],pub bytes:[u8;WITNESS_ACK_SIZE],
    }

    fn parse_ack(b:[u8;WITNESS_ACK_SIZE])->WitnessReceipt{
        WitnessReceipt{
            sequence:u64::from_be_bytes(b[8..16].try_into().unwrap()),
            custody_pin:Pin{count:u64::from_be_bytes(b[16..24].try_into().unwrap()) as usize,head:b[24..56].try_into().unwrap()},
            registry_pin:Pin{count:u64::from_be_bytes(b[56..64].try_into().unwrap()) as usize,head:b[64..96].try_into().unwrap()},
            witness_key:b[96..128].try_into().unwrap(),review_tick:u64::from_be_bytes(b[128..136].try_into().unwrap()),
            challenge:b[136..168].try_into().unwrap(),previous_hash:b[168..200].try_into().unwrap(),bytes:b,
        }
    }

    fn read_ack_log(root:&Path,registry_root:&Path,authority:&VerifyingKey)->io::Result<Vec<WitnessReceipt>>{
        create_dir(&ack_dir(root))?;let events=read_events(registry_root,authority)?;
        let mut files=Vec::new();
        for e in fs::read_dir(ack_dir(root))?{let e=e?;if !e.file_type()?.is_file(){return Err(invalid())}let n=e.file_name().into_string().map_err(|_|invalid())?;if n.len()!=24||!n.ends_with(".ack")||!n[..20].bytes().all(|b|b.is_ascii_digit()){continue}let seq:u64=n[..20].parse().map_err(|_|invalid())?;files.push((seq,e.path()));}
        files.sort_by_key(|x|x.0);if files.len()>LIMIT{return Err(invalid())}
        let mut out=Vec::new();let mut prev=[0;32];let mut tick=0;let mut challenges=BTreeSet::new();let mut custody_pins=BTreeSet::new();
        for (i,(seq,path)) in files.into_iter().enumerate(){if seq!=(i as u64)+1{return Err(invalid())}
            let mut raw=Vec::new();fs::File::open(path)?.take((WITNESS_ACK_SIZE+1) as u64).read_to_end(&mut raw)?;
            let b:[u8;WITNESS_ACK_SIZE]=raw.try_into().map_err(|_|invalid())?;
            if &b[..8]!=ACK_DOMAIN||u64::from_be_bytes(b[8..16].try_into().unwrap())!=seq||b[168..200]!=prev{return Err(invalid())}
            let ack=parse_ack(b);if ack.review_tick<=tick||ack.challenge==[0;32]||ack.custody_pin.count>LIMIT||ack.registry_pin.count>LIMIT||!challenges.insert(ack.challenge){return Err(invalid())}
            let tie=ack.custody_pin.head; if !custody_pins.insert((ack.witness_key,tie)){return Err(invalid())}
            let key=VerifyingKey::from_bytes(&ack.witness_key).map_err(|_|invalid())?;
            if registry_pin_at(&events,ack.registry_pin.count)!=Some(ack.registry_pin)
                || registry_pin_at_tick(&events,ack.review_tick)!=ack.registry_pin
                || !active_witness_at(&events,ack.registry_pin.count,&ack.witness_key,ack.review_tick)
            {return Err(invalid())}
            let signature=Signature::from_bytes(b[200..].try_into().unwrap());if key.verify_strict(&b[..200],&signature).is_err(){return Err(invalid())}
            // Every sequence record must have an exact challenge marker.
            let marker=challenge_path(root,&ack.challenge);if fs::read(marker)?.as_slice()!=b.as_slice(){return Err(invalid())}
            tick=ack.review_tick;prev=digest(&b);out.push(ack);
        }
        // No unpaired challenge marker is accepted; interrupted writes require explicit recovery later.
        let markers=fs::read_dir(ack_dir(root))?.filter_map(Result::ok).filter(|e|e.file_type().map(|t|t.is_file()).unwrap_or(false)).filter(|e|e.file_name().to_string_lossy().len()==64).count();
        if markers!=out.len(){return Err(invalid())}
        Ok(out)
    }

    pub fn observe_witnesses(root:&Path,registry_root:&Path,authority:&VerifyingKey)->io::Result<Pin>{
        let entries=read_ack_log(root,registry_root,authority)?;
        Ok(Pin{count:entries.len(),head:entries.last().map(|r|digest(&r.bytes)).unwrap_or([0;32])})
    }

    pub fn append_witness_ack(root:&Path,registry_root:&Path,authority:&VerifyingKey,expected:Pin,custody_pin:Pin,registry_pin:Pin,challenge:[u8;32],tick:u64,witness:&SigningKey)->io::Result<Pin>{
        create_dir(&ack_dir(root))?;let snapshot=observe_registry(registry_root,authority)?;
        if snapshot.pin!=registry_pin||!snapshot.active_witnesses.contains(witness.verifying_key().as_bytes())
            ||observe_witnesses(root,registry_root,authority)?!=expected||expected.count>=LIMIT||challenge==[0;32]
            ||custody_pin.count>LIMIT||tick<=latest_event_tick(registry_root,authority)?{return Err(invalid())}
        let entries=read_ack_log(root,registry_root,authority)?;let last_tick=entries.last().map(|e|e.review_tick).unwrap_or(0);
        if tick<=last_tick||entries.iter().any(|e|e.challenge==challenge){return Err(invalid())}
        let mut b=[0u8;WITNESS_ACK_SIZE];b[..8].copy_from_slice(ACK_DOMAIN);b[8..16].copy_from_slice(&((expected.count+1) as u64).to_be_bytes());
        b[16..24].copy_from_slice(&(custody_pin.count as u64).to_be_bytes());b[24..56].copy_from_slice(&custody_pin.head);
        b[56..64].copy_from_slice(&(registry_pin.count as u64).to_be_bytes());b[64..96].copy_from_slice(&registry_pin.head);
        b[96..128].copy_from_slice(witness.verifying_key().as_bytes());b[128..136].copy_from_slice(&tick.to_be_bytes());
        b[136..168].copy_from_slice(&challenge);b[168..200].copy_from_slice(&expected.head);
        let sig=witness.sign(&b[..200]);b[200..].copy_from_slice(&sig.to_bytes());
        // Challenge is consumed first. An interrupted marker leaves a visible HOLD;
        // this module deliberately does not auto-reissue or silently repair it.
        write_new(&challenge_path(root,&challenge),&b)?;
        write_new(&ack_path(root,(expected.count+1) as u64),&b)?;
        let next=observe_witnesses(root,registry_root,authority)?;
        Ok(next)
    }

    pub fn verify_quorum(root:&Path,registry_root:&Path,authority:&VerifyingKey,custody_pin:Pin,required:usize)->io::Result<Vec<[u8;32]>>{
        if required==0{return Err(invalid())}
        let entries=read_ack_log(root,registry_root,authority)?;
        let mut distinct=BTreeSet::new();
        for e in entries{if e.custody_pin==custody_pin{distinct.insert(e.witness_key);}}
        if distinct.len()<required{return Err(invalid())}
        Ok(distinct.into_iter().collect())
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use std::{fs,time::{SystemTime,UNIX_EPOCH}};
        fn base()->PathBuf{std::env::temp_dir().join(format!("spark005-{}-{}",std::process::id(),SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()))}
        #[test]
        fn signed_key_enrollment_revocation_and_reopen(){
            let dir=base();let authority=SigningKey::from_bytes(&[80;32]);let reviewer=SigningKey::from_bytes(&[81;32]);let witness=SigningKey::from_bytes(&[82;32]);
            let p0=observe_registry(&dir,&authority.verifying_key()).unwrap().pin;let p1=append_key_event(&dir,p0,Action::Enroll,Role::Reviewer,&reviewer.verifying_key(),10,&authority).unwrap();
            let p2=append_key_event(&dir,p1,Action::Enroll,Role::Witness,&witness.verifying_key(),20,&authority).unwrap();
            let snap=observe_registry(&dir,&authority.verifying_key()).unwrap();assert_eq!(snap.pin,p2);assert!(snap.active_reviewers.contains(reviewer.verifying_key().as_bytes()));assert!(snap.active_witnesses.contains(witness.verifying_key().as_bytes()));
            let p3=append_key_event(&dir,p2,Action::Revoke,Role::Reviewer,&reviewer.verifying_key(),30,&authority).unwrap();
            assert!(!observe_registry(&dir,&authority.verifying_key()).unwrap().active_reviewers.contains(reviewer.verifying_key().as_bytes()));
            assert_eq!(observe_registry(&dir,&authority.verifying_key()).unwrap().pin,p3);fs::remove_dir_all(dir).unwrap();
        }
        #[test]
        fn rejects_duplicate_enrollment_repeated_revocation_and_bad_tick(){
            let dir=base();let a=SigningKey::from_bytes(&[83;32]);let k=SigningKey::from_bytes(&[84;32]);
            let p=observe_registry(&dir,&a.verifying_key()).unwrap().pin;let p=append_key_event(&dir,p,Action::Enroll,Role::Reviewer,&k.verifying_key(),1,&a).unwrap();
            assert!(append_key_event(&dir,p,Action::Enroll,Role::Reviewer,&k.verifying_key(),2,&a).is_err());
            assert!(append_key_event(&dir,p,Action::Revoke,Role::Reviewer,&SigningKey::from_bytes(&[85;32]).verifying_key(),2,&a).is_err());
            assert!(append_key_event(&dir,p,Action::Revoke,Role::Reviewer,&k.verifying_key(),1,&a).is_err());
            fs::remove_dir_all(dir).unwrap();
        }
        #[test]
        fn witness_acknowledges_external_custody_pin_and_two_witnesses_form_quorum(){
            let base=base();let keys=base.join("keys");let witnesses=base.join("witness-log");let authority=SigningKey::from_bytes(&[86;32]);let w1=SigningKey::from_bytes(&[87;32]);let w2=SigningKey::from_bytes(&[88;32]);
            let mut rp=observe_registry(&keys,&authority.verifying_key()).unwrap().pin;
            rp=append_key_event(&keys,rp,Action::Enroll,Role::Witness,&w1.verifying_key(),10,&authority).unwrap();
            rp=append_key_event(&keys,rp,Action::Enroll,Role::Witness,&w2.verifying_key(),20,&authority).unwrap();
            let custody=Pin{count:7,head:[7;32]};let mut wp=observe_witnesses(&witnesses,&keys,&authority.verifying_key()).unwrap();
            assert!(append_witness_ack(&witnesses,&keys,&authority.verifying_key(),wp,custody,rp,[30;32],20,&w1).is_err());
            assert_eq!(observe_witnesses(&witnesses,&keys,&authority.verifying_key()).unwrap(),wp);
            wp=append_witness_ack(&witnesses,&keys,&authority.verifying_key(),wp,custody,rp,[31;32],30,&w1).unwrap();
            assert!(verify_quorum(&witnesses,&keys,&authority.verifying_key(),custody,2).is_err());
            wp=append_witness_ack(&witnesses,&keys,&authority.verifying_key(),wp,custody,rp,[32;32],40,&w2).unwrap();
            assert_eq!(wp.count,2);
            let pinned_registry=rp;
            rp=append_key_event(&keys,rp,Action::Revoke,Role::Witness,&w1.verifying_key(),50,&authority).unwrap();
            assert_eq!(verify_quorum(&witnesses,&keys,&authority.verifying_key(),custody,2).unwrap().len(),2);
            assert!(append_witness_ack(&witnesses,&keys,&authority.verifying_key(),wp,custody,rp,[33;32],60,&w1).is_err());
            assert!(append_witness_ack(&witnesses,&keys,&authority.verifying_key(),wp,custody,pinned_registry,[34;32],60,&w2).is_err());
            fs::remove_dir_all(base).unwrap();
        }
        #[test]
        fn rejects_unenrolled_or_revoked_witness_and_replayed_challenge(){
            let base=base();let keys=base.join("keys");let witnesses=base.join("witness-log");let a=SigningKey::from_bytes(&[89;32]);let good=SigningKey::from_bytes(&[90;32]);let bad=SigningKey::from_bytes(&[91;32]);
            let mut p=observe_registry(&keys,&a.verifying_key()).unwrap().pin;p=append_key_event(&keys,p,Action::Enroll,Role::Witness,&good.verifying_key(),1,&a).unwrap();
            let custody=Pin{count:1,head:[1;32]};let wp=observe_witnesses(&witnesses,&keys,&a.verifying_key()).unwrap();
            assert!(append_witness_ack(&witnesses,&keys,&a.verifying_key(),wp,custody,p,[1;32],2,&bad).is_err());
            append_witness_ack(&witnesses,&keys,&a.verifying_key(),wp,custody,p,[2;32],2,&good).unwrap();
            let mut p2=observe_registry(&keys,&a.verifying_key()).unwrap().pin;p2=append_key_event(&keys,p2,Action::Revoke,Role::Witness,&good.verifying_key(),3,&a).unwrap();
            assert!(append_witness_ack(&witnesses,&keys,&a.verifying_key(),observe_witnesses(&witnesses,&keys,&a.verifying_key()).unwrap(),custody,p2,[2;32],4,&good).is_err());
            fs::remove_dir_all(base).unwrap();
        }
        #[test]
        fn detects_witness_log_signature_mutation_and_stale_pin(){
            let base=base();let keys=base.join("keys");let witnesses=base.join("witness-log");let a=SigningKey::from_bytes(&[92;32]);let w=SigningKey::from_bytes(&[93;32]);
            let mut p=observe_registry(&keys,&a.verifying_key()).unwrap().pin;p=append_key_event(&keys,p,Action::Enroll,Role::Witness,&w.verifying_key(),1,&a).unwrap();
            let c=Pin{count:2,head:[2;32]};let old=observe_witnesses(&witnesses,&keys,&a.verifying_key()).unwrap();
            append_witness_ack(&witnesses,&keys,&a.verifying_key(),old,c,p,[3;32],2,&w).unwrap();
            let path=ack_path(&witnesses,1);let original=fs::read(&path).unwrap();let mut bad=original.clone();bad[230]^=1;fs::write(&path,&bad).unwrap();
            assert!(observe_witnesses(&witnesses,&keys,&a.verifying_key()).is_err());fs::write(&path,original).unwrap();
            assert!(append_witness_ack(&witnesses,&keys,&a.verifying_key(),old,c,p,[4;32],3,&w).is_err());
            fs::remove_dir_all(base).unwrap();
        }
        #[test]
        fn one_key_cannot_be_enrolled_into_multiple_governance_roles(){
            let dir=base();let authority=SigningKey::from_bytes(&[98;32]);let shared=SigningKey::from_bytes(&[99;32]);
            let p=observe_registry(&dir,&authority.verifying_key()).unwrap().pin;
            let p=append_key_event(&dir,p,Action::Enroll,Role::Reviewer,&shared.verifying_key(),10,&authority).unwrap();
            assert!(append_key_event(&dir,p,Action::Enroll,Role::Witness,&shared.verifying_key(),20,&authority).is_err());
            assert_eq!(observe_registry(&dir,&authority.verifying_key()).unwrap().active_reviewers,vec![*shared.verifying_key().as_bytes()]);
            assert!(observe_registry(&dir,&authority.verifying_key()).unwrap().active_witnesses.is_empty());
            fs::remove_dir_all(dir).unwrap();
        }

        #[test]
        fn rejects_authority_mutation_and_capacity_overflow_pin(){
            let dir=base();let a=SigningKey::from_bytes(&[94;32]);let b=SigningKey::from_bytes(&[95;32]);let p=observe_registry(&dir,&a.verifying_key()).unwrap().pin;
            let p=append_key_event(&dir,p,Action::Enroll,Role::Reviewer,&b.verifying_key(),1,&a).unwrap();
            assert!(observe_registry(&dir,&SigningKey::from_bytes(&[96;32]).verifying_key()).is_err());
            assert!(append_key_event(&dir,Pin{count:LIMIT+1,head:[0;32]},Action::Enroll,Role::Reviewer,&SigningKey::from_bytes(&[97;32]).verifying_key(),2,&a).is_err());
            assert_eq!(observe_registry(&dir,&a.verifying_key()).unwrap().pin,p);
            fs::remove_dir_all(dir).unwrap();
        }
    }
}
