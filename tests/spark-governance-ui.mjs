import {chromium} from 'playwright';
import assert from 'node:assert/strict';
import {createServer} from 'node:http';
import {readFileSync} from 'node:fs';
const html=readFileSync('spark.html','utf8');
const server=createServer((req,res)=>{res.writeHead(200,{'content-type':'text/html; charset=utf-8'});res.end(html)});
await new Promise(resolve=>server.listen(0,'127.0.0.1',resolve));
let browser;
try{
 browser=await chromium.launch({headless:true});
 const page=await browser.newPage({viewport:{width:1400,height:1100}});
 await page.goto('http://127.0.0.1:'+server.address().port,{waitUntil:'load'});
 await page.locator('[data-review="advance"][data-id="101"]').click();
 assert.match(await page.locator('#toast').textContent(),/HOLD/);
 await page.locator('#reviewerRef').fill('HUMAN-REVIEW-TEST-01');
 await page.locator('#humanReviewConfirm').check();
 await page.locator('[data-review="advance"][data-id="101"]').click();
 assert.equal(await page.locator('#reviewCount').textContent(),'1 receipts');
 assert.equal(await page.locator('[data-review="advance"][data-id="101"]').isDisabled(),true);
 await page.locator('[data-review="return"][data-id="103"]').click();
 assert.equal(await page.locator('#reviewCount').textContent(),'2 receipts');
 await page.locator('#verifyReviewChain').click();
 assert.match(await page.locator('#reviewVerifyOut').textContent(),/^PASS/);
 const ledger=await page.locator('#reviewLedger').textContent();
 assert.match(ledger,/ADVANCE_TO_NEXT_HUMAN_REVIEW/);
 assert.match(ledger,/RETURN_FOR_CORRECTION/);
 assert.match(ledger,/Settlement authorized: NO/);
 console.log('SPARK-003 browser governance contract: PASS');
}finally{if(browser)await browser.close();await new Promise(resolve=>server.close(resolve))}
