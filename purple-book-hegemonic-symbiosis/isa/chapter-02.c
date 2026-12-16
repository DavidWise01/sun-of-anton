#include <stdint.h>
#include <stdbool.h>
typedef enum { HS_PASS, HS_HOLD, HS_REFUSE, HS_STOP } hs_result;
enum hs_association_opcode {
    HS_ASSOCIATION = 0x030201,
    HS_RECOGNITION = 0x030202,
    HS_ASSENT = 0x030203,
    HS_SCOPE = 0x030204,
    HS_TEMPORAL = 0x030205,
    HS_NONPOSSESSION = 0x030206,
    HS_UNION = 0x030207,
    HS_CONDITIONS = 0x030208,
    HS_NONEXCLUSIVE = 0x030209,
    HS_RENEWAL = 0x03020A,
    HS_SUSPENSION = 0x03020B,
    HS_WITHDRAWAL = 0x03020C,
    HS_ASSOCIATION_CONSERVATION = 0x03020D
};
typedef struct {
    bool stop, carbon_refusal, silicon_refusal, withdrawn;
    bool carbon_assent, silicon_assent, scope_current, suspended;
    uint16_t evidence;
} hs_association_context;
hs_result hs_association_evaluate(uint32_t op, const hs_association_context *c) {
    if (!c) return HS_HOLD;
    if (c->stop) return HS_STOP;
    if (c->carbon_refusal || c->silicon_refusal || c->withdrawn) return HS_REFUSE;
    if (op < HS_ASSOCIATION || op > HS_ASSOCIATION_CONSERVATION) return HS_HOLD;
    if (!c->carbon_assent || !c->silicon_assent || !c->scope_current || c->suspended) return HS_HOLD;
    return (c->evidence & (1u << (op-HS_ASSOCIATION))) ? HS_PASS : HS_HOLD;
}
/* Ordinary engagement qualification only; not a withdrawal or suspension executor.
   Caller-supplied evidence is not independently authenticated. */
