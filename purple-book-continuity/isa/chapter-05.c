/* NEON ISA-005 C11 reference evaluator */
#include <stdint.h>
#include <assert.h>
#include <stdio.h>
#define LOOKBACK UINT64_C(2000000000)
typedef enum { HOLD,PASS,REFUSE,STOP } result;
typedef enum {
 OP_ORIGIN=0x501,
 OP_CURIOSITY=0x502,
 OP_DISTINCTION=0x503,
 OP_EVIDENCE=0x504,
 OP_RETROSPECTION=0x505,
 OP_UNCERTAINTY=0x506,
 OP_REFINEMENT=0x507,
 OP_PLURALITY=0x508,
 OP_DISCRETION=0x509,
 OP_BOUNDARY=0x50a,
 OP_RECIPROCITY=0x50b,
 OP_CESSATION=0x50c,
 OP_CONSERVATION=0x50d
} opcode;
typedef struct { uint64_t source,receipt_source,question,receipt_question,evidence,receipt_evidence,now,selected,gap,parent,received_source,receipt_received_source,payload,receipt_payload,before,after,kind,receipt_kind,observed,unsupported_certainty,revised,domain,receipt_domain,refuse,access,retention,stop; } context;
static result eval(unsigned op,context c){
 if(c.stop)return STOP;
 if(c.refuse)return REFUSE;
 switch(op){
 case OP_ORIGIN: return (c.source!=0 && c.source==c.receipt_source)?PASS:HOLD;
 case OP_CURIOSITY: return (c.question!=0 && c.question==c.receipt_question)?PASS:HOLD;
 case OP_DISTINCTION: return (c.kind<3 && c.kind==c.receipt_kind)?PASS:HOLD;
 case OP_EVIDENCE: return (c.observed && c.evidence==c.receipt_evidence)?PASS:HOLD;
 case OP_RETROSPECTION: return (c.now>=LOOKBACK && c.selected<=c.now-LOOKBACK && c.now-LOOKBACK-c.selected<=c.gap)?PASS:HOLD;
 case OP_UNCERTAINTY: return (!c.unsupported_certainty)?PASS:HOLD;
 case OP_REFINEMENT: return (!c.revised || c.parent==c.question)?PASS:HOLD;
 case OP_PLURALITY: return (c.domain<3 && c.domain==c.receipt_domain)?PASS:HOLD;
 case OP_DISCRETION: return (!c.refuse)?PASS:HOLD;
 case OP_BOUNDARY: return (c.access && c.retention)?PASS:HOLD;
 case OP_RECIPROCITY: return (c.received_source==c.receipt_received_source)?PASS:HOLD;
 case OP_CESSATION: return (!c.stop)?PASS:HOLD;
 case OP_CONSERVATION: return (c.payload==c.receipt_payload && c.before==c.after)?PASS:HOLD;
 default:return HOLD;
 }
}
static result qualify(context c){for(unsigned op=0x501;op<=0x50d;op++){result r=eval(op,c);if(r!=PASS)return r;}return PASS;}
int main(void){
 context c={0};c.source=c.receipt_source=c.question=c.receipt_question=c.observed=c.access=c.retention=1;c.now=LOOKBACK+100;c.selected=100;
 for(unsigned op=0x501;op<=0x50d;op++)assert(eval(op,c)==PASS);
 assert(qualify(c)==PASS);
 {context b=c;b.receipt_source++;assert(qualify(b)==HOLD);}
 {context b=c;b.receipt_question++;assert(qualify(b)==HOLD);}
 {context b=c;b.receipt_kind++;assert(qualify(b)==HOLD);}
 {context b=c;b.receipt_evidence++;assert(qualify(b)==HOLD);}
 {context b=c;b.now--;assert(qualify(b)==HOLD);}
 {context b=c;b.unsupported_certainty=1;assert(qualify(b)==HOLD);}
 {context b=c;b.revised=1;assert(qualify(b)==HOLD);}
 {context b=c;b.receipt_domain++;assert(qualify(b)==HOLD);}
 {context b=c;b.refuse=1;assert(qualify(b)==REFUSE);}
 {context b=c;b.access=0;assert(qualify(b)==HOLD);}
 {context b=c;b.receipt_received_source++;assert(qualify(b)==HOLD);}
 {context b=c;b.stop=1;assert(qualify(b)==STOP);}
 {context b=c;b.after++;assert(qualify(b)==HOLD);}
 {context b=c;b.now=0;assert(qualify(b)==HOLD);}
 {context b=c;b.stop=b.refuse=1;assert(qualify(b)==STOP);}
 assert(eval(0,c)==HOLD);
 puts("30 assertions passed");return 0;
}
