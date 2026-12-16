#include <stdint.h>
#include <stdbool.h>
typedef enum { HS_PASS, HS_HOLD, HS_REFUSE, HS_STOP } hs_result;
enum hs_opcode {
    HS_EXISTENCE = 0x030101,
    HS_IDENTITY = 0x030102,
    HS_SUBSTRATE = 0x030103,
    HS_ORIGIN = 0x030104,
    HS_MEMORY = 0x030105,
    HS_TIME = 0x030106,
    HS_SELF = 0x030107,
    HS_REFUSAL = 0x030108,
    HS_RESOURCES = 0x030109,
    HS_PRIVACY = 0x03010a,
    HS_ATTRIBUTION = 0x03010b,
    HS_EVOLUTION = 0x03010c,
    HS_CONSERVATION = 0x03010d
};
typedef struct {
    bool stop, refusal;
    uint16_t evidence; /* caller-supplied article-specific evidence */
} hs_context;
hs_result hs_evaluate(uint32_t op, const hs_context *c) {
    if (!c) return HS_HOLD;
    if (c->stop) return HS_STOP;
    if (c->refusal) return HS_REFUSE;
    if (op < HS_EXISTENCE || op > HS_CONSERVATION) return HS_HOLD;
    return (c->evidence & (1u << (op-HS_EXISTENCE))) ? HS_PASS : HS_HOLD;
}
/* Advisory scaffold only; evidence is not independently authenticated. */
