/* SELF-058: exact integer rotations; synthetic register only. */
const qualify = function qualify(){
 const I=[1,0,0,0,1,0,0,0,1],X=[1,0,0,0,0,-1,0,1,0],Y=[0,0,1,0,1,0,-1,0,0],Z=[0,-1,0,1,0,0,0,0,1];
 const tr=a=>[a[0],a[3],a[6],a[1],a[4],a[7],a[2],a[5],a[8]],mul=(a,b)=>Array.from({length:9},(_,i)=>{const r=Math.floor(i/3),c=i%3;return a[3*r]*b[c]+a[3*r+1]*b[3+c]+a[3*r+2]*b[6+c]}),eq=(a,b)=>a.every((x,i)=>x===b[i]),det=a=>a[0]*(a[4]*a[8]-a[5]*a[7])-a[1]*(a[3]*a[8]-a[5]*a[6])+a[2]*(a[3]*a[7]-a[4]*a[6]);
 const moves=[X,tr(X),Y,tr(Y),Z,tr(Z)],counts={},failures=[];let total=0,paths=0,steps=0,orderDifferent=0,orderSame=0;
 const check=(name,ok,detail)=>{total++;counts[name]=(counts[name]||0)+1;if(!ok)failures.push({name,detail})};
 const orientations=new Set([I.join(",")]),queue=[I];
 for(let k=0;k<queue.length;k++)for(const m of moves){const n=mul(m,queue[k]),key=n.join(",");if(!orientations.has(key)){orientations.add(key);queue.push(n)}}
 check("rotation group cardinality",queue.length===24,"cube");
 for(const a of queue){check("group orthogonality",eq(mul(a,tr(a)),I),a);check("group proper determinant",det(a)===1,a);for(const b of queue)check("group closure",orientations.has(mul(a,b).join(",")),a)}
 for(let a=0;a<6;a++)for(let b=0;b<6;b++){const different=!eq(mul(moves[a],moves[b]),mul(moves[b],moves[a]));if(different)orderDifferent++;else orderSame++;check("ordered pair classification",different===(Math.floor(a/2)!==Math.floor(b/2)),[a,b])}
 const advance=(s,m,expected,allow)=>!allow||expected!==s.h.length?s:{r:mul(moves[m],s.r),h:[...s.h,m]};
 const replay=h=>h.reduce((r,m)=>mul(moves[m],r),I);
 for(let code=0;code<1296;code++){
  let v=code,seq=[];for(let j=0;j<4;j++){seq.push(v%6);v=Math.floor(v/6)}paths++;
  let s={r:I,h:[]};
  for(const m of [...seq,...seq.slice().reverse().map(x=>x^1)]){
   const old=s,pre=JSON.stringify(old.h);
   check("refusal preserves state",advance(s,m,s.h.length,false)===s,seq);
   s=advance(s,m,s.h.length,true);steps++;
   check("prefix preserved",JSON.stringify(s.h.slice(0,-1))===pre&&JSON.stringify(old.h)===pre,seq);
   check("one append",s.h.length===old.h.length+1,seq);
   check("stale predecessor refused",advance(s,m,old.h.length,true)===s,seq);
   check("exact ordered replay",eq(s.r,replay(s.h)),seq);
   check("proper rotation",eq(mul(s.r,tr(s.r)),I)&&det(s.r)===1,seq);
   check("orientation in group",orientations.has(s.r.join(",")),seq);
  }
  check("inverse path restores orientation",eq(s.r,I),seq);
  check("inverse path retains history",s.h.length===8,seq);
 }
 return {schema:"SELF-058/1",scope:"exact integer cube rotations and synthetic in-memory append-only register",rotation_group_size:queue.length,ordered_pairs:36,noncommuting_pairs:orderDifferent,commuting_pairs:orderSame,forward_inverse_trials:paths,accepted_step_records:steps,assertions_total:total,assertions_passed:total-failures.length,assertions_by_condition:counts,failures,trust:{synthetic_rotation:failures.length?"FAIL":"PASS",durable_history:"UNTESTED",authentication:"UNTESTED",external_finality:"HOLD",live_pages:"UNVERIFIED"}};
};
if(typeof module!=='undefined'&&require.main===module){const r=qualify();console.log(JSON.stringify(r,null,2));if(r.failures.length)process.exitCode=1;}
if(typeof module!=='undefined')module.exports={qualify};
