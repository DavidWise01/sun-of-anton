/* SELF-060: exact integer group hierarchy qualification. */
const qualify = function qualify(){
 const I=[1,0,0,0,1,0,0,0,1],X=[1,0,0,0,0,-1,0,1,0],Y=[0,0,1,0,1,0,-1,0,0],Z=[0,-1,0,1,0,0,0,0,1],tr=a=>[a[0],a[3],a[6],a[1],a[4],a[7],a[2],a[5],a[8]],mul=(a,b)=>Array.from({length:9},(_,i)=>{let r=Math.floor(i/3),c=i%3;return a[3*r]*b[c]+a[3*r+1]*b[c+3]+a[3*r+2]*b[c+6]}),key=a=>a.join(","),eq=(a,b)=>key(a)===key(b),M=[X,tr(X),Y,tr(Y),Z,tr(Z)];
 const generate=gens=>{let found=new Map([[key(I),I]]),q=[I];for(let i=0;i<q.length;i++)for(const g of gens){let a=mul(g,q[i]);if(!found.has(key(a))){found.set(key(a),a);q.push(a)}}return q};
 const G=generate(M),comm=(a,b)=>mul(mul(mul(a,b),tr(a)),tr(b)), A=generate(G.flatMap(a=>G.map(b=>comm(a,b)))), V=generate(A.flatMap(a=>A.map(b=>comm(a,b)))), E=generate(V.flatMap(a=>V.map(b=>comm(a,b))));
 const counts={},failures=[];let total=0;
 const check=(name,ok,detail)=>{total++;counts[name]=(counts[name]||0)+1;if(!ok)failures.push({name,detail})};
 const levels=[E,V,A,G], sizes=[1,4,12,24]; const sets=levels.map(l=>new Set(l.map(key)));
 for(let i=0;i<4;i++){let l=levels[i];check("group cardinality",l.length===sizes[i],i);for(const a of l){check("inverse membership",sets[i].has(key(tr(a))),i);for(const b of l)check("group closure",sets[i].has(key(mul(a,b))),i)}}
 const diag=[[1,0,0,0,-1,0,0,0,-1],[-1,0,0,0,1,0,0,0,-1],[-1,0,0,0,-1,0,0,0,1],I];
 check("V4 axial half-turn identity",diag.every(a=>sets[1].has(key(a)))&&V.length===4,"V4");
 const diagonals=[[1,1,1],[1,1,-1],[1,-1,1],[1,-1,-1]];
 const perm=a=>diagonals.map(v=>{let w=[0,1,2].map(i=>a[3*i]*v[0]+a[3*i+1]*v[1]+a[3*i+2]*v[2]);return diagonals.findIndex(d=>d.every((x,j)=>x===w[j]*w[0]))});
 const parity=p=>p.reduce((s,x,i)=>s+p.slice(i+1).filter(y=>y<x).length,0)%2;
 check("faithful diagonal action",new Set(G.map(a=>perm(a).join(","))).size===24,"S4");
 for(const a of G){let p=perm(a);check("A4 even diagonal permutations",sets[2].has(key(a))===(parity(p)===0),key(a))}
 const quotientSizes=[],quotientOrders=[];
 for(let i=1;i<4;i++){
  const H=levels[i-1],K=levels[i],S=sets[i-1];
  for(const a of K)for(const h of H)check("normality",S.has(key(mul(mul(a,h),tr(a)))),i);
  const reps=[],classOf=new Map();
  for(const a of K)if(!classOf.has(key(a))){let id=reps.length;reps.push(a);for(const h of H)classOf.set(key(mul(a,h)),id)}
  quotientSizes.push(reps.length);check("quotient index",reps.length===sizes[i]/sizes[i-1],i);
  for(const a of K)for(const b of K)check("quotient product well-defined",classOf.get(key(mul(a,b)))===classOf.get(key(mul(reps[classOf.get(key(a))],reps[classOf.get(key(b))]))),i);
  const orders=reps.map(a=>{let x=a,n=1;while(!S.has(key(x))&&n<=K.length){x=mul(a,x);n++}return n}).sort((a,b)=>a-b);quotientOrders.push(orders);check("quotient element orders",orders.join(",")===[[1,2,2,2],[1,3,3],[1,2]][i-1].join(","),i);
 }
 let h=[],state=I;const replay=records=>records.reduce((a,m)=>mul(m,a),I);let paths=0;
 for(const a of G){let prior=h.slice(),old=state;h=[...h,a,tr(a)];state=mul(tr(a),mul(a,state));paths++;check("inverse restores orientation",eq(state,old),paths);check("historical prefix",prior.every((m,i)=>eq(m,h[i]))&&h.length===prior.length+2,paths);check("replay agrees",eq(replay(h),state),paths)}
 return {schema:"SELF-060/1",scope:"exact integer rotation groups, quotient products and synthetic append-only register",group_sizes:levels.map(l=>l.length),quotient_sizes:quotientSizes,quotient_element_orders:quotientOrders,history_pairs:paths,accepted_records:h.length,assertions_total:total,assertions_passed:total-failures.length,assertions_by_condition:counts,failures,trust:{geometry:failures.length?"FAIL":"PASS",durable_history:"UNTESTED",authentication:"UNTESTED",external_finality:"HOLD",live_pages:"UNVERIFIED"}};
};
if(typeof module!=='undefined'&&require.main===module){const r=qualify();console.log(JSON.stringify(r,null,2));if(r.failures.length)process.exitCode=1;}
if(typeof module!=='undefined')module.exports={qualify};
