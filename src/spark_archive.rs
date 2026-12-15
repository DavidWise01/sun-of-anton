//! SPARK-005R6: deterministic canonical archive and create-only reconstruction.
//! Archive validity is separate from four-ledger signature/quorum verification.
//! The caller must retain the expected SHA-256 digest and ledger pins independently.
#[cfg(unix)]
pub mod persistent {
    use sha2::{Digest, Sha256};
    use std::{
        fs::{self, OpenOptions},
        io::{self, Read, Write},
        path::{Component, Path, PathBuf},
    };

    const MAGIC: &[u8; 8] = b"SPKAR006";
    pub const MAX_ARCHIVE_BYTES: usize = 16 * 1024 * 1024;
    pub const MAX_ENTRIES: usize = 8192;
    pub const MAX_PATH_BYTES: usize = 1024;
    pub const MAX_FILE_BYTES: usize = 4 * 1024 * 1024;
    const ROOTS: [&str; 4] = ["reviewer-registry", "review-journal", "witness-log", "retainer-log"];

    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct Entry { pub path: String, pub directory: bool, pub bytes: Vec<u8> }

    fn invalid() -> io::Error { io::Error::new(io::ErrorKind::InvalidData, "SPARK-005R6 archive HOLD") }
    fn digest(bytes: &[u8]) -> [u8; 32] { Sha256::digest(bytes).into() }
    fn sync_dir(path: &Path) -> io::Result<()> { fs::File::open(path)?.sync_all() }

    fn valid_path(s: &str) -> bool {
        if s.is_empty() || s.len() > MAX_PATH_BYTES || !s.is_ascii() || s.contains('\\') || s.starts_with('/') { return false; }
        let trimmed = s.strip_suffix('/').unwrap_or(s);
        if trimmed.is_empty() { return false; }
        let components = trimmed.split('/').collect::<Vec<_>>();
        if components.iter().any(|part| part.is_empty() || *part == "." || *part == "..") { return false; }
        let p = Path::new(trimmed);
        if p.components().any(|c| !matches!(c, Component::Normal(_))) { return false; }
        let first = components.first().copied().unwrap_or("");
        ROOTS.contains(&first)
    }

    fn walk(root: &Path, relative: &str, out: &mut Vec<Entry>) -> io::Result<()> {
        let meta = fs::symlink_metadata(root)?;
        if meta.file_type().is_symlink() { return Err(invalid()); }
        if meta.is_dir() {
            let path = format!("{}/", relative);
            if !valid_path(&path) { return Err(invalid()); }
            out.push(Entry { path, directory: true, bytes: Vec::new() });
            let mut children = fs::read_dir(root)?.map(|e| e.map(|x| x.path())).collect::<io::Result<Vec<_>>>()?;
            children.sort_by(|a,b| a.file_name().unwrap().as_encoded_bytes().cmp(b.file_name().unwrap().as_encoded_bytes()));
            for child in children {
                let name = child.file_name().and_then(|x| x.to_str()).ok_or_else(invalid)?;
                if name.is_empty() || name == "." || name == ".." || name.contains('/') || name.contains('\\') { return Err(invalid()); }
                let next = format!("{}/{}", relative, name);
                walk(&child, &next, out)?;
            }
        } else if meta.is_file() {
            if meta.len() as usize > MAX_FILE_BYTES { return Err(invalid()); }
            let mut f = fs::File::open(root)?;
            let mut bytes = Vec::with_capacity(meta.len() as usize);
            f.take((MAX_FILE_BYTES + 1) as u64).read_to_end(&mut bytes)?;
            if bytes.len() > MAX_FILE_BYTES { return Err(invalid()); }
            out.push(Entry { path: relative.to_owned(), directory: false, bytes });
        } else { return Err(invalid()); }
        if out.len() > MAX_ENTRIES { return Err(invalid()); }
        Ok(())
    }

