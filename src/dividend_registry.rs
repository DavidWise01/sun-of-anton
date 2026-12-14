//! HEGEMON-UBI-005: privacy-preserving equal-dividend proposal registry.
//! Pseudonymous tags are opaque 32-byte tokens; no names or payment credentials.
//! Human eligibility assertions are inputs, not verified by this computation.
//! This module produces a proposal/commitment only and never performs settlement.
//! Canonical commitment encoding is shared byte-for-byte with the browser chamber:
//! domain bytes, u64-BE auth byte length, auth UTF-8 bytes, five u64-BE fields,
//! then lexicographically sorted opaque tags.

use sha2::{Digest, Sha256};
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EligibilityAttestation {
    /// Opaque stable token supplied by a separate, privacy-preserving authority.
    /// It must not encode a name, address, account number, or other PII.
    pub beneficiary_tag: [u8; 32],
    /// Human/institutional eligibility decision supplied as an attestation.
    pub eligible: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DividendAuthorization {
    pub authorization_id: &'static str,
    pub authorized_by_record: &'static str,
    /// Assertion that appropriate human approval has been recorded elsewhere.
    /// This is not a cryptographic signature or identity verification.
    pub human_approval_recorded: bool,
    pub maximum_total_distribution: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DividendBatch {
    pub authorization_id: &'static str,
    pub eligible_beneficiaries: u64,
    pub equal_amount_per_person: u64,
    pub total_proposed_distribution: u64,
    pub opening_pool_balance: u64,
    pub protected_reserve: u64,
    pub closing_pool_balance: u64,
    pub unallocated_remainder: u64,
    pub allocation_commitment: [u8; 32],
    pub settlement_executed: bool,
}

/// Constructs an equal-per-person allocation proposal from a complete
/// attestation slice. Duplicate pseudonyms, ineligible entries and missing
/// human authorization fail closed. No individual records leave this function.
pub fn build_equal_dividend_batch(
    attestations: &[EligibilityAttestation],
    opening_pool_balance: u64,
    protected_reserve: u64,
    target_per_person: u64,
    authorization: DividendAuthorization,
) -> Result<DividendBatch, &'static str> {
    if authorization.authorization_id.trim().is_empty()
        || authorization.authorized_by_record.trim().is_empty()
        || !authorization.human_approval_recorded
    {
        return Err("HOLD: human authorization record missing");
    }
    if attestations.is_empty() {
        return Err("HOLD: empty eligibility registry");
    }
    if opening_pool_balance < protected_reserve {
        return Err("HOLD: protected reserve already underfunded");
    }
    if attestations.len() > u64::MAX as usize {
        return Err("HOLD: beneficiary count overflow");
    }

    let mut seen = BTreeSet::new();
    for attestation in attestations {
        if attestation.beneficiary_tag == [0; 32] {
            return Err("HOLD: empty pseudonymous beneficiary tag");
        }
        if !seen.insert(attestation.beneficiary_tag) {
            return Err("HOLD: duplicate beneficiary tag");
        }
        if !attestation.eligible {
            return Err("HOLD: eligibility attestation not affirmative");
        }
    }

    let count = attestations.len() as u64;
    let spendable = opening_pool_balance - protected_reserve;
    let affordable = spendable / count;
    let equal_amount = core::cmp::min(target_per_person, affordable);
    let total = equal_amount.checked_mul(count)
        .ok_or("HOLD: distribution arithmetic overflow")?;
    if total > authorization.maximum_total_distribution {
        return Err("HOLD: distribution exceeds human authorization ceiling");
    }
    let closing = opening_pool_balance - total;
    if closing < protected_reserve {
        return Err("HOLD: protected reserve invariant");
    }

    // Canonical commitment: domain separator, authorization reference,
    // counts and sorted opaque beneficiary tags. Raw attestations are not
    // returned or persisted by this function.
    let mut canonical = b"ANTON/UBI/DIVIDEND-BATCH/1".to_vec();
    canonical.extend_from_slice(&(authorization.authorization_id.len() as u64).to_be_bytes());
    canonical.extend_from_slice(authorization.authorization_id.as_bytes());
    canonical.extend_from_slice(&count.to_be_bytes());
    canonical.extend_from_slice(&equal_amount.to_be_bytes());
    canonical.extend_from_slice(&total.to_be_bytes());
    canonical.extend_from_slice(&opening_pool_balance.to_be_bytes());
    canonical.extend_from_slice(&protected_reserve.to_be_bytes());
    for tag in seen.iter() { canonical.extend_from_slice(tag); }
    let allocation_commitment: [u8; 32] = Sha256::digest(&canonical).into();

    Ok(DividendBatch {
        authorization_id: authorization.authorization_id,
        eligible_beneficiaries: count,
        equal_amount_per_person: equal_amount,
        total_proposed_distribution: total,
        opening_pool_balance,
        protected_reserve,
        closing_pool_balance: closing,
        unallocated_remainder: spendable - total,
        allocation_commitment,
        settlement_executed: false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tags() -> [EligibilityAttestation; 5] {
        [
            EligibilityAttestation { beneficiary_tag: [1; 32], eligible: true },
            EligibilityAttestation { beneficiary_tag: [2; 32], eligible: true },
            EligibilityAttestation { beneficiary_tag: [3; 32], eligible: true },
            EligibilityAttestation { beneficiary_tag: [4; 32], eligible: true },
            EligibilityAttestation { beneficiary_tag: [5; 32], eligible: true },
        ]
    }

    fn auth() -> DividendAuthorization {
        DividendAuthorization {
            authorization_id: "HUMAN-UBI-APPROVAL-005",
            authorized_by_record: "PUBLIC-BOARD-MINUTES-005",
            human_approval_recorded: true,
            maximum_total_distribution: 8_000,
        }
    }

    #[test]
    fn equal_distribution_preserves_reserve_and_conserves_pool() {
        let batch = build_equal_dividend_batch(&tags(), 10_000, 2_000, 2_000, auth()).unwrap();
        assert_eq!(batch.eligible_beneficiaries, 5);
        assert_eq!(batch.equal_amount_per_person, 1_600);
        assert_eq!(batch.total_proposed_distribution, 8_000);
        assert_eq!(batch.closing_pool_balance, 2_000);
        assert_eq!(batch.unallocated_remainder, 0);
        assert_eq!(batch.opening_pool_balance,
            batch.total_proposed_distribution + batch.closing_pool_balance);
        assert!(!batch.settlement_executed);
    }

    #[test]
    fn remainder_stays_in_pool_and_is_not_differentially_allocated() {
        let batch = build_equal_dividend_batch(&tags(), 1_013, 200, 500, auth()).unwrap();
        assert_eq!(batch.equal_amount_per_person, 162);
        assert_eq!(batch.total_proposed_distribution, 810);
        assert_eq!(batch.unallocated_remainder, 3);
        assert_eq!(batch.closing_pool_balance, 203);
    }

    #[test]
    fn rejects_duplicate_and_zero_tags() {
        let mut records = tags();
        records[4].beneficiary_tag = records[0].beneficiary_tag;
        assert_eq!(
            build_equal_dividend_batch(&records, 10_000, 2_000, 1_000, auth()),
            Err("HOLD: duplicate beneficiary tag")
        );
        let mut records = tags();
        records[0].beneficiary_tag = [0; 32];
        assert_eq!(
            build_equal_dividend_batch(&records, 10_000, 2_000, 1_000, auth()),
            Err("HOLD: empty pseudonymous beneficiary tag")
        );
    }

    #[test]
    fn rejects_nonaffirmative_eligibility() {
        let mut records = tags();
        records[2].eligible = false;
        assert_eq!(
            build_equal_dividend_batch(&records, 10_000, 2_000, 1_000, auth()),
            Err("HOLD: eligibility attestation not affirmative")
        );
    }

    #[test]
    fn rejects_missing_human_approval() {
        let mut authorization = auth();
        authorization.human_approval_recorded = false;
        assert_eq!(
            build_equal_dividend_batch(&tags(), 10_000, 2_000, 1_000, authorization),
            Err("HOLD: human authorization record missing")
        );
    }

    #[test]
    fn rejects_reserve_and_authorization_ceiling_breaches() {
        assert_eq!(
            build_equal_dividend_batch(&tags(), 1_999, 2_000, 100, auth()),
            Err("HOLD: protected reserve already underfunded")
        );
        let mut authorization = auth();
        authorization.maximum_total_distribution = 7_999;
        assert_eq!(
            build_equal_dividend_batch(&tags(), 10_000, 2_000, 2_000, authorization),
            Err("HOLD: distribution exceeds human authorization ceiling")
        );
    }

    #[test]
    fn order_independent_commitment_and_changed_population_detection() {
        let records = tags();
        let a = build_equal_dividend_batch(&records, 10_000, 2_000, 1_000, auth()).unwrap();
        let reversed = [records[4],records[3],records[2],records[1],records[0]];
        let b = build_equal_dividend_batch(&reversed, 10_000, 2_000, 1_000, auth()).unwrap();
        assert_eq!(a.allocation_commitment, b.allocation_commitment);
        let mut changed = records;
        changed[0].beneficiary_tag = [9; 32];
        let c = build_equal_dividend_batch(&changed, 10_000, 2_000, 1_000, auth()).unwrap();
        assert_ne!(a.allocation_commitment, c.allocation_commitment);
    }

    #[test]
    fn rejects_empty_registry() {
        assert_eq!(
            build_equal_dividend_batch(&[], 10_000, 2_000, 1_000, auth()),
            Err("HOLD: empty eligibility registry")
        );
    }
}
