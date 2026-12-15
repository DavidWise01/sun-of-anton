//! SPARK-005R3: read-only cross-session custody reconciliation.
//! Requires independently retained pins for reviewer registry, signed review
//! journal and witness acknowledgement log. A key quorum is not proof of
//! distinct people, organizations or physical custody domains.

#[cfg(unix)]
pub mod persistent {
    use ed25519_dalek::VerifyingKey;
    use std::path::Path;

    use crate::{
        spark_authority::persistent::{self as authority, Pin as AuthorityPin},
        spark_custody::persistent::{self as custody, Pin as CustodyPin},
    };

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct ExpectedPins {
        pub reviewer_registry: AuthorityPin,
        pub review_journal: CustodyPin,
        pub witness_log: AuthorityPin,
    }

    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct ReconciliationReport {
        pub reviewer_registry_observed: AuthorityPin,
        pub review_journal_observed: CustodyPin,
        pub witness_log_observed: AuthorityPin,
        pub active_reviewers: usize,
        pub active_witnesses: usize,
        pub distinct_witnesses_for_journal: usize,
        pub witness_quorum_required: usize,
        pub reviewer_registry_pin_match: bool,
        pub review_journal_pin_match: bool,
        pub witness_log_pin_match: bool,
        pub witness_quorum_match: bool,
        pub all_three_ledgers_reconciled: bool,
        pub cross_session_recovery_verified: bool,
        pub finality_verified: bool,
    }

    fn mismatch() -> std::io::Error {
        std::io::Error::new(std::io::ErrorKind::InvalidData, "SPARK-005R3 reconciliation HOLD")
    }

    fn witness_custody_pin(pin: CustodyPin) -> AuthorityPin {
        AuthorityPin { count: pin.count, head: pin.head }
    }

    /// Reconstructs all three persistent histories and compares them with
    /// externally supplied pins. It does not mutate or repair any store.
    pub fn verify_cross_session(
        reviewer_registry_root: &Path,
        review_journal_root: &Path,
        witness_log_root: &Path,
        root_authority: &VerifyingKey,
        expected: ExpectedPins,
        required_witnesses: usize,
    ) -> std::io::Result<ReconciliationReport> {
        if required_witnesses < 2 { return Err(mismatch()); }

        let registry = authority::observe_registry(reviewer_registry_root, root_authority)?;
        if registry.pin != expected.reviewer_registry { return Err(mismatch()); }

        let journal = custody::observe_with_registry(
            review_journal_root,
            reviewer_registry_root,
            root_authority,
            expected.reviewer_registry,
        )?;
        if journal != expected.review_journal { return Err(mismatch()); }

        let witnesses = authority::observe_witnesses(
            witness_log_root,
            reviewer_registry_root,
            root_authority,
        )?;
        if witnesses != expected.witness_log { return Err(mismatch()); }

        let distinct = authority::verify_quorum(
            witness_log_root,
            reviewer_registry_root,
            root_authority,
            witness_custody_pin(expected.review_journal),
            required_witnesses,
        )?;
        if distinct.len() < required_witnesses { return Err(mismatch()); }

        Ok(ReconciliationReport {
            reviewer_registry_observed: registry.pin,
            review_journal_observed: journal,
            witness_log_observed: witnesses,
            active_reviewers: registry.active_reviewers.len(),
            active_witnesses: registry.active_witnesses.len(),
            distinct_witnesses_for_journal: distinct.len(),
            witness_quorum_required: required_witnesses,
            reviewer_registry_pin_match: true,
            review_journal_pin_match: true,
            witness_log_pin_match: true,
            witness_quorum_match: true,
            all_three_ledgers_reconciled: true,
            // Supplied pin equality does not prove that pins were independently
            // retained off-host, nor that key holders are independent operators.
            cross_session_recovery_verified: false,
            finality_verified: false,
        })
    }

    /// Bounded custody recovery using both the externally retained review
    /// journal pin and the externally retained reviewer-registry pin.
    pub fn recover_review_journal(
        reviewer_registry_root: &Path,
        review_journal_root: &Path,
        root_authority: &VerifyingKey,
        retained_review_pin: CustodyPin,
        retained_registry_pin: AuthorityPin,
    ) -> std::io::Result<CustodyPin> {
        let current_registry = authority::observe_registry(reviewer_registry_root, root_authority)?;
        if current_registry.pin != retained_registry_pin { return Err(mismatch()); }
        custody::recover_with_registry(
            review_journal_root,
            reviewer_registry_root,
            retained_review_pin,
            retained_registry_pin,
            root_authority,
        )
    }
    
    #[cfg(test)]
    mod tests {
        use super::*;
        use crate::{
            spark_authority::persistent::{Action, Role, append_key_event, append_witness_ack, observe_registry, observe_witnesses},
            spark_custody::persistent::{append_with_registry, initialize, Decision},
        };
        use ed25519_dalek::SigningKey;
        use std::{
            fs,
            path::PathBuf,
            time::{SystemTime, UNIX_EPOCH},
        };

        fn base() -> PathBuf {
            std::env::temp_dir().join(format!(
                "spark005r3-{}-{}",
                std::process::id(),
                SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()
            ))
        }