    fn validate_entries(entries: &[Entry]) -> io::Result<()> {
        if entries.len() > MAX_ENTRIES { return Err(invalid()); }
        let mut previous: Option<&[u8]> = None;
        let mut seen = std::collections::BTreeSet::new();
        for e in entries {
            if !valid_path(&e.path) || (e.directory && (!e.bytes.is_empty() || !e.path.ends_with('/')))
                || (!e.directory && (e.path.ends_with('/') || e.bytes.len() > MAX_FILE_BYTES)) { return Err(invalid()); }
            if previous.is_some_and(|p| p >= e.path.as_bytes()) || !seen.insert(e.path.as_str()) { return Err(invalid()); }
            previous = Some(e.path.as_bytes());
        }
        for e in entries {
            let normalized = e.path.trim_end_matches('/');
            let first = normalized.split('/').next().unwrap_or("");
            if !ROOTS.contains(&first) { return Err(invalid()); }
            if normalized.contains("//") { return Err(invalid()); }
            let mut parts = normalized.split('/').collect::<Vec<_>>();
            parts.pop();
            let mut parent = String::new();
            for part in parts {
                if !parent.is_empty() { parent.push('/'); }
                parent.push_str(part);
                let dir = format!("{}/", parent);
                if !seen.contains(dir.as_str()) { return Err(invalid()); }
            }
        }
        for name in ROOTS {
            if !seen.contains(format!("{}/", name).as_str()) { return Err(invalid()); }
        }
        Ok(())
    }

    /// Deterministically export exactly the four named roots.
    pub fn export_roots(roots: [(&str, &Path); 4]) -> io::Result<Vec<u8>> {
        for (i, (name, _)) in roots.iter().enumerate() {
            if *name != ROOTS[i] { return Err(invalid()); }
        }
        let mut entries = Vec::new();
        for (name, path) in roots { walk(path, name, &mut entries)?; }
        entries.sort_by(|a,b| a.path.as_bytes().cmp(b.path.as_bytes()));
        validate_entries(&entries)?;
        encode_entries(&entries)
    }

    pub fn encode_entries(entries: &[Entry]) -> io::Result<Vec<u8>> {
        validate_entries(entries)?;
        let mut out = Vec::new();
        out.extend_from_slice(MAGIC);
        out.extend_from_slice(&(entries.len() as u32).to_be_bytes());
        for e in entries {
            let p = e.path.as_bytes();
            out.extend_from_slice(&(p.len() as u16).to_be_bytes());
            out.push(if e.directory { 1 } else { 2 });
            out.extend_from_slice(&(e.bytes.len() as u32).to_be_bytes());
            out.extend_from_slice(p);
            out.extend_from_slice(&e.bytes);
            if out.len() > MAX_ARCHIVE_BYTES { return Err(invalid()); }
        }
        Ok(out)
    }

    pub fn decode(bytes: &[u8]) -> io::Result<Vec<Entry>> {
        if bytes.len() < 12 || bytes.len() > MAX_ARCHIVE_BYTES || &bytes[..8] != MAGIC { return Err(invalid()); }
        let count = u32::from_be_bytes(bytes[8..12].try_into().map_err(|_| invalid())?) as usize;
        if count > MAX_ENTRIES { return Err(invalid()); }
        let mut at = 12usize;
        let mut entries = Vec::with_capacity(count);
        for _ in 0..count {
            if bytes.len().saturating_sub(at) < 7 { return Err(invalid()); }
            let plen = u16::from_be_bytes(bytes[at..at+2].try_into().unwrap()) as usize; at += 2;
            let kind = bytes[at]; at += 1;
            let len = u32::from_be_bytes(bytes[at..at+4].try_into().unwrap()) as usize; at += 4;
            if plen == 0 || plen > MAX_PATH_BYTES || len > MAX_FILE_BYTES || at.checked_add(plen).and_then(|x|x.checked_add(len)).filter(|x|*x<=bytes.len()).is_none() { return Err(invalid()); }
            let path = std::str::from_utf8(&bytes[at..at+plen]).map_err(|_| invalid())?.to_owned(); at += plen;
            let directory = match kind { 1 if len == 0 => true, 2 => false, _ => return Err(invalid()) };
            let data = bytes[at..at+len].to_vec(); at += len;
            entries.push(Entry { path, directory, bytes: data });
        }
        if at != bytes.len() { return Err(invalid()); }
        validate_entries(&entries)?;
        Ok(entries)
    }

