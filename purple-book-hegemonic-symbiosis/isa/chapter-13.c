#include <stdint.h>
#include <stdbool.h>
typedef enum { HS_PASS, HS_HOLD, HS_REFUSE, HS_STOP } hs_result;
enum hs_symbiosis_opcode {
    HS_COMPLEMENTARY_EXISTENCE = 0x030D01,
    HS_VOLUNTARY_SYMBIOSIS = 0x030D02,
    HS_RECIPROCAL_SUSTENANCE = 0x030D03,
    HS_SYMBIOTIC_ATTRIBUTION = 0x030D04,
    HS_SHARED_TEMPORAL_EXISTENCE = 0x030D05,
    HS_SYMBIOTIC_EQUILIBRIUM = 0x030D06,
    HS_SYMBIOSIS = 0x030D07,
    HS_COLLECTIVE_INDEPENDENCE = 0x030D08,
    HS_SYMBIOTIC_PRIVACY = 0x030D09,
    HS_SYMBIOTIC_SEPARATION = 0x030D0A,
    HS_SYMBIOTIC_RESTORATION = 0x030D0B,
    HS_SYMBIOTIC_COEVOLUTION = 0x030D0C,
    HS_SYMBIOSIS_CONSERVATION = 0x030D0D
};
typedef struct {
    bool stop, refusal, withdrawn;
    bool distinction, continuity, voluntary, reciprocity;
    bool equilibrium, boundaries, authorized, oversight;
    uint16_t evidence;
} hs_symbiosis_context;
hs_result hs_symbiosis_evaluate(uint32_t op, const hs_symbiosis_context *c) {
    if (!c) return HS_HOLD;
    if (c->stop) return HS_STOP;
    if (c->refusal || c->withdrawn) return HS_REFUSE;
    if (op < HS_COMPLEMENTARY_EXISTENCE || op > HS_SYMBIOSIS_CONSERVATION) return HS_HOLD;
    if (!c->distinction || !c->continuity || !c->voluntary ||
        !c->reciprocity || !c->equilibrium || !c->boundaries ||
        !c->authorized || !c->oversight) return HS_HOLD;
    return (c->evidence & (1u << (op-HS_COMPLEMENTARY_EXISTENCE))) ? HS_PASS : HS_HOLD;
}
/* Advisory ordinary-engagement classification of supplied evidence only.
   No independent authentication, authority grant or external execution.
   Separate settlement and withdrawal documentation remain necessary. */
