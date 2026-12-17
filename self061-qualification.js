/* SELF-061 exact binary octahedral qualification; synthetic register only. */
const qualify = function qualify(){
 const I=[2,0,0,0,0,0,0,0],neg=q=>q.map(x=>-x),conj=q=>q.map((x,i)=>i<2?x:-x),key=q=>q.join(","),eq=(a,b)=>key(a)===key(b);
 const table=[[1,2,3,4],[2,-1,4,-3],[3,-4,-1,2],[4,3,-2,-1]];
 function mul(a,b){const c=Array(8).fill(0);for(let i=0;i<4;i++)for(let j=0;j<4;j++){const t=table[i][j],k=2*(Math.abs(t)-1),s=Math.sign(t),x=a[2*i],y=a[2*i+1],u=b[2*j],v=b[2*j+1];c[k]+=s*(x*u+2*y*v);c[k+1]+=s*(x*v+y*u)}if(c.some(x=>x%2))throw Error("nonintegral coefficient");return c.map(x=>x/2)}
 const unit=i=>I.map((_,j)=>j===2*i?2:0),M=[];for(let i=1;i<4;i++){let q=Array(8).fill(0);q[1]=q[2*i+1]=1;M.push(q,conj(q))}
 const G=[I],S=new Set([key(I)]);for(let i=0;i<G.length;i++)for(const m of M){const q=mul(m,G[i]);if(!S.has(key(q))){S.add(key(q));G.push(q)}}
 const counts={},failures=[];let total=0,records=0;const check=(n,v,d)=>{total++;counts[n]=(counts[n]||0)+1;if(!v)failures.push({n,d})};
 check("binary octahedral cardinality",G.length===48,G.length);
 const projection=q=>[1,2,3].flatMap(i=>mul(mul(q,unit(i)),conj(q)));
 const fibers=new Map();for(const q of G){const k=key(projection(q));if(!fibers.has(k))fibers.set(k,[]);fibers.get(k).push(q);check("unit norm",eq(mul(q,conj(q)),I),q);check("antipodal projection",key(projection(q))===key(projection(neg(q))),q);check("antipode distinct",!eq(q,neg(q)),q);for(const r of G)check("group closure",S.has(key(mul(q,r))),[q,r])}
 check("visible group cardinality",fibers.size===24,fibers.size);
 for(const f of fibers.values())check("exact two-element fiber",f.length===2&&eq(f[0],neg(f[1])),f);
 for(const m of M){let q=I;for(let i=1;i<=8;i++){q=mul(m,q);if(i===4){check("360 spinor antipode",eq(q,neg(I)),m);check("360 visible identity",key(projection(q))===key(projection(I)),m)}if(i===8)check("720 lifted identity",eq(q,I),m)}}
 const replay=h=>h.reduce((q,m)=>mul(M[m],q),I);
 const append=(s,m,expected,allow)=>!allow||expected!==s.h.length?s:{q:mul(M[m],s.q),h:[...s.h,m]};
 for(let code=0;code<1296;code++){let n=code,h=[];for(let i=0;i<4;i++){h.push(n%6);n=Math.floor(n/6)}let s={q:I,h:[]};for(const m of [...h,...h.slice().reverse().map(x=>x^1)]){let old=s,b=key(old.h);check("refusal unchanged",append(s,m,s.h.length,false)===s,code);s=append(s,m,s.h.length,true);records++;check("historical prefix",key(s.h.slice(0,-1))===b&&key(old.h)===b&&s.h.length===old.h.length+1,code);check("stale predecessor refused",append(s,m,old.h.length,true)===s,code);check("exact lifted replay",eq(s.q,replay(s.h)),code)}check("inverse restores lift",eq(s.q,I),code);check("inverse retains records",s.h.length===8,code)}
 return {schema:"SELF-061/1",scope:"exact binary octahedral quaternion group and synthetic in-memory register",representation:"each component (a+b sqrt(2))/2, exact integer coefficients",lifted_states:G.length,visible_orientations:fibers.size,forward_inverse_trials:1296,accepted_records:records,assertions_total:total,assertions_passed:total-failures.length,assertions_by_condition:counts,failures,trust:{geometry:failures.length?"FAIL":"PASS",durable_history:"UNTESTED",authentication:"UNTESTED",external_finality:"HOLD",live_pages:"UNVERIFIED"}};
};
if(typeof module!=='undefined'&&require.main===module){const r=qualify();console.log(JSON.stringify(r,null,2));if(r.failures.length)process.exitCode=1;}
if(typeof module!=='undefined')module.exports={qualify};
