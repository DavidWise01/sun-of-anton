/* SELF-062 numerical Hopf geometry and synthetic register. */
const qualify = function qualify(){
 const tau=2*Math.PI,N=13,eps=1e-12,counts={},failures=[];let total=0,maxNorm=0,maxFiber=0,records=0;
 const check=(name,ok,detail)=>{total++;counts[name]=(counts[name]||0)+1;if(!ok)failures.push({name,detail})};
 const point=(theta,phi,a)=>[Math.cos(theta/2)*Math.cos(a),Math.cos(theta/2)*Math.sin(a),Math.sin(theta/2)*Math.cos(a-phi),Math.sin(theta/2)*Math.sin(a-phi)];
 const hopf=([x,y,u,v])=>[2*(x*u+y*v),2*(y*u-x*v),x*x+y*y-u*u-v*v];
 const dist=(a,b)=>Math.hypot(...a.map((x,i)=>x-b[i]));
 const baseKeys=new Set(),allKeys=new Set(),key=p=>p.map(x=>Math.round(x*1e10)).join(",");
 for(let j=0;j<N;j++)for(let k=0;k<N;k++){
  const t=Math.PI*(j+1)/(N+1),p=tau*k/N,b=[Math.sin(t)*Math.cos(p),Math.sin(t)*Math.sin(p),Math.cos(t)],fkeys=new Set(),tag=[j,k];
  baseKeys.add(key(b));let state={phase:0,h:[]};
  const advance=(s,d,expected,allow)=>!allow||expected!==s.h.length?s:{phase:s.phase+d,h:[...s.h,d]};
  for(let m=0;m<N;m++){
   let q=point(t,p,tau*m/N),h=hopf(q),err=Math.abs(Math.hypot(...q)-1),ferr=dist(h,b);
   maxNorm=Math.max(maxNorm,err);maxFiber=Math.max(maxFiber,ferr);
   fkeys.add(key(q));allKeys.add(key(q));
   check("unit three-sphere",err<eps,tag);
   check("unit base sphere",Math.abs(Math.hypot(...h)-1)<eps,tag);
   check("fiber projection invariant",ferr<eps,tag);
   check("antipodal lift projection",dist(h,hopf(q.map(x=>-x)))<eps,tag);
  }
  check("distinct fiber samples",fkeys.size===N,tag);
  check("full fiber closure",dist(point(t,p,0),point(t,p,tau))<eps,tag);
  check("half fiber antipode",dist(point(t,p,0).map(x=>-x),point(t,p,Math.PI))<eps,tag);
  for(const d of [1,-1])for(let m=0;m<N;m++){
   const old=state,pre=old.h.join(",");
   check("refusal unchanged",advance(old,d,old.h.length,false)===old,tag);
   state=advance(old,d,old.h.length,true);records++;
   check("historical prefix",state.h.slice(0,-1).join(",")===pre&&state.h.length===old.h.length+1&&old.h.join(",")===pre,tag);
   check("stale predecessor refused",advance(state,d,old.h.length,true)===state,tag);
   check("phase replay",state.phase===state.h.reduce((a,b)=>a+b,0),tag);
   check("admitted phase remains on fiber",dist(hopf(point(t,p,tau*state.phase/N)),b)<eps,tag);
  }
  check("net phase restored with retained history",state.phase===0&&state.h.length===2*N,tag);
 }
 check("distinct base census",baseKeys.size===169,baseKeys.size);
 check("distinct lifted census",allKeys.size===2197,allKeys.size);
 for(const t of [0,Math.PI])for(let m=0;m<N;m++)check("polar fiber projection",dist(hopf(point(t,0,tau*m/N)),[0,0,Math.cos(t)])<eps,[t,m]);
 return {schema:"SELF-062/1",scope:"numerical Hopf map and synthetic sequential in-memory register",base_points:baseKeys.size,phases_per_fiber:N,lifted_samples:allKeys.size,accepted_records:records,tolerance:eps,max_unit_norm_error:maxNorm,max_fiber_projection_error:maxFiber,assertions_total:total,assertions_passed:total-failures.length,assertions_by_condition:counts,failures,trust:{geometry:failures.length?"FAIL":"PASS",linking_number:"THEORETICAL_NOT_NUMERICALLY_TESTED",durable_history:"UNTESTED",authentication:"UNTESTED",external_finality:"HOLD",live_pages:"UNVERIFIED"}};
};
if(typeof module!=='undefined'&&require.main===module){const r=qualify();console.log(JSON.stringify(r,null,2));if(r.failures.length)process.exitCode=1;}
if(typeof module!=='undefined')module.exports={qualify};
