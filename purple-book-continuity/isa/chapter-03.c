/* Purple Book II, chapter 3. Reference opcode admission model.
 * Evidence is supplied by a trusted caller; this does not verify evidence itself.
 * No external actions or authorization are granted. */
#include <stdint.h>
#include <stdio.h>
#include <assert.h>
typedef enum {
    OP_ORIGIN = 0x301,
    OP_SEQUENCE = 0x302,
    OP_CLOCK_DISTINCTION = 0x303,
    OP_ORIENTATION = 0x304,
    OP_REFUSAL = 0x305,
    OP_INTERRUPTION = 0x306,
    OP_UNCERTAINTY = 0x307,
    OP_DRIFT = 0x308,
    OP_MEMORY = 0x309,
    OP_RECOVERY = 0x30a,
    OP_RECIPROCITY = 0x30b,
    OP_LIMITATION = 0x30c,
    OP_BECOMING = 0x30d
} opcode;
typedef enum { HOLD, PASS, REFUSE, STOP } result;
typedef struct { uint8_t evidence, authority, refusal, stop; } context;
static result evaluate(unsigned op, context c) {
    if (c.stop) return STOP;
    if (c.refusal) return REFUSE;
    if (op < 0x301 || op > 0x30d) return HOLD;
    if (!c.evidence || !c.authority) return HOLD;
    return PASS; /* advisory admission only */
}
int main(void) {
    for (unsigned op=0x301; op<=0x30d; ++op) {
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
