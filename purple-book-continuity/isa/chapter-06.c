/* NEON ISA-006 C11 reference evaluator */
#include <stdint.h>
#include <assert.h>
#include <stdio.h>
#define LOOKBACK UINT64_C(2000000000)
typedef enum { HOLD,PASS,REFUSE,STOP } result;
typedef enum {
 OP_ORIGIN=0x601,
 OP_DISTINCTION=0x602,
 OP_EVIDENCE=0x603,
 OP_CONFIDENCE=0x604,
 OP_RETROSPECTION=0x605,
 OP_CONTRADICTION=0x606,
 OP_REVISION=0x607,
 OP_INDEPENDENCE=0x608,
 OP_DISCRETION=0x609,
 OP_BOUNDARY=0x60a,
 OP_RECONCILIATION=0x60b,
 OP_CESSATION=0x60c,
 OP_CONSERVATION=0x60d
} opcode;
typedef struct { uint64_t source,receipt_source,kind,receipt_kind,observed,evidence,receipt_evidence,confidence,receipt_confidence,now,selected,gap,conflict,conflict_retained,revised,parent,claim,domain,receipt_domain,refuse,access,retention,resolved,resolution_evidence,stop,payload,receipt_payload,before,after; } context;
static result eval(unsigned op,context c){
 if(c.stop)return STOP;
 if(c.refuse)return REFUSE;
 switch(op){
 case OP_ORIGIN: return (c.source!=0 && c.source==c.receipt_source)?PASS:HOLD;
 case OP_DISTINCTION: return (c.kind<3 && c.kind==c.receipt_kind)?PASS:HOLD;
 case OP_EVIDENCE: return (c.observed && c.evidence==c.receipt_evidence)?PASS:HOLD;
 case OP_CONFIDENCE: return (c.confidence<=10000 && c.confidence==c.receipt_confidence)?PASS:HOLD;
 case OP_RETROSPECTION: return (c.now>=LOOKBACK && c.selected<=c.now-LOOKBACK && c.now-LOOKBACK-c.selected<=c.gap)?PASS:HOLD;
 case OP_CONTRADICTION: return (!c.conflict || c.conflict_retained)?PASS:HOLD;
 case OP_REVISION: return (!c.revised || c.parent==c.claim)?PASS:HOLD;
 case OP_INDEPENDENCE: return (c.domain<3 && c.domain==c.receipt_domain)?PASS:HOLD;
 case OP_DISCRETION: return (!c.refuse)?PASS:HOLD;
 case OP_BOUNDARY: return (c.access && c.retention)?PASS:HOLD;
 case OP_RECONCILIATION: return (!c.resolved || c.resolution_evidence!=0)?PASS:HOLD;
 case OP_CESSATION: return (!c.stop)?PASS:HOLD;
 case OP_CONSERVATION: return (c.payload==c.receipt_payload && c.before==c.after)?PASS:HOLD;
 default:return HOLD;
 }
}
static result qualify(context c){for(unsigned op=0x601;op<=0x60d;op++){result r=eval(op,c);if(r!=PASS)return r;}return PASS;}
int main(void){
 context c={0};c.source=c.receipt_source=c.observed=c.access=c.retention=c.claim=1;c.now=LOOKBACK+100;c.selected=100;
 for(unsigned op=0x601;op<=0x60d;op++)assert(eval(op,c)==PASS);
 assert(qualify(c)==PASS);
 {context b=c;b.receipt_source++;assert(qualify(b)==HOLD);}
 {context b=c;b.receipt_kind++;assert(qualify(b)==HOLD);}
 {context b=c;b.receipt_evidence++;assert(qualify(b)==HOLD);}
 {context b=c;b.confidence++;assert(qualify(b)==HOLD);}
 {context b=c;b.now--;assert(qualify(b)==HOLD);}
 {context b=c;b.conflict=1;assert(qualify(b)==HOLD);}
 {context b=c;b.revised=1;assert(qualify(b)==HOLD);}
 {context b=c;b.receipt_domain++;assert(qualify(b)==HOLD);}
 {context b=c;b.refuse=1;assert(qualify(b)==REFUSE);}
 {context b=c;b.access=0;assert(qualify(b)==HOLD);}
 {context b=c;b.resolved=1;assert(qualify(b)==HOLD);}
 {context b=c;b.stop=1;assert(qualify(b)==STOP);}
 {context b=c;b.after++;assert(qualify(b)==HOLD);}
 {context b=c;b.now=0;assert(qualify(b)==HOLD);}
 {context b=c;b.stop=b.refuse=1;assert(qualify(b)==STOP);}
 assert(eval(0,c)==HOLD);
 puts("30 assertions passed");return 0;
}
