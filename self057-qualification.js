/* SELF-057 · deterministic synthetic qualification; no persistent authority writes. */
const qualify = function qualify(){
 const N=13,mod=x=>((x%N)+N)%N,gcd=(a,b)=>{a=Math.abs(a);b=Math.abs(b);while(b){[a,b]=[b,a%b]}return a}, failures=[],counts={};let total=0;
 const check=(name,ok,detail)=>{total++;counts[name]=(counts[name]||0)+1;if(!ok)failures.push({name,detail})};
 const genesis=()=>({u:0,v:0,history:[]});
 const advance=(s,du,dv,expected,allow)=>{if(!allow||expected!==s.history.length)return s;const u=s.u+du,v=s.v+dv;return {u,v,history:[...s.history,{n:s.history.length+1,u,v,du,dv}]}};
 const projection=s=>{let u=2*Math.PI*mod(s.u)/N,v=2*Math.PI*mod(s.v)/N;return [(1+.36*Math.cos(v))*Math.cos(u),(1+.36*Math.cos(v))*Math.sin(u),.36*Math.sin(v)]};
 let pairs=0,maxHistory=0,closureError=0;
 for(let p=-6;p<=6;p++)for(let q=-6;q<=6;q++){
  if(p===0&&q===0)continue;
  const g=gcd(p,q),a=p/g,b=q/g,tag=[p,q];pairs++;
  let s=genesis();const initial=projection(s);const orbit=new Set();
  for(const direction of [1,-1]){
   for(let j=0;j<N;j++){
    const old=s,oldBytes=JSON.stringify(old.history);
    if(direction===1)orbit.add(mod(s.u)+","+mod(s.v));
    const denied=advance(s,a*direction,b*direction,s.history.length,false);
    check("refusal retains state",denied===s,tag);
    s=advance(s,a*direction,b*direction,s.history.length,true);
    check("one append",s.history.length===old.history.length+1,tag);
    check("prefix retained",JSON.stringify(s.history.slice(0,-1))===oldBytes&&JSON.stringify(old.history)===oldBytes,tag);
    check("exact lifted displacement",s.u-old.u===a*direction&&s.v-old.v===b*direction,tag);
    check("stale predecessor refusal",advance(s,a,b,old.history.length,true)===s,tag);
    const rec=s.history[s.history.length-1];
    check("record consistency",rec.n===s.history.length&&rec.u===s.u&&rec.v===s.v,tag);
   }
   const pos=projection(s),err=Math.hypot(...pos.map((x,i)=>x-initial[i]));closureError=Math.max(closureError,err);
   check("visible closure",err<1e-12,tag);
   check("lifted endpoint",s.u===(direction===1?N*a:0)&&s.v===(direction===1?N*b:0),tag);
   check("history not erased",s.history.length===(direction===1?N:2*N),tag);
  }
  check("distinct sampled orbit",orbit.size===N,tag);
  let u=0,v=0;let consistent=s.history.every((r,i)=>{u+=r.du;v+=r.dv;return r.n===i+1&&r.u===u&&r.v===v});
  check("replay agrees",consistent&&u===s.u&&v===s.v,tag);
  maxHistory=Math.max(maxHistory,s.history.length);
 }
 const stationary=genesis();check("stationary zero pair classified separately",gcd(0,0)===0&&stationary.history.length===0,"0,0");
 return {schema:"SELF-057/1",scope:"synthetic in-memory discrete torus lift and append-only register",winding_domain:"integers -6..6 excluding zero pair; normalized by gcd",nonstationary_pairs:pairs,stationary_pairs:1,steps_per_primitive_orbit:N,forward_reverse_trials:pairs,accepted_step_records:pairs*2*N,max_history_records:maxHistory,max_projected_closure_error:closureError,assertions_total:total,assertions_passed:total-failures.length,assertions_by_condition:counts,failures,trust:{synthetic_geometry:failures.length?"FAIL":"PASS",durable_history:"NOT TESTED",authentication:"NOT TESTED",external_finality:"HOLD",live_pages:"UNVERIFIED"}};
};
if(typeof module!=='undefined'&&require.main===module){const r=qualify();console.log(JSON.stringify(r,null,2));if(r.failures.length)process.exitCode=1;}
if(typeof module!=='undefined')module.exports={qualify};
