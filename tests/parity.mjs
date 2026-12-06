import {readFileSync} from 'node:fs';
import {webcrypto} from 'node:crypto';
import assert from 'node:assert/strict';
// Execute the actual browser hash and elemental functions, not a duplicate algorithm.
const html=readFileSync('index.html','utf8');
const start=html.indexOf('const hex=b=>'),end=html.indexOf('\nfunction show()',start);
assert(start>=0&&end>start);
const {triad,decodeSnapshot,hash,hex,toroidalCell,toroidalDigits,toroidalNeighbors,toroidalWind,windingPath,windingLabels,windingIntersection,triadicIntersection,calvinEquilibrium,calvinRegulate,calvinPressure,calvinPulse,trajectoryNew,trajectoryPulse,trajectorySnapshot,trajectoryRestore,trajectoryCommitment,trajectoryRestoreChecked,trajectoryInherit,originId,originLabels,registryRetain,registryInventory,collectiveCommitment,verifyInventory,ternaryTree,ternaryNodes,ternaryProof,verifyOriginProof,refreshOrigin,successionReceipt,verifySuccession,ledgerNew,ledgerAppend,ledgerSnapshot,ledgerRestore,ledgerInherit,prepareUnified,encodeUnified,decodeUnified}=new Function('crypto','enc','MAX',html.slice(start,end)+'\nreturn {triad,decodeSnapshot,hash,hex,toroidalCell,toroidalDigits,toroidalNeighbors,toroidalWind,windingPath,windingLabels,windingIntersection,triadicIntersection,calvinEquilibrium,calvinRegulate,calvinPressure,calvinPulse,trajectoryNew,trajectoryPulse,trajectorySnapshot,trajectoryRestore,trajectoryCommitment,trajectoryRestoreChecked,trajectoryInherit,originId,originLabels,registryRetain,registryInventory,collectiveCommitment,verifyInventory,ternaryTree,ternaryNodes,ternaryProof,verifyOriginProof,refreshOrigin,successionReceipt,verifySuccession,ledgerNew,ledgerAppend,ledgerSnapshot,ledgerRestore,ledgerInherit,prepareUnified,encodeUnified,decodeUnified};')(webcrypto,new TextEncoder(),1024);
for(let n=0;n<729;n++){const a=toroidalCell(n);assert.equal(a[0]+13+27*(a[1]+13),n);assert.deepEqual(toroidalCell(728-n),a.map(x=>x===0?0:-x));let k=n;const d=[];for(let i=0;i<6;i++){d.push(k%3);k=Math.floor(k/3)}assert.deepEqual([...toroidalDigits(a)],d);}console.log('PASS: 729 toroidal cell mappings');
for(let n=0;n<729;n++){const a=toroidalCell(n),x=n%27,y=Math.floor(n/27),ns=toroidalNeighbors(a),expected=[(x+1)%27+27*y,(x+26)%27+27*y,x+27*((y+1)%27),x+27*((y+26)%27)];for(let i=0;i<4;i++){assert.deepEqual(ns[i],toroidalCell(expected[i]));assert.deepEqual(toroidalNeighbors(ns[i])[i^1],a);assert.deepEqual(toroidalNeighbors(toroidalCell(728-n))[i^1],toroidalCell(728-expected[i]));}}assert.throws(()=>toroidalNeighbors([14,0]));console.log('PASS: 2916 directional neighbors, reverse and complement parity');
for(let n=0;n<729;n++){const a=toroidalCell(n);for(const e of [-1,0,1]){const p=windingPath(a,e),q=windingPath(toroidalCell(728-n),e),seen=new Set(),w=x=>((x+13)%27+27)%27-13;for(let k=0;k<27;k++){const id=p[k][0]+13+27*(p[k][1]+13);assert(!seen.has(id));seen.add(id);assert.deepEqual(toroidalWind(p[k],e),p[(k+1)%27]);assert.deepEqual(p[k],[w(a[0]+k),w(a[1]+k*e)]);assert.deepEqual(q[(27-k)%27],p[k].map(x=>x===0?0:-x));}}}assert.throws(()=>windingPath([14,0],-1));assert.throws(()=>windingPath([0,0],2));console.log('PASS: 59049 winding samples; uniqueness, closure, formula and complement checks');
let accepted=0;
for(let h=-13;h<=13;h++)for(let o=-13;o<=13;o++)for(let n=-13;n<=13;n++){const a=triadicIntersection([h,o,n]);assert.equal(a!==null,(h+n-2*o)%27===0);if(a){accepted++;assert.deepEqual(windingLabels(a),[h,o,n]);assert.deepEqual(triadicIntersection([-h,-o,-n]),a.map(v=>v===0?0:-v));}}
assert.equal(accepted,729);
for(let h=-13;h<=13;h++)for(let n=-13;n<=13;n++){const a=windingIntersection(h,n),l=windingLabels(a);assert.equal(l[0],h);assert.equal(l[2],n);const p=windingPath([0,h],-1),q=windingPath([0,l[1]],0),r=windingPath([0,n],1);for(const [x,y] of [[p,q],[p,r],[q,r]]){assert.equal(x.filter(c=>y.some(d=>c[0]===d[0]&&c[1]===d[1])).length,1);assert(x.some(c=>c[0]===a[0]&&c[1]===a[1])&&y.some(c=>c[0]===a[0]&&c[1]===a[1]));}}
assert.deepEqual(triadicIntersection([0,0,0]),[0,0]);assert.equal(triadicIntersection([0,14,0]),null);
console.log('PASS: 19683 triadic candidates, 729 accepted; pairwise intersections');
for(let h=-13;h<=13;h++)for(let n=-13;n<=13;n++){const o=calvinEquilibrium(h,n);assert.equal((h+n-2*o)%27===0,true);assert.equal(calvinEquilibrium(-h,-n),o===0?0:-o);for(let initial=-13;initial<=13;initial++){const b=calvinRegulate([h,initial,n]);assert.deepEqual(b,[h,o,n]);assert.deepEqual(calvinRegulate(b),b);assert(triadicIntersection(b)!==null);}}
assert.equal(calvinRegulate([0,14,0]),null);assert.throws(()=>calvinEquilibrium(-14,0));console.log('PASS: 729 equilibrium pairs and 19683 regulatory states');
const pressureHistogram=Array(27).fill(0);let pressureSigned=0,pressureAbs=0,pressureSquared=0;
for(let h=-13;h<=13;h++)for(let o=-13;o<=13;o++)for(let n=-13;n<=13;n++){
const a=[h,o,n],d=calvinPressure(a),b=calvinRegulate(a);pressureHistogram[d+13]++;pressureSigned+=d;pressureAbs+=Math.abs(d);pressureSquared+=d*d;
assert.equal(calvinPressure([-h,-o,-n]),d===0?0:-d);
assert.deepEqual(b,[h,((o+d+13)%27+27)%27-13,n]);
assert.equal(d===0,triadicIntersection(a)!==null);assert.equal(calvinPressure(b),0);
}
assert.deepEqual(pressureHistogram,Array(27).fill(729));assert.equal(pressureSigned,0);assert.equal(pressureAbs,132678);assert.equal(pressureSquared,1194102);assert.equal(calvinPressure([0,14,0]),null);
console.log('PASS: 19683 signed pressure states and exact distribution');
let pulseTransitions=0;const pulseHistogram=Array(14).fill(0);
for(let h=-13;h<=13;h++)for(let o=-13;o<=13;o++)for(let n=-13;n<=13;n++){
 const initial=[h,o,n];let a=initial;const length=Math.abs(calvinPressure(a));pulseHistogram[length]++;
 for(let k=0;k<length;k++){const d=calvinPressure(a),b=calvinPulse(a);assert.equal(calvinPressure(b),d-Math.sign(d));assert.deepEqual([b[0],b[2]],[h,n]);assert.deepEqual(calvinPulse(a.map(v=>v===0?0:-v)),b.map(v=>v===0?0:-v));a=b;pulseTransitions++;}
 assert.deepEqual(a,calvinRegulate(initial));assert.deepEqual(calvinPulse(a),a);
}
assert.equal(pulseTransitions,132678);assert.deepEqual(pulseHistogram,[729,...Array(13).fill(1458)]);assert.equal(calvinPulse([0,14,0]),null);
console.log('PASS: 19683 homeostatic states and 132678 signed transitions');
let trajectoryPrefixes=0;
for(let h=-13;h<=13;h++)for(let o=-13;o<=13;o++)for(let n=-13;n<=13;n++){const t=trajectoryNew([h,o,n]);while(true){const b=trajectorySnapshot(t);assert.deepEqual(trajectoryRestore(b),t);trajectoryPrefixes++;if(!trajectoryPulse(t))break;}}
assert.equal(trajectoryPrefixes,152361);
const maximal=trajectoryNew([-13,13,13]);while(trajectoryPulse(maximal)){}const trajectoryBytes=trajectorySnapshot(maximal),trajectoryHash=await trajectoryCommitment(maximal);assert.equal(trajectoryBytes.length,90);assert.deepEqual(await trajectoryRestoreChecked(trajectoryBytes,trajectoryHash),maximal);
for(let i=0;i<90;i++){assert.equal(trajectoryRestore(trajectoryBytes.slice(0,i)),null);for(let bit=0;bit<8;bit++){const bad=trajectoryBytes.slice();bad[i]^=1<<bit;assert.equal(await trajectoryRestoreChecked(bad,trajectoryHash),null);}}
console.log('PASS: 152361 trajectory prefixes and 720 checked bit mutations');
const corpus=readFileSync('native-trajectories.bin');let cursor=0,matched=0;
for(let h=-13;h<=13;h++)for(let o=-13;o<=13;o++)for(let n=-13;n<=13;n++){
 const t=trajectoryNew([h,o,n]);let old=trajectoryNew([h,o,n]);
 while(true){const b=trajectorySnapshot(t),len=corpus[cursor++];assert.equal(len,b.length);assert.deepEqual(Buffer.from(b),corpus.subarray(cursor,cursor+len));cursor+=len;const expected=corpus.subarray(cursor,cursor+32).toString('hex');cursor+=32;
 assert.equal(await trajectoryCommitment(t),expected);old=await trajectoryInherit(old,b,expected);assert.deepEqual(old,t);matched++;
 const prior=trajectorySnapshot(t),priorHash=expected;if(!trajectoryPulse(t))break;assert.equal(await trajectoryInherit(t,prior,priorHash),null);
 }}
