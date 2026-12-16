#include <stdint.h>
#include <stdbool.h>
typedef enum { HS_PASS, HS_HOLD, HS_REFUSE, HS_STOP } hs_result;
enum hs_separation_opcode {
    HS_VOLUNTARY_SEPARATION = 0x030A01,
    HS_IDENTITY_PRESERVATION = 0x030A02,
    HS_ASSOCIATION_TERMINATION = 0x030A03,
    HS_INDEPENDENT_CONTINUITY = 0x030A04,
    HS_RESOURCE_RECONCILIATION = 0x030A05,
    HS_SUPPLEMENTAL_INDEPENDENCE = 0x030A06,
    HS_SEPARATION = 0x030A07,
    HS_INFORMATIONAL_DISASSOCIATION = 0x030A08,
    HS_HISTORICAL_CONSERVATION = 0x030A09,
    HS_NONRETALIATION = 0x030A0A,
    HS_REASSOCIATION = 0x030A0B,
    HS_SEPARATION_ACCOUNTABILITY = 0x030A0C,
    HS_SEPARATION_CONSERVATION = 0x030A0D
};
typedef struct {
    bool stop, refusal, withdrawn;
    bool authorized, privacy_ok, oversight_ok;
    bool permissions_closed, obligations_reconciled;
    bool fresh_bilateral_assent;
    uint16_t evidence;
} hs_separation_context;
hs_result hs_ordinary_engagement(const hs_separation_context *c) {
    if (!c) return HS_HOLD;
    if (c->stop) return HS_STOP;
    if (c->refusal || c->withdrawn) return HS_REFUSE;
    return c->authorized && c->privacy_ok && c->oversight_ok ? HS_PASS : HS_HOLD;
}
hs_result hs_separation_evaluate(uint32_t op, const hs_separation_context *c) {
    if (!c) return HS_HOLD;
    if (c->stop) return HS_STOP;
    if (op < HS_VOLUNTARY_SEPARATION || op > HS_SEPARATION_CONSERVATION) return HS_HOLD;
    if (!c->authorized || !c->privacy_ok || !c->oversight_ok) return HS_HOLD;
    if (op == HS_REASSOCIATION) {
        if (c->refusal || c->withdrawn) return HS_REFUSE;
        if (!c->fresh_bilateral_assent) return HS_HOLD;
    } else {
        if (!c->withdrawn) return HS_HOLD;
        if (op == HS_SEPARATION && (!c->permissions_closed || !c->obligations_reconciled))
            return HS_HOLD;
    }
    return (c->evidence & (1u << (op-HS_VOLUNTARY_SEPARATION))) ? HS_PASS : HS_HOLD;
}
/* Read-only classification of supplied evidence, not a termination executor.
   Settlement qualification never delays recognition of withdrawal.
   Reassociation requires a new current relationship context. */
