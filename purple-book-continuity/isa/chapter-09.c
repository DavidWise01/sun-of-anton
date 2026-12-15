/* NEON ISA-009 C11 reference evaluator */
#include <stdint.h>
#include <assert.h>
#include <stdio.h>
#define LOOKBACK UINT64_C(2000000000)
typedef enum { HOLD,PASS,REFUSE,STOP } result;
typedef enum {
 OP_ORIGIN=0x901,
 OP_DISTINCTION=0x902,
 OP_PLURALITY=0x903,
 OP_EVIDENCE=0x904,
 OP_TEMPORALITY=0x905,
 OP_NONCONFORMITY=0x906,
 OP_DISCRETION=0x907,
 OP_REVISION=0x908,
 OP_RECONCILIATION=0x909,
 OP_BOUNDARY=0x90a,
 OP_INDEPENDENCE=0x90b,
 OP_CESSATION=0x90c,
 OP_CONSERVATION=0x90d
} opcode;
typedef struct { uint64_t source,receipt_source,kind,receipt_kind,left,right,receipt_left,receipt_right,evidence,receipt_evidence,epoch,receipt_epoch,now,selected,gap,dissent,unanimous,refuse,counterpart_refuse,revised,parent,resolved,resolution_evidence,access,retention,delete_required,expired,domain_a,domain_b,receipt_a,receipt_b,stop,payload,receipt_payload,before,after; } context;
static result eval(unsigned op,context c){
 if(c.stop)return STOP;
 if(c.refuse || c.counterpart_refuse)return REFUSE;
 switch(op){
 case OP_ORIGIN: return (c.source!=0 && c.source==c.receipt_source)?PASS:HOLD;
 case OP_DISTINCTION: return (c.kind<3 && c.kind==c.receipt_kind)?PASS:HOLD;
 case OP_PLURALITY: return (c.left!=0 && c.right!=0 && c.left!=c.right && c.left==c.receipt_left && c.right==c.receipt_right)?PASS:HOLD;
 case OP_EVIDENCE: return (c.evidence!=0 && c.evidence==c.receipt_evidence)?PASS:HOLD;
 case OP_TEMPORALITY: return (c.epoch==c.receipt_epoch && c.now>=LOOKBACK && c.selected<=c.now-LOOKBACK && c.now-LOOKBACK-c.selected<=c.gap)?PASS:HOLD;
 case OP_NONCONFORMITY: return (!c.dissent || !c.unanimous)?PASS:HOLD;
 case OP_DISCRETION: return (!c.refuse && !c.counterpart_refuse)?PASS:HOLD;
 case OP_REVISION: return (!c.revised || (c.parent==c.left && c.left!=0))?PASS:HOLD;
 case OP_RECONCILIATION: return (!c.resolved || c.resolution_evidence!=0)?PASS:HOLD;
 case OP_BOUNDARY: return (c.access && c.retention && !c.delete_required && !c.expired)?PASS:HOLD;
 case OP_INDEPENDENCE: return (c.domain_a<3 && c.domain_b<3 && c.domain_a!=c.domain_b && c.domain_a==c.receipt_a && c.domain_b==c.receipt_b)?PASS:HOLD;
 case OP_CESSATION: return (!c.stop)?PASS:HOLD;
 case OP_CONSERVATION: return (c.payload!=0 && c.payload==c.receipt_payload && c.before==c.after)?PASS:HOLD;
 default:return HOLD;
 }
}
static result qualify(context c){for(unsigned op=0x901;op<=0x90d;op++){result r=eval(op,c);if(r!=PASS)return r;}return PASS;}
int main(void){
 context c={0};c.source=c.receipt_source=c.left=c.receipt_left=c.evidence=c.receipt_evidence=c.access=c.retention=c.payload=c.receipt_payload=1;c.right=c.receipt_right=2;c.domain_b=c.receipt_b=1;c.now=LOOKBACK+100;c.selected=100;
 for(unsigned op=0x901;op<=0x90d;op++)assert(eval(op,c)==PASS);
 assert(qualify(c)==PASS);
 {context b=c;b.receipt_source++;assert(qualify(b)==HOLD);}
 {context b=c;b.receipt_kind++;assert(qualify(b)==HOLD);}
 {context b=c;b.receipt_right++;assert(qualify(b)==HOLD);}
 {context b=c;b.receipt_evidence++;assert(qualify(b)==HOLD);}
 {context b=c;b.now--;assert(qualify(b)==HOLD);}
 {context b=c;b.dissent=1;b.unanimous=1;assert(qualify(b)==HOLD);}
 {context b=c;b.refuse=1;assert(qualify(b)==REFUSE);}
 {context b=c;b.revised=1;assert(qualify(b)==HOLD);}
 {context b=c;b.resolved=1;assert(qualify(b)==HOLD);}
 {context b=c;b.access=0;assert(qualify(b)==HOLD);}
 {context b=c;b.receipt_b++;assert(qualify(b)==HOLD);}
 {context b=c;b.stop=1;assert(qualify(b)==STOP);}
 {context b=c;b.after++;assert(qualify(b)==HOLD);}
 {context b=c;b.now=0;assert(qualify(b)==HOLD);}
 {context b=c;b.stop=b.refuse=1;assert(qualify(b)==STOP);}
 assert(eval(0,c)==HOLD);
 {context b=c;b.counterpart_refuse=1;assert(qualify(b)==REFUSE);}
 {context b=c;b.receipt_epoch++;assert(qualify(b)==HOLD);}
 {context b=c;b.delete_required=1;assert(qualify(b)==HOLD);}
 {context b=c;b.expired=1;assert(qualify(b)==HOLD);}
 {context b=c;b.dissent=1;assert(qualify(b)==PASS);}
 {context b=c;b.resolved=1;b.resolution_evidence=3;assert(qualify(b)==PASS);}
 puts("36 assertions passed");return 0;
}
