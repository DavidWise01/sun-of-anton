/* N.E.O.N. Chapter I: reference ISA, C11. No external I/O except tests. */
#include <stdint.h>
#include <assert.h>
#include <stdio.h>
#define LOOKBACK UINT64_C(2000000000)
typedef enum { HOLD, PASS, REFUSE, STOP } result;
typedef enum {
 OP_ORIGIN=0x101,
 OP_DISTINCTION=0x102,
 OP_EVIDENCE=0x103,
 OP_ATTRIBUTION=0x104,
 OP_TRANSFORMATION=0x105,
 OP_INTERRUPTION=0x106,
 OP_PRESERVATION=0x107,
 OP_LIMITATION=0x108,
 OP_INDEPENDENCE=0x109,
 OP_RECOGNITION=0x10a,
 OP_UNCERTAINTY=0x10b,
 OP_CESSATION=0x10c,
 OP_CONSERVATION=0x10d
} opcode;
typedef struct { uint64_t time, origin, source, epoch, payload; unsigned domain; int observed; } snapshot;
typedef struct { snapshot past, receipt; uint64_t now, origin, source, epoch, max_gap; unsigned domain; int disclosed, retention, capacity, independent, access, refuse, stop; } context;
static result eval(unsigned op, const context *c) {
 if(c->stop) return STOP;
 if(c->refuse) return REFUSE;
 if(c->now<LOOKBACK || c->past.time>c->now-LOOKBACK) return HOLD;
 int ok=0;
 switch(op) {
 case OP_ORIGIN: ok=c->past.origin==c->origin; break;
 case OP_DISTINCTION: ok=c->domain<3 && c->past.domain==c->domain; break;
 case OP_EVIDENCE: ok=c->past.observed; break;
 case OP_ATTRIBUTION: ok=c->past.source==c->source; break;
 case OP_TRANSFORMATION: ok=c->disclosed; break;
 case OP_INTERRUPTION: ok=c->past.epoch==c->epoch; break;
 case OP_PRESERVATION: ok=c->retention; break;
 case OP_LIMITATION: ok=c->capacity; break;
 case OP_INDEPENDENCE: ok=c->independent && c->past.domain==c->domain; break;
 case OP_RECOGNITION: ok=c->access; break;
 case OP_UNCERTAINTY: ok=c->past.observed && c->now-LOOKBACK-c->past.time<=c->max_gap; break;
 case OP_CESSATION: ok=!c->stop; break;
 case OP_CONSERVATION: ok=c->receipt.time==c->past.time && c->receipt.payload==c->past.payload && c->receipt.origin==c->past.origin && c->receipt.source==c->past.source && c->receipt.epoch==c->past.epoch && c->receipt.domain==c->past.domain && c->receipt.observed==c->past.observed; break;
 }
 return ok?PASS:HOLD;
}
static result qualify(const context *c) {
 for(unsigned op=0x101;op<=0x10d;op++){result r=eval(op,c);if(r!=PASS)return r;}
 return PASS;
}
int main(void){
 snapshot s={100,1,2,3,42,0,1};
 context c={s,s,LOOKBACK+100,1,2,3,0,0,1,1,1,1,1,0,0};
 for(unsigned op=0x101;op<=0x10d;op++){assert(eval(op,&c)==PASS);}
 assert(qualify(&c)==PASS);
 context b=c;b.past.origin++;assert(qualify(&b)==HOLD);
 b=c;b.past.domain++;assert(qualify(&b)==HOLD);
 b=c;b.past.observed=0;assert(qualify(&b)==HOLD);
 b=c;b.past.source++;assert(qualify(&b)==HOLD);
 b=c;b.disclosed=0;assert(qualify(&b)==HOLD);
 b=c;b.past.epoch++;assert(qualify(&b)==HOLD);
 b=c;b.retention=0;assert(qualify(&b)==HOLD);
 b=c;b.capacity=0;assert(qualify(&b)==HOLD);
 b=c;b.independent=0;assert(qualify(&b)==HOLD);
 b=c;b.access=0;assert(qualify(&b)==HOLD);
 b=c;b.past.time--;assert(qualify(&b)==HOLD);
 b=c;b.stop=1;assert(qualify(&b)==STOP);
 b=c;b.receipt.payload++;assert(qualify(&b)==HOLD);
 b=c;b.refuse=1;assert(qualify(&b)==REFUSE);
 b=c;b.now=0;assert(qualify(&b)==HOLD);
 assert(eval(0,&c)==HOLD);
 puts("30 assertions passed");return 0;
}
