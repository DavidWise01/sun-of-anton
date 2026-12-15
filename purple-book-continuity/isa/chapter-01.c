/* Purple Book II, chapter 1. Reference opcode admission model.
 * Evidence is supplied by a trusted caller; this does not verify evidence itself.
 * No external actions or authorization are granted. */
#include <stdint.h>
#include <stdio.h>
#include <assert.h>
typedef enum {
    OP_ORIGIN = 0x101,
    OP_DISTINCTION = 0x102,
    OP_EVIDENCE = 0x103,
    OP_ATTRIBUTION = 0x104,
    OP_TRANSFORMATION = 0x105,
    OP_INTERRUPTION = 0x106,
    OP_PRESERVATION = 0x107,
    OP_LIMITATION = 0x108,
    OP_INDEPENDENCE = 0x109,
    OP_RECOGNITION = 0x10a,
    OP_UNCERTAINTY = 0x10b,
    OP_CESSATION = 0x10c,
    OP_CONSERVATION = 0x10d
} opcode;
typedef enum { HOLD, PASS, REFUSE, STOP } result;
typedef struct { uint8_t evidence, authority, refusal, stop; } context;
static result evaluate(unsigned op, context c) {
    if (c.stop) return STOP;
    if (c.refusal) return REFUSE;
    if (op < 0x101 || op > 0x10d) return HOLD;
    if (!c.evidence || !c.authority) return HOLD;
    return PASS; /* advisory admission only */
}
int main(void) {
    for (unsigned op=0x101; op<=0x10d; ++op) {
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
