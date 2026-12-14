//! HEGEMON-UBI-002: read-only bridge from the retained UEP-HEG-045R20
//! synthetic policy summary to a bounded equal-dividend reserve quote.
//!
//! This module does not execute payments, select a government policy, or
//! infer per-person entitlements from aggregate synthetic report metrics.
//! A UEP subset-gate PASS is only a screening result for further observation.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GateScreen { Pass, Hold }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PolicySnapshot {
    pub name: &'static str,
    pub mean_unmet_cents: u64,
    pub mean_dividends_cents: u64,
    pub mean_central_reserve_cents: u64,
    pub mean_final_backlog_cents: u64,
    pub shortfall_paths: u32,
    pub subset_gates: GateScreen,
}

/// Retained summary values from UEP-HEG-045R20 (21,504/65,536
/// deliberately selected synthetic histories; not a representative sample).
pub const R20_POLICIES: [PolicySnapshot;  6] = [
    PolicySnapshot { name: "adaptive", mean_unmet_cents: 878_752, mean_dividends_cents: 5_213_417, mean_central_reserve_cents: 2_112_481, mean_final_backlog_cents: 645_043, shortfall_paths: 7_426, subset_gates: GateScreen::Pass },
    PolicySnapshot { name: "diodic", mean_unmet_cents: 773_840, mean_dividends_cents: 4_063_959, mean_central_reserve_cents: 3_329_138, mean_final_backlog_cents: 559_338, shortfall_paths: 6_242, subset_gates: GateScreen::Hold },
    PolicySnapshot { name: "fixed", mean_unmet_cents: 882_621, mean_dividends_cents: 5_053_534, mean_central_reserve_cents: 2_242_510, mean_final_backlog_cents: 651_507, shortfall_paths: 7_441, subset_gates: GateScreen::Pass },
    PolicySnapshot { name: "guarded", mean_unmet_cents: 838_681, mean_dividends_cents: 4_862_261, mean_central_reserve_cents: 2_454_811, mean_final_backlog_cents: 615_274, shortfall_paths: 7_015, subset_gates: GateScreen::Hold },
    PolicySnapshot { name: "guarded18", mean_unmet_cents: 845_870, mean_dividends_cents: 4_903_793, mean_central_reserve_cents: 2_414_713, mean_final_backlog_cents: 620_722, shortfall_paths: 7_073, subset_gates: GateScreen::Hold },
    PolicySnapshot { name: "hybrid", mean_unmet_cents: 856_541, mean_dividends_cents: 4_960_054, mean_central_reserve_cents: 2_359_870, mean_final_backlog_cents: 628_681, shortfall_paths: 7_181, subset_gates: GateScreen::Pass },
];

pub const UEP_HISTORIES: u64 = 21_504;
pub const UEP_POPULATION: u64 = 65_536;
pub const UEP_PARITY_CHECKS: u64 = 32_256;
pub const UEP_POLICY_PERIODS: u64 = 1_032_192;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Budget {
    pub available_units: u64,
    pub reserve_floor_units: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EqualQuote {
    pub per_person_units: u64,
    pub eligible_people: u64,
    pub distributed_units: u64,
    pub retained_units: u64,
    pub reserve_floor_units: u64,
    pub unfilled_target_per_person: u64,
}

/// Observation-only quote. Floors equal grants to whole units; leftover
/// indivisible units remain in the pool. No transfer or settlement occurs.
pub fn quote_equal_dividend(
    budget: Budget,
    eligible_people: u64,
    target_per_person: u64,
) -> Result<EqualQuote, &'static str> {
    if eligible_people == 0 { return Err("HOLD: empty eligible population"); }
    if budget.available_units < budget.reserve_floor_units {
        return Err("HOLD: reserve floor already underfunded");
    }
    let spendable = budget.available_units - budget.reserve_floor_units;
    let affordable_per_person = spendable / eligible_people;
    let per_person = core::cmp::min(target_per_person, affordable_per_person);
    let distributed = per_person.checked_mul(eligible_people)
        .ok_or("HOLD: allocation overflow")?;
    let retained = budget.available_units - distributed;
    if retained < budget.reserve_floor_units {
        return Err("HOLD: reserve invariant");
    }
    Ok(EqualQuote {
        per_person_units: per_person,
        eligible_people,
        distributed_units: distributed,
        retained_units: retained,
        reserve_floor_units: budget.reserve_floor_units,
        unfilled_target_per_person: target_per_person - per_person,
    })
}

/// Screening status from the R20 aggregate report only. PASS permits
/// further scenario review; it never authorizes payments or policy adoption.
pub fn policy_screen(name: &str) -> Option<GateScreen> {
    R20_POLICIES.iter().find(|p| p.name == name).map(|p| p.subset_gates)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retained_r20_snapshot_is_complete() {
        assert_eq!(R20_POLICIES.len(), 6);
        assert_eq!((UEP_HISTORIES, UEP_POPULATION), (21_504, 65_536));
        assert_eq!(UEP_PARITY_CHECKS, 32_256);
        assert_eq!(UEP_POLICY_PERIODS, 1_032_192);
        assert_eq!(R20_POLICIES.iter().filter(|p| p.subset_gates == GateScreen::Pass).count(), 3);
        assert_eq!(policy_screen("fixed"), Some(GateScreen::Pass));
        assert_eq!(policy_screen("diodic"), Some(GateScreen::Hold));
        assert_eq!(policy_screen("unknown"), None);
    }

    #[test]
    fn equal_dividend_conserves_resources_and_reserve() {
        let q = quote_equal_dividend(
            Budget { available_units: 10_000, reserve_floor_units: 2_000 },
            5, 2_000,
        ).unwrap();
        assert_eq!(q.per_person_units, 1_600);
        assert_eq!(q.distributed_units, 8_000);
        assert_eq!(q.retained_units, 2_000);
        assert_eq!(q.unfilled_target_per_person, 400);
        assert_eq!(q.distributed_units + q.retained_units, 10_000);
    }

    #[test]
    fn remainder_stays_in_common_pool() {
        let q = quote_equal_dividend(
            Budget { available_units: 1_010, reserve_floor_units: 200 },
            3, 500,
        ).unwrap();
        assert_eq!(q.per_person_units, 270);
        assert_eq!(q.distributed_units, 810);
        assert_eq!(q.retained_units, 200);
    }

    #[test]
    fn no_payment_when_reserve_is_already_breached() {
        assert_eq!(
            quote_equal_dividend(Budget { available_units: 99, reserve_floor_units: 100 }, 5, 10),
            Err("HOLD: reserve floor already underfunded")
        );
    }

    #[test]
    fn invalid_population_is_rejected_and_max_budget_is_bounded() {
        assert!(quote_equal_dividend(Budget { available_units: 10, reserve_floor_units: 0 }, 0, 1).is_err());
        let q = quote_equal_dividend(
            Budget { available_units: u64::MAX, reserve_floor_units: 0 },
            u64::MAX, 2,
        ).unwrap();
        assert_eq!(q.per_person_units, 1);
        assert_eq!(q.distributed_units, u64::MAX);
        assert_eq!(q.retained_units, 0);
    }
}
