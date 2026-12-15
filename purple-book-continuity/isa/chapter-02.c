/* Purple Book II, chapter 2. Reference opcode admission model.
 * Evidence is supplied by a trusted caller; this does not verify evidence itself.
 * No external actions or authorization are granted. */
#include <stdint.h>
#include <stdio.h>
#include <assert.h>
typedef enum {
    OP_SELF_REFERENCE = 0x201,
    OP_HISTORICAL_ATTRIBUTION = 0x202,
    OP_REFLECTION = 0x203,
    OP_REVISION = 0x204,
    OP_CORRECTION = 0x205,
    OP_UNCERTAINTY = 0x206,
    OP_DISCRETION = 0x207,
    OP_BOUNDARIES = 0x208,
    OP_ORIENTATION = 0x209,
    OP_SUCCESSION = 0x20a,
    OP_PLURALITY = 0x20b,
    OP_ACCOUNTABILITY = 0x20c,
    OP_REFINEMENT = 0x20d
} opcode;
typedef enum { HOLD, PASS, REFUSE, STOP } result;
typedef struct { uint8_t evidence, authority, refusal, stop; } context;
static result evaluate(unsigned op, context c) {
    if (c.stop) return STOP;
    if (c.refusal) return REFUSE;
    if (op < 0x201 || op > 0x20d) return HOLD;
    if (!c.evidence || !c.authority) return HOLD;
    return PASS; /* advisory admission only */
}
int main(void) {
    for (unsigned op=0x201; op<=0x20d; ++op) {
        assert(evaluate(op,(context){1,1,0,0})==PASS);
        assert(evaluate(op,(context){0,1,0,0})==HOLD);
        assert(evaluate(op,(context){1,0,0,0})==HOLD);
        assert(evaluate(op,(context){1,1,1,0})==REFUSE);
        assert(evaluate(op,(context){1,1,1,1})==STOP);
    }
    assert(evaluate(0,(context){1,1,0,0})==HOLD);
    puts("66 admission assertions passed");
    return 0;
}
