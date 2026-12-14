//! SPARK-002: typed boundary between the human-facing SPARK interface
//! and Anton's Rust observation/proposal modules.
//!
//! Observation is read-only. Proposal preparation is a distinct typed path.
//! No API in this module settles money, changes eligibility, or mutates UEP history.

use crate::{dividend_registry, ubi, utility_ledger};

pub const SPARK_BRIDGE_SCHEMA: &str = "SPARK/BRIDGE/2";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObservationStatus {
    ReadOnly,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PolicyCard {
    pub name: &'static str,
    pub mean_unmet_cents: u64,
    pub mean_dividends_cents: u64,
    pub mean_central_reserve_cents: u64,
    pub mean_final_backlog_cents: u64,
    pub shortfall_paths: u32,
    pub subset_gates: ubi::GateScreen,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SystemObservation {
    pub schema: &'static str,
    pub status: ObservationStatus,
    pub uep_histories: u64,
    pub uep_population: u64,
    pub uep_parity_checks: u64,
    pub uep_policy_periods: u64,
    pub policies: [PolicyCard; 6],
    pub utility_sectors: [&'static str; 9],
    pub settlement_executed: bool,
}

/// Snapshot of the retained R20 report and utility register. It is intentionally
/// copied into a typed value; it does not expose mutable ledger handles.
pub fn observe_system() -> SystemObservation {
    let policies = core::array::from_fn(|i| {
        let p = ubi::R20_POLICIES[i];
        PolicyCard {
            name: p.name,
            mean_unmet_cents: p.mean_unmet_cents,
            mean_dividends_cents: p.mean_dividends_cents,
            mean_central_reserve_cents: p.mean_central_reserve_cents,
            mean_final_backlog_cents: p.mean_final_backlog_cents,
            shortfall_paths: p.shortfall_paths,
            subset_gates: p.subset_gates,
        }
    });
    SystemObservation {
        schema: SPARK_BRIDGE_SCHEMA,
        status: ObservationStatus::ReadOnly,
        uep_histories: ubi::UEP_HISTORIES,
        uep_population: ubi::UEP_POPULATION,
        uep_parity_checks: ubi::UEP_PARITY_CHECKS,
        uep_policy_periods: ubi::UEP_POLICY_PERIODS,
        policies,
        utility_sectors: utility_ledger::UTILITY_SECTORS,
        settlement_executed: false,
    }
}

/// Proposal request is deliberately distinct from SystemObservation.
/// Callers must supply the existing lower-level authorization records.
pub enum ProposalRequest<'a> {
    CommonPool {
        receipts: &'a [utility_ledger::UtilityReceipt],
        authorization: utility_ledger::PoolAuthorization,
    },
    EqualDividend {
        attestations: &'a [dividend_registry::EligibilityAttestation],
        opening_pool_balance: u64,
        protected_reserve: u64,
        target_per_person: u64,
        authorization: dividend_registry::DividendAuthorization,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProposalDraft {
    CommonPool(utility_ledger::PoolProposal),
    EqualDividend(dividend_registry::DividendBatch),
}

/// Validates and prepares a proposal only. This method cannot execute settlement.
pub fn prepare_proposal(request: ProposalRequest<'_>) -> Result<ProposalDraft, &'static str> {
    match request {
        ProposalRequest::CommonPool { receipts, authorization } => {
            utility_ledger::propose_common_pool_circulation(receipts, authorization)
                .map(ProposalDraft::CommonPool)
        }
        ProposalRequest::EqualDividend {
            attestations,
            opening_pool_balance,
            protected_reserve,
            target_per_person,
            authorization,
        } => {
            dividend_registry::build_equal_dividend_batch(
                attestations,
                opening_pool_balance,
                protected_reserve,
                target_per_person,
                authorization,
            ).map(ProposalDraft::EqualDividend)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn observation_is_typed_read_only_and_carries_the_retained_snapshot() {
        let observed = observe_system();
        assert_eq!(observed.schema, "SPARK/BRIDGE/2");
        assert_eq!(observed.status, ObservationStatus::ReadOnly);
        assert_eq!(observed.uep_histories, 21_504);
        assert_eq!(observed.uep_population, 65_536);
        assert_eq!(observed.uep_parity_checks, 32_256);
        assert_eq!(observed.uep_policy_periods, 1_032_192);
        assert_eq!(observed.policies.len(), 6);
        assert_eq!(observed.utility_sectors.len(), 9);
        assert!(!observed.settlement_executed);
        assert_eq!(observed.policies.iter().filter(|p| p.subset_gates == ubi::GateScreen::Pass).count(), 3);
    }

    #[test]
    fn policy_observation_does_not_offer_mutable_history_or_auto_selection() {
        let observed = observe_system();
        assert!(observed.policies.iter().any(|p| p.name == "fixed"));
        assert!(observed.policies.iter().any(|p| p.name == "hybrid"));
        assert!(observed.policies.iter().all(|p| {
            p.subset_gates == ubi::GateScreen::Pass || p.subset_gates == ubi::GateScreen::Hold
        }));
    }

    #[test]
    fn proposal_path_is_separate_and_requires_utility_authorization() {
        let utility = utility_ledger::UtilityPeriod {
            sector: "water",
            opening_operating_cash: 500,
            public_appropriations: 300,
            earned_revenue: 250,
            operating_costs: 400,
            opening_restricted_reserve: 600,
            reserve_release: 50,
            reserve_deposit: 100,
            operating_cash_floor: 200,
            restricted_reserve_floor: 500,
            proposed_ubi_surplus_transfer: 100,
        };
        let receipt = utility_ledger::reconcile_utility(utility).unwrap();
        let authorization = utility_ledger::PoolAuthorization {
            authorization_id: "SPARK-TEST-POOL-001",
            authorized_by: "HUMAN-TEST-RECORD",
            human_approval_recorded: true,
            maximum_total_transfer: 100,
            opening_pool_balance: 1_000,
            protected_pool_reserve: 400,
            proposed_dividend_distribution: 500,
        };
        let draft = prepare_proposal(ProposalRequest::CommonPool {
            receipts: &[receipt],
            authorization,
        }).unwrap();
        match draft {
            ProposalDraft::CommonPool(p) => {
                assert_eq!(p.total_utility_surplus_proposed, 100);
                assert_eq!(p.closing_pool_balance, 600);
                assert_eq!(p.total_sources, p.total_uses);
            }
            ProposalDraft::EqualDividend(_) => panic!("wrong proposal type"),
        }
    }

    #[test]
    fn individual_dividend_proposal_remains_human_authorized_and_unsettled() {
        let tags = [
            dividend_registry::EligibilityAttestation { beneficiary_tag: [1;32], eligible: true },
            dividend_registry::EligibilityAttestation { beneficiary_tag: [2;32], eligible: true },
        ];
        let authorization = dividend_registry::DividendAuthorization {
            authorization_id: "SPARK-TEST-DIVIDEND-001",
            authorized_by_record: "HUMAN-TEST-RECORD",
            human_approval_recorded: true,
            maximum_total_distribution: 800,
        };
        let draft = prepare_proposal(ProposalRequest::EqualDividend {
            attestations: &tags,
            opening_pool_balance: 1_000,
            protected_reserve: 200,
            target_per_person: 400,
            authorization,
        }).unwrap();
        match draft {
            ProposalDraft::EqualDividend(batch) => {
                assert_eq!(batch.equal_amount_per_person, 400);
                assert_eq!(batch.total_proposed_distribution, 800);
                assert_eq!(batch.closing_pool_balance, 200);
                assert!(!batch.settlement_executed);
            }
            ProposalDraft::CommonPool(_) => panic!("wrong proposal type"),
        }
    }

    #[test]
    fn proposal_path_fails_closed_when_human_approval_is_absent() {
        let tags = [dividend_registry::EligibilityAttestation {
            beneficiary_tag: [7;32], eligible: true
        }];
        let authorization = dividend_registry::DividendAuthorization {
            authorization_id: "SPARK-TEST-DENIED",
            authorized_by_record: "UNAPPROVED",
            human_approval_recorded: false,
            maximum_total_distribution: 100,
        };
        assert_eq!(
            prepare_proposal(ProposalRequest::EqualDividend {
                attestations: &tags,
                opening_pool_balance: 1_000,
                protected_reserve: 100,
                target_per_person: 100,
                authorization,
            }),
            Err("HOLD: human authorization record missing")
        );
    }
}
