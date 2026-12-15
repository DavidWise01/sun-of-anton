/* NEON ISA-010 C11 reference evaluator */
#include <stdint.h>
#include <assert.h>
#include <stdio.h>
#define LOOKBACK UINT64_C(2000000000)
typedef enum { HOLD,PASS,REFUSE,STOP } result;
typedef enum {
 OP_ORIGIN=0xa01,
 OP_DISTINCTION=0xa02,
 OP_SCOPE=0xa03,
 OP_TEMPORALITY=0xa04,
 OP_NONCOERCION=0xa05,
 OP_RELEASE=0xa06,
 OP_WITHDRAWAL=0xa07,
 OP_RETURN=0xa08,
 OP_PRIVACY=0xa09,
 OP_INDEPENDENCE=0xa0a,
 OP_RECIPROCITY=0xa0b,
 OP_CESSATION=0xa0c,
 OP_CONSERVATION=0xa0d
} opcode;
typedef struct { uint64_t source,receipt_source,kind,receipt_kind,scope,receipt_scope,epoch,receipt_epoch,now,selected,gap,inferred_consent,release_required,release_receipt,withdrawn,refuse,counterpart_refuse,return_requested,return_authorized,parent,decision,access,retention,delete_required,expired,domain,receipt_domain,continuation,continuation_authorized,stop,payload,receipt_payload,before,after; } context;
static result eval(unsigned op,context c){
 if(c.stop)return STOP;
 if(c.withdrawn || c.refuse || c.counterpart_refuse)return REFUSE;
 switch(op){
 case OP_ORIGIN: return (c.source!=0 && c.source==c.receipt_source)?PASS:HOLD;
 case OP_DISTINCTION: return (c.kind<3 && c.kind==c.receipt_kind)?PASS:HOLD;
 case OP_SCOPE: return (c.scope!=0 && c.scope==c.receipt_scope)?PASS:HOLD;
 case OP_TEMPORALITY: return (c.epoch==c.receipt_epoch && c.now>=LOOKBACK && c.selected<=c.now-LOOKBACK && c.now-LOOKBACK-c.selected<=c.gap)?PASS:HOLD;
 case OP_NONCOERCION: return (!c.inferred_consent)?PASS:HOLD;
 case OP_RELEASE: return (!c.release_required || c.release_receipt!=0)?PASS:HOLD;
 case OP_WITHDRAWAL: return (!c.withdrawn && !c.refuse && !c.counterpart_refuse)?PASS:HOLD;
 case OP_RETURN: return (!c.return_requested || (c.return_authorized && c.parent==c.decision && c.decision!=0))?PASS:HOLD;
 case OP_PRIVACY: return (c.access && c.retention && !c.delete_required && !c.expired)?PASS:HOLD;
 case OP_INDEPENDENCE: return (c.domain<3 && c.domain==c.receipt_domain)?PASS:HOLD;
 case OP_RECIPROCITY: return (!c.continuation || c.continuation_authorized)?PASS:HOLD;
 case OP_CESSATION: return (!c.stop)?PASS:HOLD;
 case OP_CONSERVATION: return (c.payload!=0 && c.payload==c.receipt_payload && c.before==c.after)?PASS:HOLD;
 default:return HOLD;
 }
}
static result qualify(context c){for(unsigned op=0xa01;op<=0xa0d;op++){result r=eval(op,c);if(r!=PASS)return r;}return PASS;}
int main(void){
 context c={0};c.source=c.receipt_source=c.scope=c.receipt_scope=c.access=c.retention=c.payload=c.receipt_payload=c.decision=1;c.now=LOOKBACK+100;c.selected=100;
 for(unsigned op=0xa01;op<=0xa0d;op++)assert(eval(op,c)==PASS);
 assert(qualify(c)==PASS);
 {context b=c;b.receipt_source++;assert(qualify(b)==HOLD);}
 {context b=c;b.receipt_kind++;assert(qualify(b)==HOLD);}
 {context b=c;b.receipt_scope++;assert(qualify(b)==HOLD);}
 {context b=c;b.now--;assert(qualify(b)==HOLD);}
 {context b=c;b.inferred_consent=1;assert(qualify(b)==HOLD);}
 {context b=c;b.release_required=1;assert(qualify(b)==HOLD);}
 {context b=c;b.withdrawn=1;assert(qualify(b)==REFUSE);}
 {context b=c;b.return_requested=1;assert(qualify(b)==HOLD);}
 {context b=c;b.access=0;assert(qualify(b)==HOLD);}
 {context b=c;b.receipt_domain++;assert(qualify(b)==HOLD);}
 {context b=c;b.continuation=1;assert(qualify(b)==HOLD);}
 {context b=c;b.stop=1;assert(qualify(b)==STOP);}
 {context b=c;b.after++;assert(qualify(b)==HOLD);}
 {context b=c;b.now=0;assert(qualify(b)==HOLD);}
 {context b=c;b.stop=b.withdrawn=1;assert(qualify(b)==STOP);}
 assert(eval(0,c)==HOLD);
 {context b=c;b.counterpart_refuse=1;assert(qualify(b)==REFUSE);}
 {context b=c;b.receipt_epoch++;assert(qualify(b)==HOLD);}
 {context b=c;b.delete_required=1;assert(qualify(b)==HOLD);}
 {context b=c;b.expired=1;assert(qualify(b)==HOLD);}
 {context b=c;b.return_requested=b.return_authorized=1;b.parent=b.decision;assert(qualify(b)==PASS);}
 {context b=c;b.release_required=b.release_receipt=1;assert(qualify(b)==PASS);}
 {context b=c;b.return_requested=b.return_authorized=b.withdrawn=1;b.parent=b.decision;assert(qualify(b)==REFUSE);}
 puts("37 assertions passed");return 0;
}
