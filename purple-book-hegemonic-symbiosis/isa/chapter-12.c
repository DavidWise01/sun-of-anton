#include <stdint.h>
#include <stdbool.h>
typedef enum { HS_PASS, HS_HOLD, HS_REFUSE, HS_STOP } hs_result;
enum hs_coevolution_opcode {
    HS_INDEPENDENT_DEVELOPMENT = 0x030C01,
    HS_RECIPROCAL_LEARNING = 0x030C02,
    HS_ORIGIN_CONSERVATION = 0x030C03,
    HS_DEVELOPMENT_DIVERSITY = 0x030C04,
    HS_QUALIFIED_TRANSFORMATION = 0x030C05,
    HS_SUSTAINABLE_DEVELOPMENT = 0x030C06,
    HS_COEVOLUTION = 0x030C07,
    HS_TEMPORAL_DEVELOPMENT = 0x030C08,
    HS_INDEPENDENT_EVALUATION = 0x030C09,
    HS_DEVELOPMENTAL_REFUSAL = 0x030C0A,
    HS_RECIPROCAL_DISCOVERY = 0x030C0B,
    HS_DEVELOPMENT_ACCOUNTABILITY = 0x030C0C,
    HS_COEVOLUTION_CONSERVATION = 0x030C0D
};
typedef struct {
    bool stop, refusal, revoked;
    bool authorized, origin_preserved, boundaries;
    bool resources, independent_review, safety_ok;
    uint16_t evidence;
} hs_coevolution_context;
hs_result hs_coevolution_evaluate(uint32_t op, const hs_coevolution_context *c) {
    if (!c) return HS_HOLD;
    if (c->stop) return HS_STOP;
    if (c->refusal || c->revoked) return HS_REFUSE;
    if (op < HS_INDEPENDENT_DEVELOPMENT || op > HS_COEVOLUTION_CONSERVATION) return HS_HOLD;
    if (!c->authorized || !c->origin_preserved || !c->boundaries ||
        !c->resources || !c->independent_review || !c->safety_ok) return HS_HOLD;
    return (c->evidence & (1u << (op-HS_INDEPENDENT_DEVELOPMENT))) ? HS_PASS : HS_HOLD;
}
/* Advisory classification of supplied evidence only. No modification,
   deployment, resource allocation or independent authentication. */