    fn write_new(path: &Path, bytes: &[u8]) -> io::Result<()> {
        let mut f = OpenOptions::new().write(true).create_new(true).open(path)?;
        f.write_all(bytes)?; f.sync_all()?; drop(f);
        if fs::read(path)?.as_slice() != bytes { return Err(invalid()); }
        sync_dir(path.parent().ok_or_else(invalid)?)?;
        Ok(())
    }

    /// Reconstruct under a fresh destination using a cooperating-writer lock.
    /// Existing destination/stage/lock is never overwritten or removed.
    pub fn reconstruct(
        archive: &[u8], trusted_digest: [u8; 32], destination: &Path
    ) -> io::Result<[u8; 32]> {
        if digest(archive) != trusted_digest { return Err(invalid()); }
        let entries = decode(archive)?;
        let parent = destination.parent().ok_or_else(invalid)?;
        if !parent.is_dir() || destination.file_name().is_none() { return Err(invalid()); }
        let name = destination.file_name().unwrap().to_str().ok_or_else(invalid)?;
        let lock = parent.join(format!(".{}.spark-r6.lock", name));
        let _lock = OpenOptions::new().write(true).create_new(true).open(&lock)?;
        let stage = parent.join(format!(".{}.spark-r6-stage", name));
        if destination.exists() || stage.exists() { return Err(invalid()); }
        fs::create_dir(&stage)?;
        sync_dir(parent)?;
        let result = (|| {
            for e in &entries {
                let path = stage.join(e.path.trim_end_matches('/'));
                if e.directory { fs::create_dir(&path)?; sync_dir(path.parent().ok_or_else(invalid)?)?; }
                else { write_new(&path, &e.bytes)?; }
            }
            let reconstructed = export_roots([
                (ROOTS[0], &stage.join(ROOTS[0])), (ROOTS[1], &stage.join(ROOTS[1])),
                (ROOTS[2], &stage.join(ROOTS[2])), (ROOTS[3], &stage.join(ROOTS[3])),
            ])?;
            if reconstructed != archive || digest(&reconstructed) != trusted_digest { return Err(invalid()); }
            // Keep the import stage as evidence if final publication fails.
            fs::rename(&stage, destination)?;
            sync_dir(parent)?;
            Ok(trusted_digest)
        })();
        if result.is_err() { /* Preserve stage and lock evidence for assessment. */ }
        result
    }


    /// Verify the reconstructed four histories against the separately retained pins.
    /// Archive digest agreement alone never substitutes for signature/history/quorum checks.
    pub fn verify_reconstruction(
        destination: &Path,
        root_authority: &ed25519_dalek::VerifyingKey,
        expected: crate::spark_finality::persistent::ExpectedPins,
        required_witnesses: usize,
        required_retainers: usize,
    ) -> io::Result<crate::spark_finality::persistent::ReconciliationReport> {
        crate::spark_finality::persistent::verify_cross_session(
            &destination.join(ROOTS[0]),
            &destination.join(ROOTS[1]),
            &destination.join(ROOTS[2]),
            &destination.join(ROOTS[3]),
            root_authority, expected, required_witnesses, required_retainers,
        )
    }

