//! SPARK-003: append-only human proposal-review receipts.
//! These records preserve review outcomes. They are not legal approvals,
//! cryptographic reviewer identities, or settlement authorizations.

use sha2::{Digest, Sha256};
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReviewDecision {
    AdvanceToNextHumanReview,
    ReturnForCorrection,
    DeclineProposal,
    Defer,
}

impl ReviewDecision {
    fn code(self) -> u8 {
        match self {
            Self::AdvanceToNextHumanReview => 1,
            Self::ReturnForCorrection => 2,
            Self::DeclineProposal => 3,
            Self::Defer => 4,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReviewInput {
    pub proposal_commitment: [u8; 32],
    /// Opaque reviewer-record reference, not a verified identity.
    pub reviewer_record: &'static str,
    pub decision: ReviewDecision,
    /// Controlled reason code; avoid personal or sensitive narrative.
    pub reason_code: &'static str,
    /// Monotonic logical review tick supplied by the caller.
    pub review_tick: u64,
    /// Assertion that an actual human review event occurred.
    pub human_review_confirmed: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DecisionReceipt {
    pub sequence: u64,
    pub proposal_commitment: [u8; 32],
    pub reviewer_record: &'static str,
    pub decision: ReviewDecision,
    pub reason_code: &'static str,
    pub review_tick: u64,
    pub previous_receipt_hash: [u8; 32],
    pub receipt_hash: [u8; 32],
    /// SPARK review cannot itself approve a payment or legal entitlement.
    pub settlement_authorized: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DecisionLog {
    capacity: usize,
    entries: Vec<DecisionReceipt>,
}

const DOMAIN: &[u8] = b"ANTON/SPARK/GOVERNANCE-RECEIPT/1";

fn append_bytes(dst: &mut Vec<u8>, bytes: &[u8]) {
    dst.extend_from_slice(&(bytes.len() as u64).to_be_bytes());
    dst.extend_from_slice(bytes);
}

fn receipt_digest(
    sequence: u64,
    proposal: &[u8; 32],
    reviewer: &str,
    decision: ReviewDecision,
    reason: &str,
    review_tick: u64,
    previous: &[u8; 32],
) -> [u8; 32] {
    let mut bytes = Vec::with_capacity(160);
    bytes.extend_from_slice(DOMAIN);
    bytes.extend_from_slice(&sequence.to_be_bytes());
    bytes.extend_from_slice(proposal);
    append_bytes(&mut bytes, reviewer.as_bytes());
    bytes.push(decision.code());
    append_bytes(&mut bytes, reason.as_bytes());
    bytes.extend_from_slice(&review_tick.to_be_bytes());
    bytes.extend_from_slice(previous);
    Sha256::digest(bytes).into()
}

impl DecisionLog {
    pub fn new(capacity: usize) -> Self {
        Self { capacity, entries: Vec::new() }
    }

    pub fn entries(&self) -> &[DecisionReceipt] {
        &self.entries
    }

    pub fn head(&self) -> [u8; 32] {
        self.entries.last().map(|r| r.receipt_hash).unwrap_or([0; 32])
    }

    pub fn append(&mut self, input: ReviewInput) -> Result<&DecisionReceipt, &'static str> {
        if self.entries.len() >= self.capacity {
            return Err("HOLD: decision log capacity reached");
        }
        if input.proposal_commitment == [0; 32] {
            return Err("HOLD: empty proposal commitment");
        }
        if input.reviewer_record.trim().is_empty() || input.reason_code.trim().is_empty() {
            return Err("HOLD: reviewer and reason references required");
        }
        if !input.human_review_confirmed {
            return Err("HOLD: human review event not confirmed");
        }
        if self.entries.iter().any(|r| r.proposal_commitment == input.proposal_commitment) {
            return Err("HOLD: proposal already has a review receipt");
        }
        if self.entries.last().is_some_and(|r| input.review_tick <= r.review_tick) {
            return Err("HOLD: review tick must advance monotonically");
        }
        let sequence = u64::try_from(self.entries.len())
            .map_err(|_| "HOLD: decision sequence overflow")?
            .checked_add(1).ok_or("HOLD: decision sequence overflow")?;
        let previous = self.head();
        let digest = receipt_digest(
            sequence,
            &input.proposal_commitment,
            input.reviewer_record,
            input.decision,
            input.reason_code,
            input.review_tick,
            &previous,
        );
        self.entries.push(DecisionReceipt {
            sequence,
            proposal_commitment: input.proposal_commitment,
            reviewer_record: input.reviewer_record,
            decision: input.decision,
            reason_code: input.reason_code,
            review_tick: input.review_tick,
            previous_receipt_hash: previous,
            receipt_hash: digest,
            settlement_authorized: false,
        });
        Ok(self.entries.last().expect("receipt appended"))
    }

    /// Recomputes sequence, predecessor links, decisions and every digest.
    pub fn verify(&self) -> bool {
        if self.entries.len() > self.capacity { return false; }
        let mut proposals = BTreeSet::new();
        let mut previous = [0u8; 32];
        let mut last_tick = None;
        for (index, receipt) in self.entries.iter().enumerate() {
            let expected_sequence = match u64::try_from(index).ok().and_then(|n| n.checked_add(1)) {
                Some(n) => n,
                None => return false,
            };
            if receipt.sequence != expected_sequence
                || receipt.previous_receipt_hash != previous
                || receipt.proposal_commitment == [0; 32]
                || receipt.reviewer_record.trim().is_empty()
                || receipt.reason_code.trim().is_empty()
                || receipt.settlement_authorized
                || !proposals.insert(receipt.proposal_commitment)
                || last_tick.is_some_and(|tick| receipt.review_tick <= tick)
            {
                return false;
            }
            let expected_hash = receipt_digest(
                receipt.sequence,
                &receipt.proposal_commitment,
                receipt.reviewer_record,
                receipt.decision,
                receipt.reason_code,
                receipt.review_tick,
                &previous,
            );
            if receipt.receipt_hash != expected_hash { return false; }
            previous = receipt.receipt_hash;
            last_tick = Some(receipt.review_tick);
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input(tag: u8, tick: u64, decision: ReviewDecision) -> ReviewInput {
        ReviewInput {
            proposal_commitment: [tag; 32],
            reviewer_record: "HUMAN-REVIEW-RECORD",
            decision,
            reason_code: "BOUNDED_REVIEW",
            review_tick: tick,
            human_review_confirmed: true,
        }
    }

    #[test]
    fn appends_hash_chained_receipts_without_settlement_authority() {
        let mut log = DecisionLog::new(4);
        let first = log.append(input(1, 10, ReviewDecision::AdvanceToNextHumanReview)).unwrap().clone();
        let second = log.append(input(2, 20, ReviewDecision::Defer)).unwrap().clone();
        assert_eq!(first.sequence, 1);
        assert_eq!(second.sequence, 2);
        assert_eq!(second.previous_receipt_hash, first.receipt_hash);
        assert!(!first.settlement_authorized);
        assert!(!second.settlement_authorized);
        assert!(log.verify());
    }

    #[test]
    fn return_for_correction_preserves_old_receipt_and_new_proposal_gets_new_receipt() {
        let mut log = DecisionLog::new(4);
        log.append(input(3, 10, ReviewDecision::ReturnForCorrection)).unwrap();
        log.append(input(4, 20, ReviewDecision::AdvanceToNextHumanReview)).unwrap();
        assert_eq!(log.entries().len(), 2);
        assert_eq!(log.entries()[0].decision, ReviewDecision::ReturnForCorrection);
        assert_eq!(log.entries()[1].proposal_commitment, [4; 32]);
        assert!(log.verify());
    }

    #[test]
    fn rejects_missing_human_review_empty_references_and_empty_commitment() {
        let mut log = DecisionLog::new(4);
        let mut v = input(1, 10, ReviewDecision::Defer);
        v.human_review_confirmed = false;
        assert_eq!(log.append(v), Err("HOLD: human review event not confirmed"));
        v = input(1, 10, ReviewDecision::Defer);
        v.reviewer_record = "";
        assert_eq!(log.append(v), Err("HOLD: reviewer and reason references required"));
        v = input(1, 10, ReviewDecision::Defer);
        v.reason_code = "";
        assert_eq!(log.append(v), Err("HOLD: reviewer and reason references required"));
        v = input(0, 10, ReviewDecision::Defer);
        assert_eq!(log.append(v), Err("HOLD: empty proposal commitment"));
    }

    #[test]
    fn rejects_duplicate_review_and_nonmonotonic_tick() {
        let mut log = DecisionLog::new(4);
        log.append(input(1, 10, ReviewDecision::Defer)).unwrap();
        assert_eq!(log.append(input(1, 20, ReviewDecision::DeclineProposal)), Err("HOLD: proposal already has a review receipt"));
        assert_eq!(log.append(input(2, 10, ReviewDecision::Defer)), Err("HOLD: review tick must advance monotonically"));
        assert!(log.verify());
    }

    #[test]
    fn rejects_capacity_exhaustion_without_mutating_history() {
        let mut log = DecisionLog::new(1);
        log.append(input(1, 10, ReviewDecision::Defer)).unwrap();
        let before = log.entries().to_vec();
        assert_eq!(log.append(input(2, 20, ReviewDecision::Defer)), Err("HOLD: decision log capacity reached"));
        assert_eq!(log.entries(), before.as_slice());
        assert!(log.verify());
    }

    #[test]
    fn detects_receipt_mutation_and_broken_predecessor() {
        let mut log = DecisionLog::new(4);
        log.append(input(1, 10, ReviewDecision::Defer)).unwrap();
        log.append(input(2, 20, ReviewDecision::AdvanceToNextHumanReview)).unwrap();
        log.entries[0].reason_code = "ALTERED";
        assert!(!log.verify());

        let mut log = DecisionLog::new(4);
        log.append(input(1, 10, ReviewDecision::Defer)).unwrap();
        log.append(input(2, 20, ReviewDecision::AdvanceToNextHumanReview)).unwrap();
        log.entries[1].previous_receipt_hash = [9; 32];
        assert!(!log.verify());
    }
}
