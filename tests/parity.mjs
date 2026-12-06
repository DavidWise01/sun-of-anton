import {readFileSync} from 'node:fs';
import {webcrypto} from 'node:crypto';
import assert from 'node:assert/strict';
// Execute the actual browser hash and elemental functions, not a duplicate algorithm.
const html=readFileSync('index.html','utf8');
const start=html.indexOf('const hex=b=>'),end=html.indexOf('\nfunction show()',start);
assert(start>=0&&end>start);
const triad=new Function('crypto','enc','MAX',html.slice(start,end)+'\nreturn triad;')(webcrypto,new TextEncoder(),1024);
const native=readFileSync('native-snapshot.bin');
assert.equal(native.length,98316);assert.equal(native.subarray(0,8).toString(),'ANTON003');assert.equal(native.readUInt32BE(8),1024);
let prior=new Uint8Array(32);
for(let n=0;n<1024;n++){const t=await triad(n,prior);for(let j=0;j<3;j++)assert.equal(t.row[j],native.subarray(12+n*96+j*32,12+n*96+(j+1)*32).toString('hex'));prior=t.head;}
console.log('PASS: 3072 elemental digest comparisons, Rust / browser JavaScript under Node WebCrypto');
