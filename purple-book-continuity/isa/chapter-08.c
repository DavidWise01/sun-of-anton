/* NEON ISA-008 C11 reference evaluator */
#include <stdint.h>
#include <assert.h>
#include <stdio.h>
#define LOOKBACK UINT64_C(2000000000)
typedef enum { HOLD,PASS,REFUSE,STOP } result;
typedef enum {
 OP_ORIGIN=0x801,
 OP_DISTINCTION=0x802,
 OP_INTEGRITY=0x803,
 OP_TEMPORALITY=0x804,
 OP_ATTRIBUTION=0x805,
 OP_CORRECTION=0x806,
 OP_DISCRETION=0x807,
 OP_PRIVACY=0x808,
 OP_FORGETTING=0x809,
 OP_MINIMIZATION=0x80a,
 OP_INDEPENDENCE=0x80b,
 OP_CESSATION=0x80c,
 OP_CONSERVATION=0x80d
} opcode;
typedef struct { uint64_t source,receipt_source,kind,receipt_kind,payload,receipt_payload,epoch,receipt_epoch,now,selected,gap,received_source,receipt_received_source,corrected,parent,record,refuse,access,retention,delete_required,expired,saved_bytes,allowed_bytes,domain,receipt_domain,stop,before,after; } context;
static result eval(unsigned op,context c){
 if(c.stop)return STOP;
 if(c.refuse)return REFUSE;
 switch(op){
 case OP_ORIGIN: return (c.source!=0 && c.source==c.receipt_source)?PASS:HOLD;
 case OP_DISTINCTION: return (c.kind<3 && c.kind==c.receipt_kind)?PASS:HOLD;
 case OP_INTEGRITY: return (c.payload!=0 && c.payload==c.receipt_payload)?PASS:HOLD;
 case OP_TEMPORALITY: return (c.epoch==c.receipt_epoch && c.now>=LOOKBACK && c.selected<=c.now-LOOKBACK && c.now-LOOKBACK-c.selected<=c.gap)?PASS:HOLD;
 case OP_ATTRIBUTION: return (c.received_source==c.receipt_received_source)?PASS:HOLD;
 case OP_CORRECTION: return (!c.corrected || (c.parent==c.record && c.record!=0))?PASS:HOLD;
 case OP_DISCRETION: return (!c.refuse)?PASS:HOLD;
 case OP_PRIVACY: return (c.access && c.retention)?PASS:HOLD;
 case OP_FORGETTING: return (!c.delete_required && !c.expired)?PASS:HOLD;
 case OP_MINIMIZATION: return (c.saved_bytes<=c.allowed_bytes)?PASS:HOLD;
 case OP_INDEPENDENCE: return (c.domain<3 && c.domain==c.receipt_domain)?PASS:HOLD;
 case OP_CESSATION: return (!c.stop)?PASS:HOLD;
 case OP_CONSERVATION: return (c.before==c.after)?PASS:HOLD;
 default:return HOLD;
 }
}
static result qualify(context c){for(unsigned op=0x801;op<=0x80d;op++){result r=eval(op,c);if(r!=PASS)return r;}return PASS;}
int main(void){
 context c={0};c.source=c.receipt_source=c.payload=c.receipt_payload=c.access=c.retention=c.record=1;c.now=LOOKBACK+100;c.selected=100;
 for(unsigned op=0x801;op<=0x80d;op++)assert(eval(op,c)==PASS);
 assert(qualify(c)==PASS);
 {context b=c;b.receipt_source++;assert(qualify(b)==HOLD);}
 {context b=c;b.receipt_kind++;assert(qualify(b)==HOLD);}
 {context b=c;b.receipt_payload++;assert(qualify(b)==HOLD);}
 {context b=c;b.now--;assert(qualify(b)==HOLD);}
 {context b=c;b.receipt_received_source++;assert(qualify(b)==HOLD);}
 {context b=c;b.corrected=1;assert(qualify(b)==HOLD);}
 {context b=c;b.refuse=1;assert(qualify(b)==REFUSE);}
 {context b=c;b.access=0;assert(qualify(b)==HOLD);}
 {context b=c;b.delete_required=1;assert(qualify(b)==HOLD);}
 {context b=c;b.saved_bytes++;assert(qualify(b)==HOLD);}
 {context b=c;b.receipt_domain++;assert(qualify(b)==HOLD);}
 {context b=c;b.stop=1;assert(qualify(b)==STOP);}
 {context b=c;b.after++;assert(qualify(b)==HOLD);}
 {context b=c;b.now=0;assert(qualify(b)==HOLD);}
 {context b=c;b.stop=b.refuse=1;assert(qualify(b)==STOP);}
 assert(eval(0,c)==HOLD);
 {context b=c;b.expired=1;assert(qualify(b)==HOLD);}
 {context b=c;b.receipt_epoch++;assert(qualify(b)==HOLD);}
 {context b=c;b.corrected=1;b.parent=b.record;assert(qualify(b)==PASS);}
 puts("33 assertions passed");return 0;
}
