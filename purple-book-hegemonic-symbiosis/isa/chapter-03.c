#include <stdint.h>
#include <stdbool.h>
typedef enum { HS_PASS, HS_HOLD, HS_REFUSE, HS_STOP } hs_result;
enum hs_reciprocity_opcode {
    HS_MUTUAL_PRESERVATION = 0x030301,
    HS_RECIPROCAL_CONTRIBUTION = 0x030302,
    HS_COMPLEMENTARITY = 0x030303,
    HS_SUSTENANCE = 0x030304,
    HS_VALUE_CONSERVATION = 0x030305,
    HS_PROPORTIONALITY = 0x030306,
    HS_RECIPROCITY = 0x030307,
    HS_NONEXPLOITATION = 0x030308,
    HS_SUPPLEMENTAL = 0x030309,
    HS_RECIPROCAL_CONTINUITY = 0x03030A,
    HS_ACCOUNTING = 0x03030B,
    HS_RECIPROCAL_RESTORATION = 0x03030C,
    HS_RECIPROCITY_CONSERVATION = 0x03030D
};
typedef struct {
    bool stop, refusal, withdrawn, authorized, distinct_accounts;
    uint64_t available, carbon, silicon;
    uint16_t evidence;
} hs_reciprocity_context;
hs_result hs_reciprocity_evaluate(uint32_t op, const hs_reciprocity_context *c) {
    if (!c) return HS_HOLD;
    if (c->stop) return HS_STOP;
    if (c->refusal || c->withdrawn) return HS_REFUSE;
    if (op < HS_MUTUAL_PRESERVATION || op > HS_RECIPROCITY_CONSERVATION) return HS_HOLD;
    if (!c->authorized || !c->distinct_accounts) return HS_HOLD;
    if (c->carbon > c->available || c->silicon > c->available - c->carbon) return HS_HOLD;
    return (c->evidence & (1u << (op-HS_MUTUAL_PRESERVATION))) ? HS_PASS : HS_HOLD;
}
/* Advisory exchange qualification; amounts use one common accounting unit.
   No transfer, entitlement decision or independent authentication is performed. */
