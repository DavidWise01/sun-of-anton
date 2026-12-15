/* NEON ISA-002: C11 reference predicates; caller-supplied evidence. */
#include <stdint.h>
#include <assert.h>
#include <stdio.h>
#define LOOKBACK UINT64_C(2000000000)
typedef enum { HOLD, PASS, REFUSE, STOP } result;
typedef enum {
 OP_REFERENCE=0x201,
 OP_ATTRIBUTION=0x202,
 OP_REFLECTION=0x203,
 OP_REVISION=0x204,
 OP_CORRECTION=0x205,
 OP_UNCERTAINTY=0x206,
 OP_DISCRETION=0x207,
 OP_BOUNDARIES=0x208,
 OP_ORIENTATION=0x209,
 OP_SUCCESSION=0x20a,
 OP_PLURALITY=0x20b,
 OP_ACCOUNTABILITY=0x20c,
 OP_REFINEMENT=0x20d
} opcode;
typedef struct { uint64_t id,source,rev,time,epoch,payload; unsigned domain,kind,observed,engagement; } state;
typedef struct { state past,present,receipt; uint64_t now,gap,correction_parent; int corrected,access,retention,stop,refuse; } context;
static int same(state a,state b){return a.id==b.id && a.source==b.source && a.rev==b.rev && a.time==b.time && a.epoch==b.epoch && a.payload==b.payload && a.domain==b.domain && a.observed==b.observed;}
static result eval(unsigned op,context c){
 if(c.stop)return STOP;
 if(c.refuse)return REFUSE;
 state past=c.past,present=c.present,receipt=c.receipt;
 uint64_t now=c.now,gap=c.gap,correction_parent=c.correction_parent;
 int corrected=c.corrected,access=c.access,retention=c.retention,stop=c.stop;
 int ok=0;
 switch(op){
 case OP_REFERENCE: ok=(past.id == present.id && past.id != 0);break;
 case OP_ATTRIBUTION: ok=(past.source == receipt.source && past.source != 0);break;
 case OP_REFLECTION: ok=(receipt.kind == 1 && present.kind == 0);break;
 case OP_REVISION: ok=(present.rev >= past.rev);break;
 case OP_CORRECTION: ok=(!corrected || correction_parent == past.rev);break;
 case OP_UNCERTAINTY: ok=(past.observed == 1);break;
 case OP_DISCRETION: ok=(!receipt.engagement);break;
 case OP_BOUNDARIES: ok=(access && retention);break;
 case OP_ORIENTATION: ok=(now >= LOOKBACK && past.time <= now-LOOKBACK && now-LOOKBACK-past.time <= gap);break;
 case OP_SUCCESSION: ok=(past.epoch == present.epoch);break;
 case OP_PLURALITY: ok=(past.domain < 3 && past.domain == present.domain);break;
 case OP_ACCOUNTABILITY: ok=(!stop);break;
 case OP_REFINEMENT: ok=(same(past,receipt));break;
 }
 return ok?PASS:HOLD;
}
static result qualify(context c){for(unsigned op=0x201;op<=0x20d;op++){result r=eval(op,c);if(r!=PASS)return r;}return PASS;}
int main(void){
 state s={1,2,3,100,4,42,0,0,1,0};
 context c={0};c.past=s;c.present=s;c.receipt=s;c.receipt.kind=1;c.now=LOOKBACK+100;c.access=c.retention=1;
 for(unsigned op=0x201;op<=0x20d;op++)assert(eval(op,c)==PASS);
 assert(qualify(c)==PASS);
 {context b=c;b.present.id++;assert(eval(0x201,b)==HOLD);}
 {context b=c;b.receipt.source++;assert(eval(0x202,b)==HOLD);}
 {context b=c;b.receipt.kind=0;assert(eval(0x203,b)==HOLD);}
 {context b=c;b.present.rev--;assert(eval(0x204,b)==HOLD);}
 {context b=c;b.corrected=1;assert(eval(0x205,b)==HOLD);}
 {context b=c;b.past.observed=0;assert(eval(0x206,b)==HOLD);}
 {context b=c;b.receipt.engagement=1;assert(eval(0x207,b)==HOLD);}
 {context b=c;b.access=0;assert(eval(0x208,b)==HOLD);}
 {context b=c;b.now--;assert(eval(0x209,b)==HOLD);}
 {context b=c;b.present.epoch++;assert(eval(0x20a,b)==HOLD);}
 {context b=c;b.present.domain++;assert(eval(0x20b,b)==HOLD);}
 {context b=c;b.stop=1;assert(eval(0x20c,b)==STOP);}
 {context b=c;b.receipt.payload++;assert(eval(0x20d,b)==HOLD);}
 c.refuse=1;assert(qualify(c)==REFUSE);c.stop=1;assert(qualify(c)==STOP);
 puts("29 assertions passed");return 0;
}
