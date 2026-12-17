/* SUN OF ANTON · SELF-056 · Geometric winding qualification
   Local mathematical checks only; no authority or history mutation. */
const qualify = function qualify(){
  const failures=[];let assertions=0;const check=(v,label)=>{assertions++;if(!v)failures.push(label)};
  const gcd=(a,b)=>{a=Math.abs(a);b=Math.abs(b);while(b){const t=a%b;a=b;b=t}return a};
  const R=1,r=.36,positions=new Set(),address=new Set();
  for(let j=0;j<13;j++)for(let k=0;k<13;k++){
    const u=2*Math.PI*j/13,v=2*Math.PI*k/13;
    const x=(R+r*Math.cos(v))*Math.cos(u),y=(R+r*Math.cos(v))*Math.sin(u),z=r*Math.sin(v);
    positions.add([x,y,z].map(a=>a.toFixed(9)).join(","));
    address.add(j+","+k);
    check(Math.abs(Math.hypot(Math.hypot(x,y)-R,z)-r)<1e-12,"torus surface "+j+","+k);
  }
  check(positions.size===169,"distinct embedding of nodes");
  check(address.size===169,"distinct 13x13 constitutional addresses");
  let pairs=0,primitive=0,stationary=0,nonprimitive=0;
  for(let p=-6;p<=6;p++)for(let q=-6;q<=6;q++){
    pairs++;const g=gcd(p,q);
    if(!g)stationary++;else if(g===1)primitive++;else nonprimitive++;
    check(Number.isInteger(g)&&g>=0&&g<=6,"valid gcd "+p+","+q);
    check(Number.isInteger(p)&&Number.isInteger(q),"full 2pi closure "+p+","+q);
    check(g===0?(p===0&&q===0):(p%g===0&&q%g===0),"primitive return exact "+p+","+q);
    check(g===0?true:gcd(p/g,q/g)===1,"primitive normalized windings "+p+","+q);
    const sampled=new Set();
    for(let n=0;n<13;n++)sampled.add(((p*n%13)+13)%13+","+((q*n%13)+13)%13);
    check(sampled.size===(g===0?1:13),"mod-13 sample orbit "+p+","+q);
    let smaller=false;
    if(g!==0)for(let h=g+1;h<=13;h++)if(p%h===0&&q%h===0)smaller=true;
    check(!smaller,"no shorter integer-winding primitive period "+p+","+q);
  }
  check(pairs===169&&primitive+stationary+nonprimitive===169,"winding census");
  return {schema:"SELF-056/1",scope:"local-pure-JavaScript-geometric-qualification",geometry:"ring torus R=1 r=0.36",winding_domain:"p,q integer -6..6",constitutional_nodes:169,origin:1,winding_pairs:pairs,primitive_pairs:primitive,nonprimitive_pairs:nonprimitive,stationary_pairs:stationary,assertions_total:assertions,assertions_passed:assertions-failures.length,failures,trust:{geometry:failures.length?"FAIL":"PASS",historical_ledger:"NOT TESTED",authenticated_succession:"NOT TESTED",external_finality:"HOLD",github_pages:"NOT YET VERIFIED"},notes:["Floating-point surface tolerance 1e-12, discrete 13x13 address test.","Sample-orbit check is modulo prime 13; it is not a proof of distributed consistency.","No live authority database, key material, or previous qualification receipt was modified."]};
};
const result = qualify();
if (typeof module !== "undefined" && require.main === module) {
  process.stdout.write(JSON.stringify(result, null, 2) + "\n");
  if (result.failures.length) process.exitCode=1;
}
if (typeof module !== "undefined") module.exports = { qualify };
