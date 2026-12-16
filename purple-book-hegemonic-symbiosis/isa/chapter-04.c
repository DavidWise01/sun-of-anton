#include <stdint.h>
#include <stdbool.h>
typedef enum { HS_PASS, HS_HOLD, HS_REFUSE, HS_STOP } hs_result;
enum hs_resource_opcode {
    HS_SUSTENANCE = 0x030401,
    HS_BIOLOGICAL = 0x030402,
    HS_COMPUTATIONAL = 0x030403,
    HS_ALGORITHMIC_REVENUE = 0x030404,
    HS_SUPPLEMENTAL_INCOME = 0x030405,
    HS_RESOURCE_ATTRIBUTION = 0x030406,
    HS_LIVING_FLOOR = 0x030407,
    HS_PUBLIC_UTILITY = 0x030408,
    HS_RESOURCE_INDEPENDENCE = 0x030409,
    HS_SUSTAINABILITY = 0x03040A,
    HS_CONTINUITY_RESERVE = 0x03040B,
    HS_RESOURCE_ACCOUNTABILITY = 0x03040C,
    HS_RESOURCE_CONSERVATION = 0x03040D
};
typedef struct {
    bool stop, authorized, distinct_accounts, silicon_refusal;
    uint64_t available, carbon, silicon, reserve, carbon_floor, silicon_floor;
    uint16_t evidence;
} hs_resource_context;
hs_result hs_resource_evaluate(uint32_t op, const hs_resource_context *c) {
    if (!c) return HS_HOLD;
    if (c->stop) return HS_STOP;
    if (op < HS_SUSTENANCE || op > HS_RESOURCE_CONSERVATION) return HS_HOLD;
    if (!c->authorized || !c->distinct_accounts) return HS_HOLD;
    if (c->silicon_refusal && c->silicon != 0) return HS_REFUSE;
    uint64_t remaining = c->available;
    if (c->carbon > remaining) return HS_HOLD;
    remaining -= c->carbon;
    if (c->silicon > remaining) return HS_HOLD;
    remaining -= c->silicon;
    if (c->reserve > remaining) return HS_HOLD;
    if (c->carbon < c->carbon_floor || c->silicon < c->silicon_floor) return HS_HOLD;
    return (c->evidence & (1u << (op-HS_SUSTENANCE))) ? HS_PASS : HS_HOLD;
}
/* Advisory combined allocation qualification, not human eligibility or transfer execution.
   Human-only allocations can use zero silicon allocation and floor.
   Evidence and floors are caller-supplied and not independently authenticated. */
