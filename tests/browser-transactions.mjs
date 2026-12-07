import {chromium} from 'playwright';
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {createServer} from 'node:http';
const html=readFileSync('index.html','utf8');
const start=html.indexOf('const hex=b=>'),end=html.indexOf('\nfunction show()',start);
const storageStart=html.indexOf('function openUnified()'),storageEnd=html.indexOf('let unifiedBusy=',storageStart);
assert(start>=0&&end>start&&storageStart>=0&&storageEnd>storageStart);
const source="const enc=new TextEncoder(),MAX=1024;\n"+html.slice(start,end)+html.slice(storageStart,storageEnd)+"\nObject.assign(globalThis,{openUnified,readUnified,commitUnified,prepareUnified,encodeUnified,decodeUnified,ternaryTree,ledgerNew,trajectoryNew,trajectoryPulse,trajectorySnapshot,trajectoryRestore,hex,observeAdmission,intentBytes,encodeIntent,decodeIntent,readIntent,retainIntent});";
const server=createServer((req,res)=>{res.setHeader('Content-Type','text/html');res.end('<!doctype html><title>TOROID-019 qualification</title>')});
await new Promise(r=>server.listen(0,'127.0.0.1',r));
let browser;
try{
 browser=await chromium.launch({headless:true});const context=await browser.newContext(),url='http://127.0.0.1:'+server.address().port;
 const a=await context.newPage(),b=await context.newPage();
 for(const page of [a,b]){await page.goto(url);await page.addScriptTag({content:source});}
 const prepared=await a.evaluate(async()=>{const records=new Map(),tree=await ternaryTree(records),ledger=await ledgerNew(tree[9][0]),t=trajectoryNew([-13,13,13]);const p=await prepareUnified(records,ledger,t);const first=await encodeUnified(p.records,p.ledger);const next=trajectoryRestore(trajectorySnapshot(t));trajectoryPulse(next);const q=await prepareUnified(p.records,p.ledger,next);const second=await encodeUnified(q.records,q.ledger);const alternative=await prepareUnified(p.records,p.ledger,trajectoryNew([0,0,0]));return {first,second,alternative:await encodeUnified(alternative.records,alternative.ledger)}});
 const initial=await a.evaluate(async raw=>{const db=await openUnified();try{await commitUnified(db,undefined,raw);return await readUnified(db)}finally{db.close()}},prepared.first);assert.equal(initial,prepared.first);
 const aborted=await a.evaluate(async raw=>{const db=await openUnified();try{await new Promise((resolve,reject)=>{const tx=db.transaction('state','readwrite'),q=tx.objectStore('state').put(raw,'current');q.onsuccess=()=>tx.abort();tx.onabort=resolve;tx.oncomplete=()=>reject(Error('abort unexpectedly committed'));tx.onerror=()=>reject(tx.error)});return await readUnified(db)}finally{db.close()}},prepared.second);assert.equal(aborted,prepared.first);
 const compete=(page,next)=>page.evaluate(async ({prior,next})=>{const db=await openUnified();try{await commitUnified(db,prior,next);return 'committed'}catch(e){return e.message}finally{db.close()}},{prior:prepared.first,next});
 const outcomes=await Promise.all([compete(a,prepared.second),compete(b,prepared.alternative)]);assert.equal(outcomes.filter(x=>x==='committed').length,1);assert.equal(outcomes.filter(x=>x==='stale transactional state').length,1);
 const winner=outcomes[0]==='committed'?prepared.second:prepared.alternative;
 await a.reload();await a.addScriptTag({content:source});
 const restored=await a.evaluate(async()=>{const db=await openUnified();try{const raw=await readUnified(db),s=await decodeUnified(raw);return {raw,count:s.ledger.records.length,canonical:await encodeUnified(s.records,s.ledger)}}finally{db.close()}});assert.equal(restored.raw,winner);assert.equal(restored.canonical,winner);assert.equal(restored.count,2);
 const stale=await compete(b,prepared.first);assert.equal(stale,'stale transactional state');
 const final=await b.evaluate(async()=>{const db=await openUnified();try{return await readUnified(db)}finally{db.close()}});assert.equal(final,winner);
 const observed=await b.evaluate(async ({first,second,alternative,winner})=>{const db=await openUnified();try{const prior=(await decodeUnified(first)).ledger,prepared=(await decodeUnified(second)).ledger,actual=(await decodeUnified(await readUnified(db))).ledger,other=(await decodeUnified(alternative)).ledger;return [observeAdmission(prior,prepared,prior),observeAdmission(prior,prepared,prepared),observeAdmission(prior,prepared,other),observeAdmission(prior,prepared,actual),await readUnified(db)===winner]}finally{db.close()}},{...prepared,winner});assert.deepEqual(observed,['Predecessor','Successor','Conflict',winner===prepared.second?'Successor':'Conflict',true]);
 // Commit a further valid successor, close the originating page before any UI acknowledgment,
 // then independently reacquire the committed bytes from a fresh same-origin page.
 const third=await b.evaluate(async raw=>{const state=await decodeUnified(raw),t=trajectoryNew([1,1,1]),p=await prepareUnified(state.records,state.ledger,t);return await encodeUnified(p.records,p.ledger)},winner);
 await b.evaluate(async ({winner,third})=>{const db=await openUnified();try{await commitUnified(db,winner,third)}finally{db.close()}},{winner,third});
 await b.close();const c=await context.newPage();await c.goto(url);await c.addScriptTag({content:source});
 const recovery=await c.evaluate(async ({first,winner,third})=>{const db=await openUnified();try{const raw=await readUnified(db),prior=(await decodeUnified(first)).ledger,prepared=(await decodeUnified(winner)).ledger,actual=(await decodeUnified(raw)).ledger;return {classification:observeAdmission(prior,prepared,actual),exact:raw===third,unchanged:await readUnified(db)===raw}}finally{db.close()}},{first:prepared.first,winner,third});assert.deepEqual(recovery,{classification:'Extended',exact:true,unchanged:true});
 const fourth=await c.evaluate(async raw=>{const state=await decodeUnified(raw),p=await prepareUnified(state.records,state.ledger,trajectoryNew([2,2,2]));return {next:await encodeUnified(p.records,p.ledger),intent:await encodeIntent(state.ledger,p.ledger)}},third);
 const intentResult=await c.evaluate(async ({third,fourth})=>{const db=await openUnified();try{await retainIntent(db,third,fourth.intent);const raw=await readIntent(db),i=await decodeIntent(raw),state=await decodeUnified(await readUnified(db));let duplicate=false;try{await retainIntent(db,third,fourth.intent)}catch(e){duplicate=true}return {exact:raw===fourth.intent,classification:observeAdmission(i.prior,i.prepared,state.ledger),duplicate}}finally{db.close()}},{third,fourth});assert.deepEqual(intentResult,{exact:true,classification:'Predecessor',duplicate:true});
 await c.reload();await c.addScriptTag({content:source});
 const recoveredIntent=await c.evaluate(async ({third,fourth})=>{const db=await openUnified();try{const raw=await readIntent(db),i=await decodeIntent(raw);if(raw!==fourth.intent)throw Error('intent changed');await commitUnified(db,third,fourth.next);return i.identity}finally{db.close()}},{third,fourth});assert.equal(recoveredIntent.length,64);
 await c.reload();await c.addScriptTag({content:source});
 const intentObserved=await c.evaluate(async ({fourth})=>{const db=await openUnified();try{const raw=await readIntent(db),i=await decodeIntent(raw),state=await decodeUnified(await readUnified(db)),bytes=intentBytes(i.prior,i.prepared);let rejected=false;try{await decodeIntent(raw.replace(i.identity,'00'.repeat(32)))}catch(e){rejected=true}return {classification:observeAdmission(i.prior,i.prepared,state.ledger),exact:raw===fourth.intent,bytes:bytes.length,rejected}}finally{db.close()}},{fourth});assert.deepEqual(intentObserved,{classification:'Successor',exact:true,bytes:138,rejected:true});
 console.log('PASS: persistent intent before commit, duplicate rejection, reload before and after commit, exact identity and corruption rejection');
 console.log('PASS: read-only reconciliation, competing branch, committed successor after page closure and extended prefix');
 console.log('PASS: actual Chromium IndexedDB initial admission, abort after put, competing writers, reload replay, stale rejection, exact readback');
}finally{if(browser)await browser.close();await new Promise(r=>server.close(r));}
