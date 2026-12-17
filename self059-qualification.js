/* SELF-059 · exact integer commutators; synthetic qualification only. */
const qualify = function qualify(){
 const I=[1,0,0,0,1,0,0,0,1],X=[1,0,0,0,0,-1,0,1,0],Y=[0,0,1,0,1,0,-1,0,0],Z=[0,-1,0,1,0,0,0,0,1],tr=a=>[a[0],a[3],a[6],a[1],a[4],a[7],a[2],a[5],a[8]],mul=(a,b)=>Array.from({length:9},(_,i)=>{const r=Math.floor(i/3),c=i%3;return a[3*r]*b[c]+a[3*r+1]*b[c+3]+a[3*r+2]*b[c+6]}),eq=(a,b)=>a.every((x,i)=>x===b[i]),M=[X,tr(X),Y,tr(Y),Z,tr(Z)], replay=h=>h.reduce((a,m)=>mul(M[m],a),I),counts={},failures=[],cs=new Map();let total=0,steps=0,nontrivial=0;
 const check=(n,v,d)=>{total++;counts[n]=(counts[n]||0)+1;if(!v)failures.push({n,d})};
 const append=(s,m,expected,allow)=>!allow||expected!==s.h.length?s:{a:mul(M[m],s.a),h:[...s.h,m]};
 for(let a=0;a<6;a++)for(let b=0;b<6;b++){
   const seq=[b^1,a^1,b,a],c=replay(seq),different=Math.floor(a/2)!==Math.floor(b/2),tag=[a,b];
   cs.set(c.join(","),c);if(different)nontrivial++;
   check("commutator classification",!eq(c,I)===different,tag);
   check("trace angle",c[0]+c[4]+c[8]===(different?0:3),tag);
   check("threefold closure",eq(mul(mul(c,c),c),I),tag);
   check("second power nonidentity",!eq(mul(c,c),I)===different,tag);
   let s={a:I,h:[]},signed=[0,0,0];
   for(let k=0;k<3;k++){
     for(const m of seq){
       let old=s,prior=JSON.stringify(s.h);
       check("refusal unchanged",append(s,m,s.h.length,false)===s,tag);
       s=append(s,m,s.h.length,true);steps++;signed[Math.floor(m/2)]+=m%2?-1:1;
       check("append and prefix",s.h.length===old.h.length+1&&JSON.stringify(s.h.slice(0,-1))===prior&&JSON.stringify(old.h)===prior,tag);
       check("stale predecessor refused",append(s,m,old.h.length,true)===s,tag);
       check("ordered replay",eq(s.a,replay(s.h)),tag);
       check("orthogonal",eq(mul(s.a,tr(s.a)),I),tag);
     }
     check("signed angular counts cancel",signed.every(x=>x===0),tag);
     check("expected cycle power",eq(s.a,k===0?c:k===1?mul(c,c):I),tag);
   }
   check("history retained at closure",s.h.length===12&&eq(s.a,I),tag);
 }
 let group=new Map([[I.join(","),I]]),queue=[I];for(let k=0;k<queue.length;k++)for(const c of cs.values()){const a=mul(c,queue[k]),key=a.join(",");if(!group.has(key)){group.set(key,a);queue.push(a)}}
 check("distinct commutators",cs.size===9,cs.size);check("generated subgroup cardinality",group.size===12,group.size);
 for(const a of queue)for(const b of queue)check("generated subgroup closure",group.has(mul(a,b).join(",")),a);
 const c=replay([3,1,2,0]);check("canonical matrix",eq(c,[0,-1,0,0,0,-1,1,0,0]),c);
 return {schema:"SELF-059/1",scope:"exact integer rotation commutators and synthetic sequential register",ordered_pairs:36,nontrivial_pairs:nontrivial,trivial_pairs:36-nontrivial,distinct_commutators:cs.size,generated_subgroup_size:group.size,accepted_step_records:steps,assertions_total:total,assertions_passed:total-failures.length,assertions_by_condition:counts,failures,trust:{synthetic_geometry:failures.length?"FAIL":"PASS",durable_history:"UNTESTED",authentication:"UNTESTED",external_finality:"HOLD",live_pages:"UNVERIFIED"}};
};
if(typeof module!=='undefined'&&require.main===module){const r=qualify();console.log(JSON.stringify(r,null,2));if(r.failures.length)process.exitCode=1;}
if(typeof module!=='undefined')module.exports={qualify};