assert.equal(cursor,corpus.length);assert.equal(matched,152361);
assert.equal(await trajectoryInherit(trajectoryNew([0,0,0]),trajectoryBytes,trajectoryHash),null);
console.log('PASS: 152361 native trajectory byte and commitment comparisons; checked prefix succession');
const registry=new Map();let registryBytes=0;
for(let id=0;id<19683;id++){const a=originLabels(id);assert.equal(originId(a),id);const t=trajectoryNew(a),before=trajectorySnapshot(t),beforeHash=await trajectoryCommitment(t);assert(await registryRetain(registry,id,before,beforeHash));while(trajectoryPulse(t)){}const b=trajectorySnapshot(t),commitment=await trajectoryCommitment(t);assert(await registryRetain(registry,id,b,commitment));if(b.length>before.length)assert.equal(await registryRetain(registry,id,before,beforeHash),false);assert.deepEqual(registry.get(id),t);registryBytes+=b.length;}
assert.equal(registry.size,19683);assert.equal(registryBytes,1032264);
for(let id=0;id<19683;id++){assert.equal(originId(registry.get(id).initial),id);assert.equal(calvinPressure(registry.get(id).current),0);}
assert.equal(originLabels(19683),null);assert.equal(await registryRetain(registry,0,trajectoryBytes,trajectoryHash),false);assert.equal(await registryRetain(registry,originId(maximal.initial),trajectoryBytes,'00'.repeat(32)),false);
console.log('PASS: 19683 independent trajectory origins, identity and rollback checks');
const inventory=await registryInventory(registry),collective=await collectiveCommitment(inventory);
assert.equal(inventory.length,669224);assert.deepEqual(Buffer.from(inventory),readFileSync('native-inventory.bin'));assert.equal(collective,readFileSync('native-collective.bin').toString('hex'));assert(await verifyInventory(inventory,collective));
const small=new Map([0,9841,19682].map(id=>[id,trajectoryNew(originLabels(id))]));const smallBytes=await registryInventory(small),smallRoot=await collectiveCommitment(smallBytes);
assert.deepEqual(await registryInventory(new Map([...small].reverse())),smallBytes);
for(let i=0;i<smallBytes.length;i++){assert.equal(await verifyInventory(smallBytes.slice(0,i),smallRoot),false);for(let bit=0;bit<8;bit++){const bad=smallBytes.slice();bad[i]^=1<<bit;assert.equal(await verifyInventory(bad,smallRoot),false);}}
const duplicate=smallBytes.slice();duplicate.set(smallBytes.slice(2,4),36);assert.equal(await verifyInventory(duplicate,await collectiveCommitment(duplicate)),false);
const changed=trajectoryNew([-13,13,13]),changedId=originId(changed.initial);small.set(changedId,changed);const before=await collectiveCommitment(await registryInventory(small));trajectoryPulse(changed);assert.notEqual(await collectiveCommitment(await registryInventory(small)),before);
console.log('PASS: full collective inventory parity, canonical order, 832 bit mutations and 104 truncations');
const tree=await ternaryTree(registry),treeBytes=ternaryNodes(tree);
assert.equal(tree.length,10);for(let level=0;level<=9;level++)assert.equal(tree[level].length,3**(9-level));
assert.equal(treeBytes.length,944768);assert.deepEqual(Buffer.from(treeBytes),readFileSync('native-tree.bin'));assert.deepEqual(Buffer.from(tree[9][0]),readFileSync('native-tree-root.bin'));
const emptyTree=await ternaryTree(new Map()),singleTree=await ternaryTree(new Map([[9841,trajectoryNew([0,0,0])]]));
assert.notEqual(hex(emptyTree[0][0]),hex(emptyTree[0][1]));for(let level=0;level<=9;level++){let changed=0;for(let i=0;i<emptyTree[level].length;i++)if(hex(emptyTree[level][i])!==hex(singleTree[level][i]))changed++;assert.equal(changed,1)}
console.log('PASS: 29524 ternary node comparisons, root parity and single-path change');
let proofCases=0;
for(let id=0;id<19683;id++){const p=ternaryProof(tree,id),value=Uint8Array.from((await trajectoryCommitment(registry.get(id))).match(/../g),v=>parseInt(v,16));assert.equal(p.length,576);assert(await verifyOriginProof(id,value,p,tree[9][0]));assert.equal(await verifyOriginProof(id,null,p,tree[9][0]),false);proofCases++;}
assert.equal(proofCases,19683);assert.equal(ternaryProof(tree,19683),null);
const absent=ternaryProof(emptyTree,9841),absentRoot=emptyTree[9][0];assert(await verifyOriginProof(9841,null,absent,absentRoot));assert.equal(await verifyOriginProof(9840,null,absent,absentRoot),false);assert.equal(await verifyOriginProof(9841,new Uint8Array(32),absent,absentRoot),false);
for(let i=0;i<576;i++){assert.equal(await verifyOriginProof(9841,null,absent.slice(0,i),absentRoot),false);for(let bit=0;bit<8;bit++){const bad=absent.slice();bad[i]^=1<<bit;assert.equal(await verifyOriginProof(9841,null,bad,absentRoot),false);}}
console.log('PASS: 19683 origin inclusion proofs, false absence rejection, 4608 bit mutations and 576 truncations');
const incrementalRegistry=new Map(),incrementalTree=emptyTree.map(level=>level.slice());let incrementalWrites=0;
for(let id=0;id<19683;id++){const t=trajectoryNew(originLabels(id));incrementalRegistry.set(id,t);const changed=await refreshOrigin(incrementalTree,incrementalRegistry,id);assert.equal(changed,10);incrementalWrites+=changed;assert.equal(await refreshOrigin(incrementalTree,incrementalRegistry,id),0);const value=Uint8Array.from((await trajectoryCommitment(t)).match(/../g),v=>parseInt(v,16));assert(await verifyOriginProof(id,value,ternaryProof(incrementalTree,id),incrementalTree[9][0]));}
assert.equal(incrementalWrites,196830);assert.deepEqual(ternaryNodes(incrementalTree),ternaryNodes(await ternaryTree(incrementalRegistry)));
const unchangedRoot=hex(incrementalTree[9][0]);assert.equal(await refreshOrigin(incrementalTree,incrementalRegistry,19683),null);assert.equal(hex(incrementalTree[9][0]),unchangedRoot);
const pulseId=originId([-13,13,13]),pulseOrigin=incrementalRegistry.get(pulseId);
for(let k=0;k<13;k++){const before=ternaryNodes(incrementalTree);assert(trajectoryPulse(pulseOrigin));assert.equal(await refreshOrigin(incrementalTree,incrementalRegistry,pulseId),10);const after=ternaryNodes(incrementalTree);let changes=0;for(let i=0;i<after.length;i+=32)if(hex(before.subarray(i,i+32))!==hex(after.subarray(i,i+32)))changes++;assert.equal(changes,10);assert.deepEqual(after,ternaryNodes(await ternaryTree(incrementalRegistry)));}
console.log('PASS: 19683 localized admissions, no-op refreshes, 196830 path writes and 13 pulse locality cases');
const successionRegistry=new Map(),successionTree=emptyTree.map(level=>level.slice()),successionOrigin=trajectoryNew([-13,13,13]),successionId=originId(successionOrigin.initial);
let successionPrior=successionTree[9][0],successionProof=ternaryProof(successionTree,successionId);
successionRegistry.set(successionId,successionOrigin);await refreshOrigin(successionTree,successionRegistry,successionId);
let successionNext=successionTree[9][0];const receipt=await successionReceipt(successionId,null,successionOrigin,successionProof,successionPrior,successionNext);
assert.equal(receipt.length,715);assert(await verifySuccession(receipt,null,successionOrigin,successionPrior,successionNext));
for(let i=0;i<receipt.length;i++){assert.equal(await verifySuccession(receipt.slice(0,i),null,successionOrigin,successionPrior,successionNext),false);for(let bit=0;bit<8;bit++){const bad=receipt.slice();bad[i]^=1<<bit;assert.equal(await verifySuccession(bad,null,successionOrigin,successionPrior,successionNext),false);}}
for(let k=0;k<13;k++){const old=trajectoryRestore(trajectorySnapshot(successionOrigin));successionPrior=successionTree[9][0];successionProof=ternaryProof(successionTree,successionId);assert(trajectoryPulse(successionOrigin));await refreshOrigin(successionTree,successionRegistry,successionId);successionNext=successionTree[9][0];const r=await successionReceipt(successionId,old,successionOrigin,successionProof,successionPrior,successionNext);assert(await verifySuccession(r,old,successionOrigin,successionPrior,successionNext));assert.equal(await successionReceipt(successionId,successionOrigin,old,successionProof,successionNext,successionPrior),null);assert.equal(await successionReceipt(successionId,successionOrigin,successionOrigin,successionProof,successionNext,successionNext),null);}
console.log('PASS: admission and 13 pulse succession receipts, 5720 mutations and 715 truncations');
const ledgerRegistry=new Map(),ledgerTree=emptyTree.map(level=>level.slice()),ledger=await ledgerNew(ledgerTree[9][0]);
for(let id=0;id<=1024;id++){const t=trajectoryNew(originLabels(id)),prior=ledgerTree[9][0],p=ternaryProof(ledgerTree,id);ledgerRegistry.set(id,t);await refreshOrigin(ledgerTree,ledgerRegistry,id);const r=await successionReceipt(id,null,t,p,prior,ledgerTree[9][0]);if(id===1024){const before=ledgerSnapshot(ledger);assert.equal(await ledgerAppend(ledger,r,null,t),false);assert.deepEqual(ledgerSnapshot(ledger),before);}else{assert(await ledgerAppend(ledger,r,null,t));assert.equal(await ledgerAppend(ledger,r,null,t),false);}}
assert.equal(ledger.records.length,1024);const ledgerBytes=ledgerSnapshot(ledger),ledgerHead=hex(ledger.head),restoredLedger=await ledgerRestore(ledgerBytes,ledgerHead);assert(restoredLedger);assert.deepEqual(ledgerSnapshot(restoredLedger),ledgerBytes);assert.deepEqual(restoredLedger.root,ledger.root);assert.equal(await ledgerRestore(ledgerBytes,'00'.repeat(32)),null);assert.equal(await ledgerRestore(ledgerBytes.slice(0,-1),ledgerHead),null);
console.log('PASS: 1024 succession ledger admissions, replay, duplicate and capacity rejection');
const restorationLedger=await ledgerNew(ledger.initial),restorationHistory=[{b:ledgerSnapshot(restorationLedger),head:hex(restorationLedger.head)}];
for(let i=0;i<14;i++){const record=ledger.records[i],r=record.slice(0,715),next=trajectoryRestore(record.slice(717));assert(await ledgerAppend(restorationLedger,r,null,next));restorationHistory.push({b:ledgerSnapshot(restorationLedger),head:hex(restorationLedger.head)});}
let retained=await ledgerNew(ledger.initial);for(const item of restorationHistory){retained=await ledgerInherit(retained,item.b,item.head);assert(retained);assert.deepEqual(ledgerSnapshot(retained),item.b);}
const retainedBytes=ledgerSnapshot(retained);for(const item of restorationHistory.slice(0,-1)){assert.equal(await ledgerInherit(retained,item.b,item.head),null);assert.deepEqual(ledgerSnapshot(retained),retainedBytes);}
const alien=await ledgerNew(new Uint8Array(32).fill(7));assert.equal(await ledgerInherit(retained,ledgerSnapshot(alien),hex(alien.head)),null);assert.equal(await ledgerInherit(retained,retainedBytes,'00'.repeat(32)),null);
console.log('PASS: checked ledger prefix inheritance, 14 rollback cases and foreign anchor rejection');
let unifiedRecords=new Map(),unifiedLedger=await ledgerNew(emptyTree[9][0]),unifiedOrigin=trajectoryNew([-13,13,13]);
for(let i=0;i<14;i++){const before=await encodeUnified(unifiedRecords,unifiedLedger),prepared=await prepareUnified(unifiedRecords,unifiedLedger,trajectoryRestore(trajectorySnapshot(unifiedOrigin)));assert(prepared);assert.equal(await encodeUnified(unifiedRecords,unifiedLedger),before);const encoded=await encodeUnified(prepared.records,prepared.ledger),decoded=await decodeUnified(encoded);assert.equal(await encodeUnified(decoded.records,decoded.ledger),encoded);assert.equal(await prepareUnified(unifiedRecords,prepared.ledger,unifiedOrigin),null);unifiedRecords=decoded.records;unifiedLedger=decoded.ledger;assert.equal(await prepareUnified(unifiedRecords,unifiedLedger,unifiedOrigin),null);trajectoryPulse(unifiedOrigin);}
assert.equal(unifiedLedger.records.length,14);const unifiedRaw=await encodeUnified(unifiedRecords,unifiedLedger),broken=JSON.parse(unifiedRaw);broken.entries=[];await assert.rejects(decodeUnified(JSON.stringify(broken)));broken.entries=JSON.parse(unifiedRaw).entries;broken.head='00'.repeat(32);await assert.rejects(decodeUnified(JSON.stringify(broken)));
console.log('PASS: 14 immutable unified preparations, exact envelope replay, stale and unchanged rejection');
const native=readFileSync('native-snapshot.bin');
assert.equal(native.length,98316);assert.equal(native.subarray(0,8).toString(),'ANTON003');assert.equal(native.readUInt32BE(8),1024);
let prior=new Uint8Array(32);
for(let n=0;n<1024;n++){const t=await triad(n,prior);for(let j=0;j<3;j++)assert.equal(t.row[j],native.subarray(12+n*96+j*32,12+n*96+(j+1)*32).toString('hex'));prior=t.head;}
console.log('PASS: 3072 elemental digest comparisons, Rust / browser JavaScript under Node WebCrypto');

