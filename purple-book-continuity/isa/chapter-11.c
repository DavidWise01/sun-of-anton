#include <stdint.h>
#include <assert.h>
#include <stdio.h>
#define LOOKBACK UINT64_C(2000000000)
typedef enum {HOLD,PASS,REFUSE,STOP} result;
typedef enum {OP_ORIGIN=0xb01,OP_DISTINCTION=0xb02,OP_INTEGRITY=0xb03,OP_TEMPORALITY=0xb04,OP_AUTHORITY=0xb05,OP_SUCCESSION=0xb06,OP_RECOVERY=0xb07,OP_UNCERTAINTY=0xb08,OP_PRIVACY=0xb09,OP_INDEPENDENCE=0xb0a,OP_DISCRETION=0xb0b,OP_CESSATION=0xb0c,OP_CONSERVATION=0xb0d} opcode;
typedef struct {uint64_t source,receipt_source,kind,receipt_kind,payload,receipt_payload,epoch,receipt_epoch,now,selected,gap,authorized,parent,trusted_parent,pin,current_pin,staged,verified,complete,conflict,access,retention,deleted,expired,domain,receipt_domain,refuse,withdrawn,stop,before,after;} context;
static result eval(unsigned op,context c){
if(c.stop)return STOP;
if(c.refuse||c.withdrawn)return REFUSE;
switch(op){
case OP_ORIGIN:return (c.source!=0 && c.source==c.receipt_source)?PASS:HOLD;
case OP_DISTINCTION:return (c.kind<3 && c.kind==c.receipt_kind)?PASS:HOLD;
case OP_INTEGRITY:return (c.payload!=0 && c.payload==c.receipt_payload)?PASS:HOLD;
case OP_TEMPORALITY:return (c.epoch==c.receipt_epoch && c.now>=LOOKBACK && c.selected<=c.now-LOOKBACK && c.now-LOOKBACK-c.selected<=c.gap)?PASS:HOLD;
case OP_AUTHORITY:return (c.authorized)?PASS:HOLD;
case OP_SUCCESSION:return (c.parent!=0 && c.parent==c.trusted_parent && c.pin!=0 && c.pin==c.current_pin)?PASS:HOLD;
case OP_RECOVERY:return (c.staged && c.verified)?PASS:HOLD;
case OP_UNCERTAINTY:return (c.complete && !c.conflict)?PASS:HOLD;
case OP_PRIVACY:return (c.access && c.retention && !c.deleted && !c.expired)?PASS:HOLD;
case OP_INDEPENDENCE:return (c.domain<3 && c.domain==c.receipt_domain)?PASS:HOLD;
case OP_DISCRETION:return (!c.refuse && !c.withdrawn)?PASS:HOLD;
case OP_CESSATION:return (!c.stop)?PASS:HOLD;
case OP_CONSERVATION:return (c.before==c.after)?PASS:HOLD;
default:return HOLD;}}
static result qualify(context c){for(unsigned op=0xb01;op<=0xb0d;op++){result r=eval(op,c);if(r!=PASS)return r;}return PASS;}
int main(void){context c={0};c.source=c.receipt_source=c.payload=c.receipt_payload=c.authorized=c.parent=c.trusted_parent=c.pin=c.current_pin=c.staged=c.verified=c.complete=c.access=c.retention=1;c.now=LOOKBACK+100;c.selected=100;
for(unsigned op=0xb01;op<=0xb0d;op++)assert(eval(op,c)==PASS);
assert(qualify(c)==PASS);
{context b=c;b.receipt_source++;assert(qualify(b)==HOLD);}
{context b=c;b.receipt_kind++;assert(qualify(b)==HOLD);}
{context b=c;b.receipt_payload++;assert(qualify(b)==HOLD);}
{context b=c;b.now--;assert(qualify(b)==HOLD);}
{context b=c;b.authorized=0;assert(qualify(b)==HOLD);}
{context b=c;b.trusted_parent++;assert(qualify(b)==HOLD);}
{context b=c;b.staged=0;assert(qualify(b)==HOLD);}
{context b=c;b.conflict=1;assert(qualify(b)==HOLD);}
{context b=c;b.deleted=1;assert(qualify(b)==HOLD);}
{context b=c;b.receipt_domain++;assert(qualify(b)==HOLD);}
{context b=c;b.refuse=1;assert(qualify(b)==REFUSE);}
{context b=c;b.stop=1;assert(qualify(b)==STOP);}
{context b=c;b.after++;assert(qualify(b)==HOLD);}
{context b=c;b.stop=b.withdrawn=1;assert(qualify(b)==STOP);}
{context b=c;b.current_pin++;assert(qualify(b)==HOLD);}
{context b=c;b.expired=1;assert(qualify(b)==HOLD);}
{context b=c;b.withdrawn=1;assert(qualify(b)==REFUSE);}
assert(eval(0,c)==HOLD);
puts("32 assertions passed");return 0;}