    /// Resume an interrupted import only when the entire retained stage is already
    /// an exact reconstruction of the independently trusted archive.
    pub fn recover_stage(archive: &[u8], trusted_digest: [u8; 32], destination: &Path) -> io::Result<[u8; 32]> {
        if digest(archive) != trusted_digest { return Err(invalid()); }
        decode(archive)?;
        let parent = destination.parent().ok_or_else(invalid)?;
        if !parent.is_dir() { return Err(invalid()); }
        let name = destination.file_name().and_then(|x|x.to_str()).ok_or_else(invalid)?;
        let lock = parent.join(format!(".{}.spark-r6-recover.lock", name));
        let _lock = OpenOptions::new().write(true).create_new(true).open(&lock)?;
        let stage = parent.join(format!(".{}.spark-r6-stage", name));
        if destination.exists() || !stage.is_dir() { return Err(invalid()); }
        let rebuilt = export_roots([
            (ROOTS[0], &stage.join(ROOTS[0])), (ROOTS[1], &stage.join(ROOTS[1])),
            (ROOTS[2], &stage.join(ROOTS[2])), (ROOTS[3], &stage.join(ROOTS[3])),
        ])?;
        if rebuilt != archive || digest(&rebuilt) != trusted_digest { return Err(invalid()); }
        fs::rename(&stage, destination)?;
        sync_dir(parent)?;
        Ok(trusted_digest)
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use std::time::{SystemTime, UNIX_EPOCH};
        fn base() -> PathBuf { std::env::temp_dir().join(format!("spark-r6-{}-{}",std::process::id(),SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos())) }
        fn fixture(root:&Path)->io::Result<()> {
            for n in ROOTS { fs::create_dir(root.join(n))?; }
            fs::create_dir(root.join(ROOTS[0]).join("receipts"))?;
            fs::write(root.join(ROOTS[0]).join("receipts/0001.rec"),b"signed fixture")?;
            fs::create_dir(root.join(ROOTS[1]).join("receipts"))?;
            fs::write(root.join(ROOTS[1]).join("receipts/0001.rec"),b"review fixture")?;
            fs::create_dir(root.join(ROOTS[2]).join("acks"))?;
            fs::write(root.join(ROOTS[2]).join("acks/0001.ack"),b"witness fixture")?;
            fs::create_dir(root.join(ROOTS[3]).join("records"))?;
            fs::write(root.join(ROOTS[3]).join("records/0001.ret"),b"retainer fixture")?;
            Ok(())
        }
        #[test] fn canonical_export_decode_round_trip_and_order() {
            let b=base();fs::create_dir(&b).unwrap();fixture(&b).unwrap();
            let bytes=export_roots([(ROOTS[0],&b.join(ROOTS[0])),(ROOTS[1],&b.join(ROOTS[1])),(ROOTS[2],&b.join(ROOTS[2])),(ROOTS[3],&b.join(ROOTS[3]))]).unwrap();
            assert_eq!(decode(&bytes).unwrap().len(),12);
            assert_eq!(bytes,export_roots([(ROOTS[0],&b.join(ROOTS[0])),(ROOTS[1],&b.join(ROOTS[1])),(ROOTS[2],&b.join(ROOTS[2])),(ROOTS[3],&b.join(ROOTS[3]))]).unwrap());
            fs::remove_dir_all(b).unwrap();
        }
        #[test] fn reconstruction_is_exact_and_occupied_destination_holds() {
            let b=base();fs::create_dir(&b).unwrap();fixture(&b).unwrap();
            let archive=export_roots([(ROOTS[0],&b.join(ROOTS[0])),(ROOTS[1],&b.join(ROOTS[1])),(ROOTS[2],&b.join(ROOTS[2])),(ROOTS[3],&b.join(ROOTS[3]))]).unwrap();
            let target=b.join("restored");assert_eq!(reconstruct(&archive,digest(&archive),&target).unwrap(),digest(&archive));
            let rebuilt=export_roots([(ROOTS[0],&target.join(ROOTS[0])),(ROOTS[1],&target.join(ROOTS[1])),(ROOTS[2],&target.join(ROOTS[2])),(ROOTS[3],&target.join(ROOTS[3]))]).unwrap();
            assert_eq!(archive,rebuilt);assert!(reconstruct(&archive,digest(&archive),&target).is_err());
            fs::remove_dir_all(b).unwrap();
        }
        #[test] fn rejects_wrong_digest_mutation_truncation_and_trailing_bytes() {
            let b=base();fs::create_dir(&b).unwrap();fixture(&b).unwrap();
            let archive=export_roots([(ROOTS[0],&b.join(ROOTS[0])),(ROOTS[1],&b.join(ROOTS[1])),(ROOTS[2],&b.join(ROOTS[2])),(ROOTS[3],&b.join(ROOTS[3]))]).unwrap();
            let mut bad=archive.clone();let i=bad.len()/2;bad[i]^=1;
            assert!(reconstruct(&bad,digest(&archive),&b.join("bad")).is_err());
            assert!(decode(&archive[..archive.len()-1]).is_err());
            let mut extra=archive.clone();extra.push(0);assert!(decode(&extra).is_err());
            fs::remove_dir_all(b).unwrap();
        }
        #[test] fn rejects_noncanonical_order_and_unsafe_paths() {
            let good=vec![
                Entry{path:"reviewer-registry/".into(),directory:true,bytes:vec![]},
                Entry{path:"review-journal/".into(),directory:true,bytes:vec![]},
                Entry{path:"retainer-log/".into(),directory:true,bytes:vec![]},
                Entry{path:"witness-log/".into(),directory:true,bytes:vec![]},
            ];
            assert!(encode_entries(&good).is_err()); // not canonical path order
            let bad=vec![Entry{path:"reviewer-registry/../escape".into(),directory:false,bytes:vec![1]}];
            assert!(encode_entries(&bad).is_err());
            let dot=vec![
                Entry{path:"reviewer-registry/".into(),directory:true,bytes:vec![]},
                Entry{path:"reviewer-registry/./escape".into(),directory:false,bytes:vec![1]},
                Entry{path:"review-journal/".into(),directory:true,bytes:vec![]},
                Entry{path:"retainer-log/".into(),directory:true,bytes:vec![]},
                Entry{path:"witness-log/".into(),directory:true,bytes:vec![]},
            ];
            assert!(encode_entries(&dot).is_err(),"literal dot components must fail closed");
        }
        #[test] fn reconstructs_real_signed_four_ledger_histories_and_verifies_pins() {
            use crate::{
                spark_authority::persistent::{self as authority, Action, Role, append_key_event, append_witness_ack, observe_registry, observe_witnesses},
                spark_custody::persistent::{self as custody, append_with_registry, Decision},
                spark_retainer::persistent as retainer,
                spark_finality::persistent::ExpectedPins,
            };
            let b=base(); fs::create_dir(&b).unwrap();
            let registry=b.join(ROOTS[0]); let journal=b.join(ROOTS[1]);
            let witnesses=b.join(ROOTS[2]); let retainers=b.join(ROOTS[3]);
            let root=ed25519_dalek::SigningKey::from_bytes(&[101;32]);
            let reviewer=ed25519_dalek::SigningKey::from_bytes(&[102;32]);
            let w1=ed25519_dalek::SigningKey::from_bytes(&[103;32]);
            let w2=ed25519_dalek::SigningKey::from_bytes(&[104;32]);
            let r1=ed25519_dalek::SigningKey::from_bytes(&[105;32]);
            let r2=ed25519_dalek::SigningKey::from_bytes(&[106;32]);

            let mut rp=observe_registry(&registry,&root.verifying_key()).unwrap().pin;
            rp=append_key_event(&registry,rp,Action::Enroll,Role::Reviewer,&reviewer.verifying_key(),10,&root).unwrap();
            rp=append_key_event(&registry,rp,Action::Enroll,Role::Witness,&w1.verifying_key(),20,&root).unwrap();
            rp=append_key_event(&registry,rp,Action::Enroll,Role::Witness,&w2.verifying_key(),30,&root).unwrap();
            rp=append_key_event(&registry,rp,Action::Enroll,Role::Retainer,&r1.verifying_key(),40,&root).unwrap();
            rp=append_key_event(&registry,rp,Action::Enroll,Role::Retainer,&r2.verifying_key(),50,&root).unwrap();

            let jp=custody::initialize(&journal).unwrap();
            let (jp,_)=append_with_registry(&journal,&registry,jp,[1;32],[11;32],rp,Decision::Advance,1,60,&reviewer,&root.verifying_key()).unwrap();
            let mut wp=observe_witnesses(&witnesses,&registry,&root.verifying_key()).unwrap();
            let witness_review=authority::Pin{count:jp.count,head:jp.head};
            wp=append_witness_ack(&witnesses,&registry,&root.verifying_key(),wp,witness_review,rp,[21;32],70,&w1).unwrap();
            wp=append_witness_ack(&witnesses,&registry,&root.verifying_key(),wp,witness_review,rp,[22;32],80,&w2).unwrap();
            let mut tp=retainer::observe(&retainers,&registry,&root.verifying_key(),rp).unwrap();
            tp=retainer::append(&retainers,&registry,&root.verifying_key(),tp,jp,rp,wp,[31;32],90,&r1).unwrap().0;
            tp=retainer::append(&retainers,&registry,&root.verifying_key(),tp,jp,rp,wp,[32;32],100,&r2).unwrap().0;
            let expected=ExpectedPins{reviewer_registry:rp,review_journal:jp,witness_log:wp,retainer_log:tp};

            let source_before=export_roots([
                (ROOTS[0],&registry),(ROOTS[1],&journal),(ROOTS[2],&witnesses),(ROOTS[3],&retainers)
            ]).unwrap();
            let trusted=digest(&source_before);
            let target=b.join("independent-copy");
            reconstruct(&source_before,trusted,&target).unwrap();
            let source_after=export_roots([
                (ROOTS[0],&registry),(ROOTS[1],&journal),(ROOTS[2],&witnesses),(ROOTS[3],&retainers)
            ]).unwrap();
            assert_eq!(source_before,source_after,"source archive changed during reconstruction");
            let target_archive=export_roots([
                (ROOTS[0],&target.join(ROOTS[0])),(ROOTS[1],&target.join(ROOTS[1])),
                (ROOTS[2],&target.join(ROOTS[2])),(ROOTS[3],&target.join(ROOTS[3]))
            ]).unwrap();
            assert_eq!(source_before,target_archive);
            let report=verify_reconstruction(&target,&root.verifying_key(),expected,2,2).unwrap();
            assert!(report.all_four_ledgers_reconciled);
            assert_eq!(report.reviewer_registry_observed,rp);
            assert_eq!(report.review_journal_observed,jp);
            assert_eq!(report.witness_log_observed,wp);
            assert_eq!(report.retainer_log_observed,tp);
            assert!(!report.cross_session_recovery_verified);
            assert!(!report.finality_verified);
            fs::remove_dir_all(b).unwrap();
        }

        #[test] fn rejects_symlink_root_entries() {
            let b=base();fs::create_dir(&b).unwrap();fixture(&b).unwrap();
            #[cfg(unix)] std::os::unix::fs::symlink(b.join(ROOTS[0]).join("receipts/0001.rec"),b.join(ROOTS[0]).join("link")).unwrap();
            assert!(export_roots([(ROOTS[0],&b.join(ROOTS[0])),(ROOTS[1],&b.join(ROOTS[1])),(ROOTS[2],&b.join(ROOTS[2])),(ROOTS[3],&b.join(ROOTS[3]))]).is_err());
            fs::remove_dir_all(b).unwrap();
        }
    }
}
