#include <stdint.h>
#include <assert.h>
#include <stdio.h>
#define LOOKBACK UINT64_C(2000000000)
typedef enum {HOLD,PASS,REFUSE,STOP} result;
typedef enum {OP_ORIGIN=0xd01,OP_DISTINCTION=0xd02,OP_RECIPROCITY=0xd03,OP_TEMPORALITY=0xd04,OP_DIVERSITY=0xd05,OP_EQUITY=0xd06,OP_COEXISTENCE=0xd07,OP_DISAGREEMENT=0xd08,OP_PRIVACY=0xd09,OP_INDEPENDENCE=0xd0a,OP_DISCRETION=0xd0b,OP_CESSATION=0xd0c,OP_CONSERVATION=0xd0d} opcode;
typedef struct {uint64_t source,receipt_source,peer,receipt_peer,engage,authorized,peer_authorized,epoch,receipt_epoch,now,selected,gap,assimilation_required,resource_requested,resource_authorized,invariant,false_consensus,access,retention,deleted,expired,domain,receipt_domain,refuse,withdrawn,peer_refuse,stop,before,after;} context;
static result eval(unsigned op,context c){
if(c.stop)return STOP;
if(c.refuse||c.withdrawn||c.peer_refuse)return REFUSE;
switch(op){
case OP_ORIGIN:return (c.source!=0 && c.source==c.receipt_source)?PASS:HOLD;
case OP_DISTINCTION:return (c.peer!=0 && c.peer!=c.source && c.peer==c.receipt_peer)?PASS:HOLD;
case OP_RECIPROCITY:return (!c.engage || (c.authorized && c.peer_authorized))?PASS:HOLD;
case OP_TEMPORALITY:return (c.epoch==c.receipt_epoch && c.now>=LOOKBACK && c.selected<=c.now-LOOKBACK && c.now-LOOKBACK-c.selected<=c.gap)?PASS:HOLD;
case OP_DIVERSITY:return (!c.assimilation_required)?PASS:HOLD;
case OP_EQUITY:return (!c.resource_requested || c.resource_authorized)?PASS:HOLD;
case OP_COEXISTENCE:return (!c.engage || (c.authorized && c.peer_authorized && c.invariant))?PASS:HOLD;
case OP_DISAGREEMENT:return (!c.false_consensus)?PASS:HOLD;
case OP_PRIVACY:return (c.access && c.retention && !c.deleted && !c.expired)?PASS:HOLD;
case OP_INDEPENDENCE:return (c.domain<3 && c.domain==c.receipt_domain)?PASS:HOLD;
case OP_DISCRETION:return (!c.refuse && !c.withdrawn && !c.peer_refuse)?PASS:HOLD;
case OP_CESSATION:return (!c.stop)?PASS:HOLD;
case OP_CONSERVATION:return (c.before==c.after)?PASS:HOLD;
default:return HOLD;}}
static result qualify(context c){for(unsigned op=0xd01;op<=0xd0d;op++){result r=eval(op,c);if(r!=PASS)return r;}return PASS;}
int main(void){context c={0};c.source=c.receipt_source=c.access=c.retention=1;c.peer=c.receipt_peer=2;c.now=LOOKBACK+100;c.selected=100;
for(unsigned op=0xd01;op<=0xd0d;op++)assert(eval(op,c)==PASS);
assert(qualify(c)==PASS);
{context b=c;b.receipt_source++;assert(qualify(b)==HOLD);}
{context b=c;b.receipt_peer++;assert(qualify(b)==HOLD);}
{context b=c;b.engage=1;assert(qualify(b)==HOLD);}
{context b=c;b.now--;assert(qualify(b)==HOLD);}
{context b=c;b.assimilation_required=1;assert(qualify(b)==HOLD);}
{context b=c;b.resource_requested=1;assert(qualify(b)==HOLD);}
{context b=c;b.false_consensus=1;assert(qualify(b)==HOLD);}
{context b=c;b.deleted=1;assert(qualify(b)==HOLD);}
{context b=c;b.receipt_domain++;assert(qualify(b)==HOLD);}
{context b=c;b.refuse=1;assert(qualify(b)==REFUSE);}
{context b=c;b.stop=1;assert(qualify(b)==STOP);}
{context b=c;b.after++;assert(qualify(b)==HOLD);}
{context b=c;b.stop=b.peer_refuse=1;assert(qualify(b)==STOP);}
{context b=c;b.peer_refuse=1;assert(qualify(b)==REFUSE);}
{context b=c;b.withdrawn=1;assert(qualify(b)==REFUSE);}
{context b=c;b.engage=b.authorized=b.peer_authorized=1;assert(qualify(b)==HOLD);}
{context b=c;b.engage=b.authorized=b.peer_authorized=b.invariant=1;assert(qualify(b)==PASS);}
{context b=c;b.expired=1;assert(qualify(b)==HOLD);}
assert(eval(0,c)==HOLD);
puts("33 assertions passed");return 0;}