        fn prepared() -> (PathBuf, PathBuf, PathBuf, SigningKey, ExpectedPins) {
            let base = base();
            let registry = base.join("reviewer-registry");
            let journal = base.join("review-journal");
            let witnesses = base.join("witness-log");
            let root = SigningKey::from_bytes(&[101; 32]);
            let reviewer = SigningKey::from_bytes(&[102; 32]);
            let w1 = SigningKey::from_bytes(&[103; 32]);
            let w2 = SigningKey::from_bytes(&[104; 32]);

            let mut rp = observe_registry(&registry, &root.verifying_key()).unwrap().pin;
            rp = append_key_event(&registry, rp, Action::Enroll, Role::Reviewer, &reviewer.verifying_key(), 10, &root).unwrap();
            rp = append_key_event(&registry, rp, Action::Enroll, Role::Witness, &w1.verifying_key(), 20, &root).unwrap();
            rp = append_key_event(&registry, rp, Action::Enroll, Role::Witness, &w2.verifying_key(), 30, &root).unwrap();

            let jp = initialize(&journal).unwrap();
            let (jp, _) = append_with_registry(
                &journal, &registry, jp, [1; 32], [11; 32], rp,
                Decision::Advance, 1, 40, &reviewer, &root.verifying_key()
            ).unwrap();

            let mut wp = observe_witnesses(&witnesses, &registry, &root.verifying_key()).unwrap();
            wp = append_witness_ack(&witnesses, &registry, &root.verifying_key(), wp, witness_custody_pin(jp), rp, [21; 32], 50, &w1).unwrap();
            wp = append_witness_ack(&witnesses, &registry, &root.verifying_key(), wp, witness_custody_pin(jp), rp, [22; 32], 60, &w2).unwrap();

            (registry, journal, witnesses, root, ExpectedPins {
                reviewer_registry: rp, review_journal: jp, witness_log: wp,
            })
        }

        #[test]
        fn reconstructs_all_three_histories_and_two_witness_quorum() {
            let (registry, journal, witnesses, root, expected) = prepared();
            let report = verify_cross_session(
                &registry, &journal, &witnesses, &root.verifying_key(), expected, 2
            ).unwrap();
            assert!(report.reviewer_registry_pin_match);
            assert!(report.review_journal_pin_match);
            assert!(report.witness_log_pin_match);
            assert!(report.witness_quorum_match);
            assert!(report.all_three_ledgers_reconciled);
            assert!(!report.cross_session_recovery_verified);
            assert!(!report.finality_verified);
            assert_eq!(report.active_reviewers, 1);
            assert_eq!(report.active_witnesses, 2);
            assert_eq!(report.distinct_witnesses_for_journal, 2);
            fs::remove_dir_all(registry.parent().unwrap()).unwrap();
        }

        #[test]
        fn rejects_stale_or_substituted_registry_journal_and_witness_pins() {
            let (registry, journal, witnesses, root, expected) = prepared();
            let bad_registry = ExpectedPins { reviewer_registry: AuthorityPin { count: 0, head: [0; 32] }, ..expected };
            assert!(verify_cross_session(&registry, &journal, &witnesses, &root.verifying_key(), bad_registry, 2).is_err());
            let bad_journal = ExpectedPins { review_journal: CustodyPin { count: 0, head: [0; 32] }, ..expected };
            assert!(verify_cross_session(&registry, &journal, &witnesses, &root.verifying_key(), bad_journal, 2).is_err());
            let bad_witness = ExpectedPins { witness_log: AuthorityPin { count: 0, head: [0; 32] }, ..expected };
            assert!(verify_cross_session(&registry, &journal, &witnesses, &root.verifying_key(), bad_witness, 2).is_err());
            fs::remove_dir_all(registry.parent().unwrap()).unwrap();
        }

        #[test]
        fn rejects_quorum_below_two_and_wrong_root_authority() {
            let (registry, journal, witnesses, root, expected) = prepared();
            assert!(verify_cross_session(&registry, &journal, &witnesses, &root.verifying_key(), expected, 1).is_err());
            let wrong = SigningKey::from_bytes(&[105; 32]);
            assert!(verify_cross_session(&registry, &journal, &witnesses, &wrong.verifying_key(), expected, 2).is_err());
            fs::remove_dir_all(registry.parent().unwrap()).unwrap();
        }

        #[test]
        fn review_recovery_requires_current_external_registry_pin() {
            let (registry, journal, witnesses, root, expected) = prepared();
            assert!(recover_review_journal(
                &registry, &journal, &root.verifying_key(), expected.review_journal,
                AuthorityPin { count: 0, head: [0; 32] }
            ).is_err());
            assert_eq!(recover_review_journal(
                &registry, &journal, &root.verifying_key(), expected.review_journal,
                expected.reviewer_registry
            ).unwrap(), expected.review_journal);
            // Verify witness journal is still retained and bound to the same review pin.
            assert_eq!(authority::observe_witnesses(&witnesses, &registry, &root.verifying_key()).unwrap(), expected.witness_log);
            fs::remove_dir_all(registry.parent().unwrap()).unwrap();
        }
    }
}
