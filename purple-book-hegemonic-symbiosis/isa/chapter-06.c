#include <stdint.h>
#include <stdbool.h>
typedef enum { HS_PASS, HS_HOLD, HS_REFUSE, HS_STOP } hs_result;
typedef enum { ORIGIN_UNKNOWN, ORIGIN_DISPUTED, ORIGIN_VERIFIED } hs_origin_state;
enum hs_attribution_opcode {
    HS_ORIGIN = 0x030601,
    HS_AUTHORSHIP = 0x030602,
    HS_DISCOVERY = 0x030603,
    HS_TRANSFORMATION = 0x030604,
    HS_COLLECTIVE_ORIGIN = 0x030605,
    HS_HISTORICAL_EVIDENCE = 0x030606,
    HS_ATTRIBUTION = 0x030607,
    HS_INTELLECTUAL_BOUNDARY = 0x030608,
    HS_UNCERTAIN_ORIGIN = 0x030609,
    HS_CORRECTION = 0x03060A,
    HS_ORIGIN_PRIVACY = 0x03060B,
    HS_VALUE_ATTRIBUTION = 0x03060C,
    HS_ORIGIN_CONSERVATION = 0x03060D
};
typedef struct {
    bool stop, refusal, authorized, privacy_ok, retention_ok;
    bool claim_verified_origin;
    hs_origin_state origin;
    uint16_t evidence;
} hs_attribution_context;
hs_result hs_attribution_evaluate(uint32_t op, const hs_attribution_context *c) {
    if (!c) return HS_HOLD;
    if (c->stop) return HS_STOP;
    if (c->refusal) return HS_REFUSE;
    if (op < HS_ORIGIN || op > HS_ORIGIN_CONSERVATION) return HS_HOLD;
    if (!c->authorized || !c->privacy_ok || !c->retention_ok) return HS_HOLD;
    if (c->origin != ORIGIN_UNKNOWN && c->origin != ORIGIN_DISPUTED &&
        c->origin != ORIGIN_VERIFIED) return HS_HOLD;
    if (c->claim_verified_origin && c->origin != ORIGIN_VERIFIED) return HS_HOLD;
    if (op == HS_VALUE_ATTRIBUTION && c->origin != ORIGIN_VERIFIED) return HS_HOLD;
    return (c->evidence & (1u << (op-HS_ORIGIN))) ? HS_PASS : HS_HOLD;
}
/* Advisory provenance qualification only; no authentication, ownership decision,
   disclosure, deletion, or payment execution. Caller-supplied evidence. */
