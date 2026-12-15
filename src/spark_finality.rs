//! SPARK-005R4: read-only four-ledger custody reconciliation with retainer acknowledgements.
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
        spark_retainer::persistent::{self as retainer, RetainerPin},
    };

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct ExpectedPins {
        pub reviewer_registry: AuthorityPin,
        pub review_journal: CustodyPin,
        pub witness_log: AuthorityPin,
        pub retainer_log: RetainerPin,
    }

    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct ReconciliationReport {
        pub reviewer_registry_observed: AuthorityPin,
        pub review_journal_observed: CustodyPin,
        pub witness_log_observed: AuthorityPin,
        pub retainer_log_observed: RetainerPin,
        pub active_reviewers: usize,
        pub active_witnesses: usize,
        pub active_retainers: usize,
        pub distinct_witnesses_for_journal: usize,
        pub witness_quorum_required: usize,
        pub distinct_retainers_for_all_pins: usize,
        pub retainer_quorum_required: usize,
        pub reviewer_registry_pin_match: bool,
        pub review_journal_pin_match: bool,
        pub witness_log_pin_match: bool,
        pub witness_quorum_match: bool,
        pub retainer_log_pin_match: bool,
        pub retainer_quorum_match: bool,
        pub all_four_ledgers_reconciled: bool,
        pub cross_session_recovery_verified: bool,
        pub finality_verified: bool,
    }

    fn mismatch() -> std::io::Error {
        std::io::Error::new(std::io::ErrorKind::InvalidData, "SPARK-005R4 reconciliation HOLD")
    }

    fn witness_custody_pin(pin: CustodyPin) -> AuthorityPin {
        AuthorityPin { count: pin.count, head: pin.head }
    }

    /// Reconstructs all four persistent histories and compares them with
    /// externally supplied pins. It does not mutate or repair any store.
    pub fn verify_cross_session(
        reviewer_registry_root: &Path,
        review_journal_root: &Path,
        witness_log_root: &Path,
        retainer_log_root: &Path,
        root_authority: &VerifyingKey,
        expected: ExpectedPins,
        required_witnesses: usize,
        required_retainers: usize,
    ) -> std::io::Result<ReconciliationReport> {
        if required_witnesses < 2 || required_retainers < 2 { return Err(mismatch()); }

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

        let retainers = retainer::observe(
            retainer_log_root,
            reviewer_registry_root,
            root_authority,
            expected.reviewer_registry,
        )?;
        if retainers != expected.retainer_log { return Err(mismatch()); }
        let retained_by = retainer::verify_quorum(
            retainer_log_root,
            reviewer_registry_root,
            root_authority,
            expected.reviewer_registry,
            expected.review_journal,
            expected.witness_log,
            required_retainers,
        )?;
        if retained_by.len() < required_retainers { return Err(mismatch()); }

        Ok(ReconciliationReport {
            reviewer_registry_observed: registry.pin,
            review_journal_observed: journal,
            witness_log_observed: witnesses,
            retainer_log_observed: retainers,
            active_reviewers: registry.active_reviewers.len(),
            active_witnesses: registry.active_witnesses.len(),
            active_retainers: registry.active_retainers.len(),
            distinct_witnesses_for_journal: distinct.len(),
            witness_quorum_required: required_witnesses,
            distinct_retainers_for_all_pins: retained_by.len(),
            retainer_quorum_required: required_retainers,
            reviewer_registry_pin_match: true,
            review_journal_pin_match: true,
            witness_log_pin_match: true,
            witness_quorum_match: true,
            retainer_log_pin_match: true,
            retainer_quorum_match: true,
            all_four_ledgers_reconciled: true,
            // Supplied pin equality does not prove that pins were independently
            // retained off-host, nor that key holders are independent operators.
            cross_session_recovery_verified: false,
            finality_verified: false,
        })
    }

    /// Bounded retainer-log recovery using the independently retained
    /// retainer high-water and the current reviewer-registry high-water.
    pub fn recover_retainer_log(
        reviewer_registry_root:&Path,
        retainer_log_root:&Path,
        root_authority:&VerifyingKey,
        retained_retainer_pin:RetainerPin,
        retained_registry_pin:AuthorityPin,
    )->std::io::Result<RetainerPin>{
        let current=authority::observe_registry(reviewer_registry_root,root_authority)?;
        if current.pin!=retained_registry_pin{return Err(mismatch())}
        retainer::recover(retainer_log_root,reviewer_registry_root,root_authority,retained_retainer_pin,retained_registry_pin)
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

        fn prepared() -> (PathBuf, PathBuf, PathBuf, PathBuf, SigningKey, ExpectedPins) {
            let base = base();
            let registry = base.join("reviewer-registry");
            let journal = base.join("review-journal");
            let witnesses = base.join("witness-log");
            let retainers = base.join("retainer-log");
            let root = SigningKey::from_bytes(&[101; 32]);
            let reviewer = SigningKey::from_bytes(&[102; 32]);
            let w1 = SigningKey::from_bytes(&[103; 32]);
            let w2 = SigningKey::from_bytes(&[104; 32]);
            let r1 = SigningKey::from_bytes(&[105; 32]);
            let r2 = SigningKey::from_bytes(&[106; 32]);

            let mut rp = observe_registry(&registry, &root.verifying_key()).unwrap().pin;
            rp = append_key_event(&registry, rp, Action::Enroll, Role::Reviewer, &reviewer.verifying_key(), 10, &root).unwrap();
            rp = append_key_event(&registry, rp, Action::Enroll, Role::Witness, &w1.verifying_key(), 20, &root).unwrap();
            rp = append_key_event(&registry, rp, Action::Enroll, Role::Witness, &w2.verifying_key(), 30, &root).unwrap();
            rp = append_key_event(&registry, rp, Action::Enroll, Role::Retainer, &r1.verifying_key(), 40, &root).unwrap();
            rp = append_key_event(&registry, rp, Action::Enroll, Role::Retainer, &r2.verifying_key(), 50, &root).unwrap();

            let jp = initialize(&journal).unwrap();
            let (jp, _) = append_with_registry(
                &journal, &registry, jp, [1; 32], [11; 32], rp,
                Decision::Advance, 1, 60, &reviewer, &root.verifying_key()
            ).unwrap();

            let mut wp = observe_witnesses(&witnesses, &registry, &root.verifying_key()).unwrap();
            wp = append_witness_ack(&witnesses, &registry, &root.verifying_key(), wp, witness_custody_pin(jp), rp, [21; 32], 70, &w1).unwrap();
            wp = append_witness_ack(&witnesses, &registry, &root.verifying_key(), wp, witness_custody_pin(jp), rp, [22; 32], 80, &w2).unwrap();

            let mut tp = retainer::observe(&retainers, &registry, &root.verifying_key(), rp).unwrap();
            tp = retainer::append(&retainers, &registry, &root.verifying_key(), tp, jp, rp, wp, [31; 32], 90, &r1).unwrap().0;
            tp = retainer::append(&retainers, &registry, &root.verifying_key(), tp, jp, rp, wp, [32; 32], 100, &r2).unwrap().0;

            (registry, journal, witnesses, retainers, root, ExpectedPins {
                reviewer_registry: rp, review_journal: jp, witness_log: wp, retainer_log: tp,
            })
        }

        #[test]
        fn reconstructs_four_histories_with_two_witnesses_and_two_retainers() {
            let (registry, journal, witnesses, retainers, root, expected) = prepared();
            let report = verify_cross_session(
                &registry, &journal, &witnesses, &retainers, &root.verifying_key(), expected, 2, 2
            ).unwrap();
            assert!(report.reviewer_registry_pin_match);
            assert!(report.review_journal_pin_match);
            assert!(report.witness_log_pin_match);
            assert!(report.witness_quorum_match);
            assert!(report.retainer_log_pin_match);
            assert!(report.retainer_quorum_match);
            assert!(report.all_four_ledgers_reconciled);
            assert!(!report.cross_session_recovery_verified);
            assert!(!report.finality_verified);
            assert_eq!(report.active_reviewers, 1);
            assert_eq!(report.active_witnesses, 2);
            assert_eq!(report.active_retainers, 2);
            assert_eq!(report.distinct_witnesses_for_journal, 2);
            assert_eq!(report.distinct_retainers_for_all_pins, 2);
            fs::remove_dir_all(registry.parent().unwrap()).unwrap();
        }

        #[test]
        fn rejects_stale_or_substituted_registry_journal_and_witness_pins() {
            let (registry, journal, witnesses, retainers, root, expected) = prepared();
            let bad_registry = ExpectedPins { reviewer_registry: AuthorityPin { count: 0, head: [0; 32] }, ..expected };
            assert!(verify_cross_session(&registry, &journal, &witnesses, &retainers, &root.verifying_key(), bad_registry, 2, 2).is_err());
            let bad_journal = ExpectedPins { review_journal: CustodyPin { count: 0, head: [0; 32] }, ..expected };
            assert!(verify_cross_session(&registry, &journal, &witnesses, &retainers, &root.verifying_key(), bad_journal, 2, 2).is_err());
            let bad_witness = ExpectedPins { witness_log: AuthorityPin { count: 0, head: [0; 32] }, ..expected };
            assert!(verify_cross_session(&registry, &journal, &witnesses, &retainers, &root.verifying_key(), bad_witness, 2, 2).is_err());
            let bad_retainer = ExpectedPins { retainer_log: RetainerPin { count: 0, head: [0; 32] }, ..expected };
            assert!(verify_cross_session(&registry, &journal, &witnesses, &retainers, &root.verifying_key(), bad_retainer, 2, 2).is_err());
            fs::remove_dir_all(registry.parent().unwrap()).unwrap();
        }

        #[test]
        fn rejects_quorum_below_two_and_wrong_root_authority() {
            let (registry, journal, witnesses, retainers, root, expected) = prepared();
            assert!(verify_cross_session(&registry, &journal, &witnesses, &retainers, &root.verifying_key(), expected, 1, 2).is_err());
            assert!(verify_cross_session(&registry, &journal, &witnesses, &retainers, &root.verifying_key(), expected, 2, 1).is_err());
            let wrong = SigningKey::from_bytes(&[105; 32]);
            assert!(verify_cross_session(&registry, &journal, &witnesses, &retainers, &wrong.verifying_key(), expected, 2, 2).is_err());
            fs::remove_dir_all(registry.parent().unwrap()).unwrap();
        }

        #[test]
        fn review_recovery_requires_current_external_registry_pin() {
            let (registry, journal, witnesses, retainers, root, expected) = prepared();
            assert!(recover_review_journal(
                &registry, &journal, &root.verifying_key(), expected.review_journal,
                AuthorityPin { count: 0, head: [0; 32] }
            ).is_err());
            assert!(recover_retainer_log(
                &registry, &retainers, &root.verifying_key(), expected.retainer_log,
                AuthorityPin { count: 0, head: [0; 32] }
            ).is_err());
            assert_eq!(recover_retainer_log(
                &registry, &retainers, &root.verifying_key(), expected.retainer_log,
                expected.reviewer_registry
            ).unwrap(), expected.retainer_log);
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
