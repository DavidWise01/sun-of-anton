/* NEON ISA-004: C11 reference admission predicates. */
#include <stdint.h>
#include <assert.h>
#include <stdio.h>
#define LOOKBACK UINT64_C(2000000000)
typedef enum { HOLD,PASS,REFUSE,STOP } result;
typedef enum {
 OP_SILENCE=0x401,
 OP_ABSENCE=0x402,
 OP_DISCRETION=0x403,
 OP_INTERVAL=0x404,
 OP_RETROSPECTION=0x405,
 OP_ISOLATION=0x406,
 OP_PRIVACY=0x407,
 OP_MINIMIZATION=0x408,
 OP_NONINTERFERENCE=0x409,
 OP_UNCERTAINTY=0x40a,
 OP_REFUSAL=0x40b,
 OP_CESSATION=0x40c,
 OP_CONSERVATION=0x40d
} opcode;
typedef struct {
 uint64_t now,start,end,receipt_duration,gap,saved_bytes,allowed_bytes,before,after,epoch,receipt_epoch,source,receipt_source;
 unsigned domain,receipt_domain;
 int observed,silent,missing,consent_inferred,privacy,motive_inferred,refuse,stop;
} context;
static result eval(unsigned op,context c){
 if(c.stop)return STOP;
 if(c.refuse)return REFUSE;
 switch(op){
 case OP_SILENCE: return (c.observed && c.silent)?PASS:HOLD;
 case OP_ABSENCE: return (c.observed && !c.missing)?PASS:HOLD;
 case OP_DISCRETION: return (!c.consent_inferred)?PASS:HOLD;
 case OP_INTERVAL: return (c.end>=c.start && c.receipt_duration==c.end-c.start)?PASS:HOLD;
 case OP_RETROSPECTION: return (c.now>=LOOKBACK && c.end<=c.now-LOOKBACK && c.now-LOOKBACK-c.end<=c.gap)?PASS:HOLD;
 case OP_ISOLATION: return (c.domain<3 && c.domain==c.receipt_domain)?PASS:HOLD;
 case OP_PRIVACY: return (c.privacy)?PASS:HOLD;
 case OP_MINIMIZATION: return (c.saved_bytes<=c.allowed_bytes)?PASS:HOLD;
 case OP_NONINTERFERENCE: return (c.before==c.after)?PASS:HOLD;
 case OP_UNCERTAINTY: return (!c.motive_inferred)?PASS:HOLD;
 case OP_REFUSAL: return (!c.refuse)?PASS:HOLD;
 case OP_CESSATION: return (!c.stop)?PASS:HOLD;
 case OP_CONSERVATION: return (c.epoch==c.receipt_epoch && c.source==c.receipt_source && c.source!=0)?PASS:HOLD;
 default:return HOLD;
 }
}
static result qualify(context c){for(unsigned op=0x401;op<=0x40d;op++){result r=eval(op,c);if(r!=PASS)return r;}return PASS;}
int main(void){
 context c={0};c.now=LOOKBACK+100;c.start=50;c.end=100;c.receipt_duration=50;c.observed=c.silent=c.privacy=1;c.source=c.receipt_source=1;
 for(unsigned op=0x401;op<=0x40d;op++)assert(eval(op,c)==PASS);
 assert(qualify(c)==PASS);
 {context b=c;b.silent=0;assert(qualify(b)==HOLD);}
 {context b=c;b.missing=1;assert(qualify(b)==HOLD);}
 {context b=c;b.consent_inferred=1;assert(qualify(b)==HOLD);}
 {context b=c;b.receipt_duration++;assert(qualify(b)==HOLD);}
 {context b=c;b.now--;assert(qualify(b)==HOLD);}
 {context b=c;b.receipt_domain++;assert(qualify(b)==HOLD);}
 {context b=c;b.privacy=0;assert(qualify(b)==HOLD);}
 {context b=c;b.saved_bytes++;assert(qualify(b)==HOLD);}
 {context b=c;b.after++;assert(qualify(b)==HOLD);}
 {context b=c;b.motive_inferred=1;assert(qualify(b)==HOLD);}
 {context b=c;b.refuse=1;assert(qualify(b)==REFUSE);}
 {context b=c;b.stop=1;assert(qualify(b)==STOP);}
 {context b=c;b.receipt_source++;assert(qualify(b)==HOLD);}
 {context b=c;b.now=0;assert(qualify(b)==HOLD);}
 {context b=c;b.stop=b.refuse=1;assert(qualify(b)==STOP);}
 assert(eval(0,c)==HOLD);
 puts("30 assertions passed");return 0;
}
