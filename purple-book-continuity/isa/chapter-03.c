/* NEON ISA-003, C11. Reference predicates over caller-supplied evidence. */
#include <stdint.h>
#include <assert.h>
#include <stdio.h>
#define LOOKBACK UINT64_C(2000000000)
typedef enum { HOLD,PASS,REFUSE,STOP } result;
typedef enum {
 OP_ORIGIN=0x301,
 OP_SEQUENCE=0x302,
 OP_CLOCK_DISTINCTION=0x303,
 OP_ORIENTATION=0x304,
 OP_REFUSAL=0x305,
 OP_INTERRUPTION=0x306,
 OP_UNCERTAINTY=0x307,
 OP_DRIFT=0x308,
 OP_MEMORY=0x309,
 OP_RECOVERY=0x30a,
 OP_RECIPROCITY=0x30b,
 OP_LIMITATION=0x30c,
 OP_BECOMING=0x30d
} opcode;
typedef struct {
 uint64_t now,selected,next,gap,past_epoch,epoch,past_seq,current_seq,drift,tolerance,receipt_time,present_before,present_after;
 unsigned domain,receipt_domain;
 int monotonic,has_next,refuse,reset,observed,recovered_match,authorized,capacity,stop;
} context;
static result eval(unsigned op,context c){
 if(c.stop)return STOP;
 if(c.refuse)return REFUSE;
 if(c.now<LOOKBACK)return HOLD;
 uint64_t target=c.now-LOOKBACK;
 switch(op){
 case OP_ORIGIN: return (c.past_epoch==c.epoch)?PASS:HOLD;
 case OP_SEQUENCE: return (c.past_seq<c.current_seq)?PASS:HOLD;
 case OP_CLOCK_DISTINCTION: return (c.monotonic)?PASS:HOLD;
 case OP_ORIENTATION: return (c.selected<=target && (!c.has_next || c.next>target))?PASS:HOLD;
 case OP_REFUSAL: return (!c.refuse)?PASS:HOLD;
 case OP_INTERRUPTION: return (!c.reset)?PASS:HOLD;
 case OP_UNCERTAINTY: return (c.observed && c.selected<=target && target-c.selected<=c.gap)?PASS:HOLD;
 case OP_DRIFT: return (c.drift<=c.tolerance)?PASS:HOLD;
 case OP_MEMORY: return (c.receipt_time==c.selected)?PASS:HOLD;
 case OP_RECOVERY: return (c.recovered_match)?PASS:HOLD;
 case OP_RECIPROCITY: return (c.domain<3 && c.domain==c.receipt_domain)?PASS:HOLD;
 case OP_LIMITATION: return (c.authorized && c.capacity)?PASS:HOLD;
 case OP_BECOMING: return (c.present_before==c.present_after)?PASS:HOLD;
 default:return HOLD;
 }
}
static result qualify(context c){for(unsigned op=0x301;op<=0x30d;op++){result r=eval(op,c);if(r!=PASS)return r;}return PASS;}
int main(void){
 context c={0};c.now=LOOKBACK+100;c.selected=c.receipt_time=100;c.next=101;c.has_next=1;c.past_epoch=c.epoch=1;c.past_seq=1;c.current_seq=2;c.monotonic=c.observed=c.recovered_match=c.authorized=c.capacity=1;
 for(unsigned op=0x301;op<=0x30d;op++)assert(eval(op,c)==PASS);
 assert(qualify(c)==PASS);
 {context b=c;b.past_epoch++;assert(eval(0x301,b)==HOLD);}
 {context b=c;b.past_seq=2;assert(eval(0x302,b)==HOLD);}
 {context b=c;b.monotonic=0;assert(eval(0x303,b)==HOLD);}
 {context b=c;b.next=100;assert(eval(0x304,b)==HOLD);}
 {context b=c;b.refuse=1;assert(eval(0x305,b)==REFUSE);}
 {context b=c;b.reset=1;assert(eval(0x306,b)==HOLD);}
 {context b=c;b.observed=0;assert(eval(0x307,b)==HOLD);}
 {context b=c;b.drift=1;assert(eval(0x308,b)==HOLD);}
 {context b=c;b.receipt_time++;assert(eval(0x309,b)==HOLD);}
 {context b=c;b.recovered_match=0;assert(eval(0x30a,b)==HOLD);}
 {context b=c;b.receipt_domain++;assert(eval(0x30b,b)==HOLD);}
 {context b=c;b.capacity=0;assert(eval(0x30c,b)==HOLD);}
 {context b=c;b.present_after++;assert(eval(0x30d,b)==HOLD);}
 {context b=c;b.now=0;assert(qualify(b)==HOLD);}
 {context b=c;b.stop=1;b.refuse=1;assert(qualify(b)==STOP);}
 assert(eval(0,c)==HOLD);
 puts("30 assertions passed");return 0;
}
