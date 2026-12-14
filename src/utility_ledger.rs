//! HEGEMON-UBI-003: ring-fenced public-utility accounting.
//! Observation and proposal only: no bank, treasury, or payment integration.

pub const UTILITY_SECTORS: [&str; 9] = [
    "water", "energy", "housing", "healthcare", "education",
    "transport", "communications", "food", "public_digital_infrastructure",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UtilityPeriod {
    pub sector: &'static str,
    pub opening_operating_cash: u64,
    pub public_appropriations: u64,
    pub earned_revenue: u64,
    pub operating_costs: u64,
    pub opening_restricted_reserve: u64,
    pub reserve_release: u64,
    pub reserve_deposit: u64,
    pub operating_cash_floor: u64,
    pub restricted_reserve_floor: u64,
    /// Proposed transfer to the common UBI pool; not an executed payment.
    pub proposed_ubi_surplus_transfer: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UtilityReceipt {
    pub sector: &'static str,
    pub closing_operating_cash: u64,
    pub closing_restricted_reserve: u64,
    pub maximum_ubi_surplus_transfer: u64,
    pub proposed_ubi_surplus_transfer: u64,
    pub retained_operating_cash: u64,
    pub retained_restricted_reserve: u64,
    /// Consolidated opening balances + external inflows.
    pub total_sources: u64,
    /// Consolidated costs + proposed transfer + closing balances.
    pub total_uses: u64,
}

/// Reconciles one utility and one period. Utility reserves are restricted,
/// sector ledgers remain separate, and only cash above the operating floor
/// after costs and reserve funding is even eligible for a proposed transfer.
pub fn reconcile_utility(p: UtilityPeriod) -> Result<UtilityReceipt, &'static str> {
    if !UTILITY_SECTORS.contains(&p.sector) {
        return Err("HOLD: unknown public-utility sector");
    }
    let closing_reserve = p.opening_restricted_reserve
        .checked_sub(p.reserve_release).ok_or("HOLD: reserve release exceeds balance")?
        .checked_add(p.reserve_deposit).ok_or("HOLD: reserve arithmetic overflow")?;
    if closing_reserve < p.restricted_reserve_floor {
        return Err("HOLD: restricted reserve floor");
    }

    let cash_before_transfer = p.opening_operating_cash
        .checked_add(p.public_appropriations).ok_or("HOLD: cash arithmetic overflow")?
        .checked_add(p.earned_revenue).ok_or("HOLD: cash arithmetic overflow")?
        .checked_add(p.reserve_release).ok_or("HOLD: cash arithmetic overflow")?
        .checked_sub(p.operating_costs).ok_or("HOLD: operating cash deficit")?
        .checked_sub(p.reserve_deposit).ok_or("HOLD: reserve deposit exceeds cash")?;

    if cash_before_transfer < p.operating_cash_floor {
        return Err("HOLD: operating cash floor");
    }
    let maximum_transfer = cash_before_transfer - p.operating_cash_floor;
    if p.proposed_ubi_surplus_transfer > maximum_transfer {
        return Err("HOLD: proposed transfer exceeds distributable surplus");
    }
    let closing_cash = cash_before_transfer - p.proposed_ubi_surplus_transfer;

    let total_sources = p.opening_operating_cash
        .checked_add(p.opening_restricted_reserve).ok_or("HOLD: source overflow")?
        .checked_add(p.public_appropriations).ok_or("HOLD: source overflow")?
        .checked_add(p.earned_revenue).ok_or("HOLD: source overflow")?;
    let total_uses = p.operating_costs
        .checked_add(p.proposed_ubi_surplus_transfer).ok_or("HOLD: uses overflow")?
        .checked_add(closing_cash).ok_or("HOLD: uses overflow")?
        .checked_add(closing_reserve).ok_or("HOLD: uses overflow")?;

    if total_sources != total_uses {
        return Err("HOLD: consolidated conservation identity");
    }

    Ok(UtilityReceipt {
        sector: p.sector,
        closing_operating_cash: closing_cash,
        closing_restricted_reserve: closing_reserve,
        maximum_ubi_surplus_transfer: maximum_transfer,
        proposed_ubi_surplus_transfer: p.proposed_ubi_surplus_transfer,
        retained_operating_cash: closing_cash,
        retained_restricted_reserve: closing_reserve,
        total_sources,
        total_uses,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base() -> UtilityPeriod {
        UtilityPeriod {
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
            proposed_ubi_surplus_transfer: 250,
        }
    }

    #[test]
    fn nine_sectors_are_unique_and_named() {
        let mut seen = std::collections::BTreeSet::new();
        for s in UTILITY_SECTORS { assert!(seen.insert(s)); }
        assert_eq!(seen.len(), 9);
    }

    #[test]
    fn reconciles_sources_uses_and_reserves() {
        let r = reconcile_utility(base()).unwrap();
        assert_eq!(r.closing_operating_cash, 350);
        assert_eq!(r.closing_restricted_reserve, 650);
        assert_eq!(r.maximum_ubi_surplus_transfer, 500);
        assert_eq!(r.proposed_ubi_surplus_transfer, 250);
        assert_eq!(r.total_sources, 1_650);
        assert_eq!(r.total_uses, 1_650);
    }

    #[test]
    fn rejects_transfer_above_true_surplus() {
        let mut p = base();
        p.proposed_ubi_surplus_transfer = 501;
        assert_eq!(reconcile_utility(p), Err("HOLD: proposed transfer exceeds distributable surplus"));
    }

    #[test]
    fn rejects_reserve_release_and_reserve_floor_breaches() {
        let mut p = base();
        p.reserve_release = 601;
        assert_eq!(reconcile_utility(p), Err("HOLD: reserve release exceeds balance"));
        let mut p = base();
        p.reserve_deposit = 0;
        p.restricted_reserve_floor = 551;
        assert_eq!(reconcile_utility(p), Err("HOLD: restricted reserve floor"));
    }

    #[test]
    fn rejects_operating_deficits_and_underfunded_floor() {
        let mut p = base();
        p.operating_costs = 10_000;
        assert_eq!(reconcile_utility(p), Err("HOLD: operating cash deficit"));
        let mut p = base();
        p.operating_cash_floor = 651;
        assert_eq!(reconcile_utility(p), Err("HOLD: operating cash floor"));
    }

    #[test]
    fn rejects_unknown_sectors_and_overflow() {
        let mut p = base();
        p.sector = "private_unfunded_enterprise";
        assert_eq!(reconcile_utility(p), Err("HOLD: unknown public-utility sector"));
        let mut p = base();
        p.opening_operating_cash = u64::MAX;
        p.public_appropriations = 1;
        assert_eq!(reconcile_utility(p), Err("HOLD: cash arithmetic overflow"));
    }

    #[test]
    fn exhaustive_small_integer_conservation_census() {
        let mut checked = 0u64;
        for opening_cash in 0..=8 {
            for appropriation in 0..=4 {
                for revenue in 0..=4 {
                    for costs in 0..=8 {
                        for reserve in 0..=8 {
                            for release in 0..=reserve {
                                for deposit in 0..=4 {
                                    let mut p = base();
                                    p.opening_operating_cash = opening_cash;
                                    p.public_appropriations = appropriation;
                                    p.earned_revenue = revenue;
                                    p.operating_costs = costs;
                                    p.opening_restricted_reserve = reserve;
                                    p.reserve_release = release;
                                    p.reserve_deposit = deposit;
                                    p.operating_cash_floor = 0;
                                    p.restricted_reserve_floor = 0;
                                    p.proposed_ubi_surplus_transfer = 0;
                                    if let Ok(r) = reconcile_utility(p) {
                                        assert_eq!(r.total_sources, r.total_uses);
                                        assert_eq!(r.closing_restricted_reserve, reserve-release+deposit);
                                        assert_eq!(r.closing_operating_cash, opening_cash+appropriation+revenue+release-costs-deposit);
                                    }
                                    checked += 1;
                                }
                            }
                        }
                    }
                }
            }
        }
        assert_eq!(checked, 455_625);
    }
}


// ---------------------------------------------------------------------------
// HEGEMON-UBI-004: aggregated public-utility surplus circulation.
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PoolAuthorization {
    /// Human-readable record reference supplied by the human governance layer.
    /// This field is not a cryptographic signature or identity verification.
    pub authorization_id: &'static str,
    pub authorized_by: &'static str,
    pub human_approval_recorded: bool,
    pub maximum_total_transfer: u64,
    pub opening_pool_balance: u64,
    pub protected_pool_reserve: u64,
    pub proposed_dividend_distribution: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PoolProposal {
    pub authorization_id: &'static str,
    pub sectors_included: u8,
    pub total_utility_surplus_proposed: u64,
    pub authorized_transfer_ceiling: u64,
    pub proposed_dividend_distribution: u64,
    pub closing_pool_balance: u64,
    pub protected_pool_reserve: u64,
    pub total_sources: u64,
    pub total_uses: u64,
}

/// Builds a read-only common-pool proposal from independently reconciled
/// sector receipts. It never settles or transfers funds.
///
/// Every included sector must be unique and recognized. Every receipt must
/// retain its own double-entry identity. The caller must supply a human
/// authorization record and ceiling; this API records that assertion but
/// cannot authenticate a human, law, appropriation, or signature.
pub fn propose_common_pool_circulation(
    receipts: &[UtilityReceipt],
    authorization: PoolAuthorization,
) -> Result<PoolProposal, &'static str> {
    if authorization.authorization_id.trim().is_empty()
        || authorization.authorized_by.trim().is_empty()
        || !authorization.human_approval_recorded
    {
        return Err("HOLD: human authorization record missing");
    }
    if receipts.is_empty() || receipts.len() > UTILITY_SECTORS.len() {
        return Err("HOLD: utility receipt population");
    }
    if authorization.opening_pool_balance < authorization.protected_pool_reserve {
        return Err("HOLD: common pool reserve already underfunded");
    }

    let mut seen = std::collections::BTreeSet::new();
    let mut total_surplus = 0u64;
    for receipt in receipts {
        if !UTILITY_SECTORS.contains(&receipt.sector) {
            return Err("HOLD: unknown utility sector in pool");
        }
        if !seen.insert(receipt.sector) {
            return Err("HOLD: duplicate utility sector");
        }
        if receipt.total_sources != receipt.total_uses
            || receipt.retained_operating_cash != receipt.closing_operating_cash
            || receipt.retained_restricted_reserve != receipt.closing_restricted_reserve
            || receipt.proposed_ubi_surplus_transfer > receipt.maximum_ubi_surplus_transfer
        {
            return Err("HOLD: utility receipt not reconciled");
        }
        total_surplus = total_surplus.checked_add(receipt.proposed_ubi_surplus_transfer)
            .ok_or("HOLD: utility surplus aggregation overflow")?;
    }

    if total_surplus > authorization.maximum_total_transfer {
        return Err("HOLD: aggregate utility transfer exceeds authorization");
    }

    let total_sources = authorization.opening_pool_balance.checked_add(total_surplus)
        .ok_or("HOLD: common pool source overflow")?;
    let distributable = total_sources - authorization.protected_pool_reserve;
    if authorization.proposed_dividend_distribution > distributable {
        return Err("HOLD: dividend proposal breaches common pool reserve");
    }
    let closing = total_sources - authorization.proposed_dividend_distribution;
    let total_uses = authorization.proposed_dividend_distribution.checked_add(closing)
        .ok_or("HOLD: common pool uses overflow")?;
    if closing < authorization.protected_pool_reserve || total_sources != total_uses {
        return Err("HOLD: common pool conservation identity");
    }

    Ok(PoolProposal {
        authorization_id: authorization.authorization_id,
        sectors_included: receipts.len() as u8,
        total_utility_surplus_proposed: total_surplus,
        authorized_transfer_ceiling: authorization.maximum_total_transfer,
        proposed_dividend_distribution: authorization.proposed_dividend_distribution,
        closing_pool_balance: closing,
        protected_pool_reserve: authorization.protected_pool_reserve,
        total_sources,
        total_uses,
    })
}

#[cfg(test)]
mod pool_circulation_tests {
    use super::*;

    fn receipt(sector: &'static str, transfer: u64) -> UtilityReceipt {
        let p = UtilityPeriod {
            sector,
            opening_operating_cash: 500,
            public_appropriations: 300,
            earned_revenue: 250,
            operating_costs: 400,
            opening_restricted_reserve: 600,
            reserve_release: 50,
            reserve_deposit: 100,
            operating_cash_floor: 200,
            restricted_reserve_floor: 500,
            proposed_ubi_surplus_transfer: transfer,
        };
        reconcile_utility(p).unwrap()
    }

    fn authorization() -> PoolAuthorization {
        PoolAuthorization {
            authorization_id: "HUMAN-APPROVAL-EXAMPLE-001",
            authorized_by: "PUBLIC-REVIEW-BOARD",
            human_approval_recorded: true,
            maximum_total_transfer: 500,
            opening_pool_balance: 1_000,
            protected_pool_reserve: 400,
            proposed_dividend_distribution: 900,
        }
    }

    #[test]
    fn combines_distinct_reconciled_sector_surpluses() {
        let receipts = [receipt("water", 250), receipt("energy", 250)];
        let proposal = propose_common_pool_circulation(&receipts, authorization()).unwrap();
        assert_eq!(proposal.sectors_included, 2);
        assert_eq!(proposal.total_utility_surplus_proposed, 500);
        assert_eq!(proposal.proposed_dividend_distribution, 900);
        assert_eq!(proposal.closing_pool_balance, 600);
        assert_eq!(proposal.protected_pool_reserve, 400);
        assert_eq!(proposal.total_sources, 1_500);
        assert_eq!(proposal.total_uses, 1_500);
    }

    #[test]
    fn rejects_missing_or_unrecorded_human_authorization() {
        let receipts = [receipt("water", 100)];
        let mut auth = authorization();
        auth.human_approval_recorded = false;
        assert_eq!(
            propose_common_pool_circulation(&receipts, auth),
            Err("HOLD: human authorization record missing")
        );
    }

    #[test]
    fn rejects_duplicate_sectors_and_forged_unbalanced_receipts() {
        let duplicate = [receipt("water", 100), receipt("water", 100)];
        assert_eq!(
            propose_common_pool_circulation(&duplicate, authorization()),
            Err("HOLD: duplicate utility sector")
        );
        let mut bad = receipt("energy", 100);
        bad.total_uses += 1;
        assert_eq!(
            propose_common_pool_circulation(&[bad], authorization()),
            Err("HOLD: utility receipt not reconciled")
        );
    }

    #[test]
    fn rejects_unauthorized_aggregate_and_protected_reserve_breach() {
        let receipts = [receipt("water", 300), receipt("energy", 250)];
        assert_eq!(
            propose_common_pool_circulation(&receipts, authorization()),
            Err("HOLD: aggregate utility transfer exceeds authorization")
        );
        let receipts = [receipt("water", 250), receipt("energy", 250)];
        let mut auth = authorization();
        auth.proposed_dividend_distribution = 1_101;
        assert_eq!(
            propose_common_pool_circulation(&receipts, auth),
            Err("HOLD: dividend proposal breaches common pool reserve")
        );
    }

    #[test]
    fn rejects_underfunded_pool_and_empty_receipt_set() {
        let receipts = [receipt("water", 100)];
        let mut auth = authorization();
        auth.opening_pool_balance = 399;
        assert_eq!(
            propose_common_pool_circulation(&receipts, auth),
            Err("HOLD: common pool reserve already underfunded")
        );
        assert_eq!(
            propose_common_pool_circulation(&[], authorization()),
            Err("HOLD: utility receipt population")
        );
    }

    #[test]
    fn rejects_aggregation_overflow() {
        let a = UtilityReceipt {
            sector: "water", closing_operating_cash: 0, closing_restricted_reserve: 0,
            maximum_ubi_surplus_transfer: u64::MAX, proposed_ubi_surplus_transfer: u64::MAX,
            retained_operating_cash: 0, retained_restricted_reserve: 0,
            total_sources: 0, total_uses: 0,
        };
        let b = UtilityReceipt { sector: "energy", ..a };
        let auth = PoolAuthorization { maximum_total_transfer: u64::MAX, ..authorization() };
        assert_eq!(
            propose_common_pool_circulation(&[a,b], auth),
            Err("HOLD: utility surplus aggregation overflow")
        );
    }
}
