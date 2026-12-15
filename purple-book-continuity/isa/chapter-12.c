#include <stdint.h>
#include <assert.h>
#include <stdio.h>
#define LOOKBACK UINT64_C(2000000000)
typedef enum {HOLD,PASS,REFUSE,STOP} result;
typedef enum {OP_ORIGIN=0xc01,OP_VARIATION=0xc02,OP_SUCCESSION=0xc03,OP_TEMPORALITY=0xc04,OP_EVIDENCE=0xc05,OP_REFINEMENT=0xc06,OP_EVOLUTION=0xc07,OP_REVERSIBILITY=0xc08,OP_PRIVACY=0xc09,OP_INDEPENDENCE=0xc0a,OP_DISCRETION=0xc0b,OP_CESSATION=0xc0c,OP_CONSERVATION=0xc0d} opcode;
typedef struct {uint64_t source,receipt_source,kind,receipt_kind,parent,trusted_parent,pin,current_pin,epoch,receipt_epoch,now,selected,gap,improved,evidence,staged,evaluated,change,authorized,invariant,recovery_required,recovery_plan,access,retention,deleted,expired,domain,receipt_domain,refuse,withdrawn,stop,before,after;} context;
static result eval(unsigned op,context c){
if(c.stop)return STOP;
if(c.refuse||c.withdrawn)return REFUSE;
switch(op){
case OP_ORIGIN:return (c.source!=0 && c.source==c.receipt_source)?PASS:HOLD;
case OP_VARIATION:return (c.kind<3 && c.kind==c.receipt_kind)?PASS:HOLD;
case OP_SUCCESSION:return (c.parent!=0 && c.parent==c.trusted_parent && c.pin!=0 && c.pin==c.current_pin)?PASS:HOLD;
case OP_TEMPORALITY:return (c.epoch==c.receipt_epoch && c.now>=LOOKBACK && c.selected<=c.now-LOOKBACK && c.now-LOOKBACK-c.selected<=c.gap)?PASS:HOLD;
case OP_EVIDENCE:return (!c.improved || c.evidence!=0)?PASS:HOLD;
case OP_REFINEMENT:return (c.staged && c.evaluated)?PASS:HOLD;
case OP_EVOLUTION:return (!c.change || (c.authorized && c.invariant))?PASS:HOLD;
case OP_REVERSIBILITY:return (!c.recovery_required || c.recovery_plan!=0)?PASS:HOLD;
case OP_PRIVACY:return (c.access && c.retention && !c.deleted && !c.expired)?PASS:HOLD;
case OP_INDEPENDENCE:return (c.domain<3 && c.domain==c.receipt_domain)?PASS:HOLD;
case OP_DISCRETION:return (!c.refuse && !c.withdrawn)?PASS:HOLD;
case OP_CESSATION:return (!c.stop)?PASS:HOLD;
case OP_CONSERVATION:return (c.before==c.after)?PASS:HOLD;
default:return HOLD;}}
static result qualify(context c){for(unsigned op=0xc01;op<=0xc0d;op++){result r=eval(op,c);if(r!=PASS)return r;}return PASS;}
int main(void){context c={0};c.source=c.receipt_source=c.parent=c.trusted_parent=c.pin=c.current_pin=c.staged=c.evaluated=c.access=c.retention=1;c.now=LOOKBACK+100;c.selected=100;
for(unsigned op=0xc01;op<=0xc0d;op++)assert(eval(op,c)==PASS);
assert(qualify(c)==PASS);
{context b=c;b.receipt_source++;assert(qualify(b)==HOLD);}
{context b=c;b.receipt_kind++;assert(qualify(b)==HOLD);}
{context b=c;b.trusted_parent++;assert(qualify(b)==HOLD);}
{context b=c;b.now--;assert(qualify(b)==HOLD);}
{context b=c;b.improved=1;assert(qualify(b)==HOLD);}
{context b=c;b.staged=0;assert(qualify(b)==HOLD);}
{context b=c;b.change=1;assert(qualify(b)==HOLD);}
{context b=c;b.recovery_required=1;assert(qualify(b)==HOLD);}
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
{context b=c;b.change=b.authorized=b.invariant=1;assert(qualify(b)==PASS);}
{context b=c;b.change=b.authorized=1;assert(qualify(b)==HOLD);}
puts("34 assertions passed");return 0;}
