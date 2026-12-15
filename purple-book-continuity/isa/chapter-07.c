/* NEON ISA-007 C11 reference evaluator */
#include <stdint.h>
#include <assert.h>
#include <stdio.h>
#define LOOKBACK UINT64_C(2000000000)
typedef enum { HOLD,PASS,REFUSE,STOP } result;
typedef enum {
 OP_ORIGIN=0x701,
 OP_DISTINCTION=0x702,
 OP_SCOPE=0x703,
 OP_TEMPORALITY=0x704,
 OP_NONCOERCION=0x705,
 OP_DISCRETION=0x706,
 OP_REFUSAL=0x707,
 OP_REVOCATION=0x708,
 OP_INDEPENDENCE=0x709,
 OP_BOUNDARY=0x70a,
 OP_RECIPROCITY=0x70b,
 OP_CESSATION=0x70c,
 OP_CONSERVATION=0x70d
} opcode;
typedef struct { uint64_t source,receipt_source,observed,kind,receipt_kind,scope,receipt_scope,now,selected,gap,consent_from_repetition,compelled_reason,refuse,revoked,revocation_authorized,parent,decision,domain,receipt_domain,access,retention,counterpart_refuse,stop,payload,receipt_payload,before,after; } context;
static result eval(unsigned op,context c){
 if(c.stop)return STOP;
 if(c.refuse || c.counterpart_refuse)return REFUSE;
 switch(op){
 case OP_ORIGIN: return (c.source!=0 && c.source==c.receipt_source)?PASS:HOLD;
 case OP_DISTINCTION: return (c.observed && c.kind<3 && c.kind==c.receipt_kind)?PASS:HOLD;
 case OP_SCOPE: return (c.scope!=0 && c.scope==c.receipt_scope)?PASS:HOLD;
 case OP_TEMPORALITY: return (c.now>=LOOKBACK && c.selected<=c.now-LOOKBACK && c.now-LOOKBACK-c.selected<=c.gap)?PASS:HOLD;
 case OP_NONCOERCION: return (!c.consent_from_repetition)?PASS:HOLD;
 case OP_DISCRETION: return (!c.compelled_reason)?PASS:HOLD;
 case OP_REFUSAL: return (!c.refuse)?PASS:HOLD;
 case OP_REVOCATION: return (!c.revoked || (c.revocation_authorized && c.parent==c.decision && c.decision!=0))?PASS:HOLD;
 case OP_INDEPENDENCE: return (c.domain<3 && c.domain==c.receipt_domain)?PASS:HOLD;
 case OP_BOUNDARY: return (c.access && c.retention)?PASS:HOLD;
 case OP_RECIPROCITY: return (!c.counterpart_refuse)?PASS:HOLD;
 case OP_CESSATION: return (!c.stop)?PASS:HOLD;
 case OP_CONSERVATION: return (c.payload==c.receipt_payload && c.before==c.after)?PASS:HOLD;
 default:return HOLD;
 }
}
static result qualify(context c){for(unsigned op=0x701;op<=0x70d;op++){result r=eval(op,c);if(r!=PASS)return r;}return PASS;}
int main(void){
 context c={0};c.source=c.receipt_source=c.observed=c.scope=c.receipt_scope=c.access=c.retention=c.decision=1;c.now=LOOKBACK+100;c.selected=100;
 for(unsigned op=0x701;op<=0x70d;op++)assert(eval(op,c)==PASS);
 assert(qualify(c)==PASS);
 {context b=c;b.receipt_source++;assert(qualify(b)==HOLD);}
 {context b=c;b.receipt_kind++;assert(qualify(b)==HOLD);}
 {context b=c;b.receipt_scope++;assert(qualify(b)==HOLD);}
 {context b=c;b.now--;assert(qualify(b)==HOLD);}
 {context b=c;b.consent_from_repetition=1;assert(qualify(b)==HOLD);}
 {context b=c;b.compelled_reason=1;assert(qualify(b)==HOLD);}
 {context b=c;b.refuse=1;assert(qualify(b)==REFUSE);}
 {context b=c;b.revoked=1;assert(qualify(b)==HOLD);}
 {context b=c;b.receipt_domain++;assert(qualify(b)==HOLD);}
 {context b=c;b.access=0;assert(qualify(b)==HOLD);}
 {context b=c;b.counterpart_refuse=1;assert(qualify(b)==REFUSE);}
 {context b=c;b.stop=1;assert(qualify(b)==STOP);}
 {context b=c;b.after++;assert(qualify(b)==HOLD);}
 {context b=c;b.now=0;assert(qualify(b)==HOLD);}
 {context b=c;b.stop=b.refuse=1;assert(qualify(b)==STOP);}
 assert(eval(0,c)==HOLD);
 {context b=c;b.revoked=b.revocation_authorized=1;b.parent=b.decision;assert(qualify(b)==PASS);}
 puts("31 assertions passed");return 0;
}