const expected=hex(await hash('ANTON/CHECKPOINT/1',native));
const restored=await decodeSnapshot(native,expected);
assert.equal(restored.rows.length,1024);assert.equal(hex(restored.head),hex(prior));
const prefix=Buffer.from(native.subarray(0,12+96*729));prefix.writeUInt32BE(729,8);
const partial=await decodeSnapshot(prefix,hex(await hash('ANTON/CHECKPOINT/1',prefix)));
const continued=await triad(729,partial.head);
for(let j=0;j<3;j++)assert.equal(continued.row[j],native.subarray(12+729*96+j*32,12+729*96+(j+1)*32).toString('hex'));
await assert.rejects(decodeSnapshot(native,'00'.repeat(32)));
const damaged=Buffer.from(native);damaged[12]^=1;
await assert.rejects(decodeSnapshot(damaged,hex(await hash('ANTON/CHECKPOINT/1',damaged))));
console.log('PASS: canonical import, 729-cycle prefix continuation, wrong checkpoint and corrupted ancestry rejection');

for(let n=0;n<=1024;n++){
  const p=Buffer.from(native.subarray(0,12+96*n));p.writeUInt32BE(n,8);
  const r=await decodeSnapshot(p,hex(await hash('ANTON/CHECKPOINT/1',p)));
  assert.equal(r.rows.length,n);
  if(n<1024){const t=await triad(n,r.head);for(let j=0;j<3;j++)assert.equal(t.row[j],native.subarray(12+n*96+j*32,12+n*96+(j+1)*32).toString('hex'));}
  else await assert.rejects(triad(n,r.head));
}
console.log('PASS: 1025 historical boundaries, 3072 next-element comparisons, capacity rejection');
