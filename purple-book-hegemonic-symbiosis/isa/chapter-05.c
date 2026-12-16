#include <stdint.h>
#include <stdbool.h>
typedef enum { HS_PASS, HS_HOLD, HS_REFUSE, HS_STOP } hs_result;
enum hs_contribution_opcode {
    HS_VOLUNTARY_CONTRIBUTION = 0x030501,
    HS_CARBON_CONTRIBUTION = 0x030502,
    HS_SILICON_CONTRIBUTION = 0x030503,
    HS_COLLECTIVE_KNOWLEDGE = 0x030504,
    HS_ALGORITHMIC_PARTICIPATION = 0x030505,
    HS_CONTRIBUTION_ATTRIBUTION = 0x030506,
    HS_CONTRIBUTION = 0x030507,
    HS_CREATIVE_ORIGIN = 0x030508,
    HS_UNMEASURED = 0x030509,
    HS_COMPENSATION = 0x03050A,
    HS_PUBLIC_CONTRIBUTION = 0x03050B,
    HS_CONTRIBUTION_INDEPENDENCE = 0x03050C,
    HS_CONTRIBUTION_CONSERVATION = 0x03050D
};
typedef struct {
    bool stop, refusal, authorized;
    bool baseline_eligible, baseline_funded;
    bool compensation_verified;
    uint64_t baseline, earned, available;
    uint16_t evidence;
} hs_contribution_context;
hs_result hs_baseline_evaluate(const hs_contribution_context *c) {
    if (!c) return HS_HOLD;
    if (c->stop) return HS_STOP;
    return c->baseline_eligible && c->baseline_funded &&
           c->baseline <= c->available ? HS_PASS : HS_HOLD;
}
hs_result hs_contribution_evaluate(uint32_t op, const hs_contribution_context *c) {
    if (!c) return HS_HOLD;
    if (c->stop) return HS_STOP;
    if (c->refusal) return HS_REFUSE;
    if (op < HS_VOLUNTARY_CONTRIBUTION || op > HS_CONTRIBUTION_CONSERVATION) return HS_HOLD;
    if (!c->authorized) return HS_HOLD;
    if (c->earned && !c->compensation_verified) return HS_HOLD;
    if (c->baseline > c->available || c->earned > c->available-c->baseline) return HS_HOLD;
    return (c->evidence & (1u << (op-HS_VOLUNTARY_CONTRIBUTION))) ? HS_PASS : HS_HOLD;
}
/* Separate advisory qualification paths; no transfers or entitlement determinations.
   Baseline evaluation does not depend on contribution refusal or earned amount.
   Caller-supplied evidence is not independently authenticated. */
