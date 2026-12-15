import {chromium} from 'playwright';
import assert from 'node:assert/strict';
import {createServer} from 'node:http';
import {readFileSync} from 'node:fs';

const html=readFileSync('spark.html','utf8');
const server=createServer((req,res)=>{
  res.writeHead(200,{'content-type':'text/html; charset=utf-8'});
  res.end(html);
});
await new Promise(resolve=>server.listen(0,'127.0.0.1',resolve));
let browser;
try {
  browser=await chromium.launch({headless:true});
  const page=await browser.newPage({viewport:{width:1440,height:1200}});
  await page.goto('http://127.0.0.1:'+server.address().port,{waitUntil:'load'});

  await page.locator('#sparkLoadObservation').click();
  const observation=JSON.parse(await page.locator('#sparkObservationOut').textContent());
  assert.equal(observation.schema,'SPARK/BRIDGE/2');
  assert.equal(observation.status,'READ_ONLY');
  assert.equal(observation.histories,21504);
  assert.equal(observation.policies.length,6);
  assert.equal(observation.utility_sectors.length,9);
  assert.equal(observation.settlement_executed,false);
  assert.equal(observation.policies.filter(p=>p.gates==='PASS').length,3);

  await page.locator('#sparkBuildProposal').click();
  let proposal=JSON.parse(await page.locator('#sparkProposalOut').textContent());
  assert.equal(proposal.status,'HOLD');
  assert.match(proposal.reason,/approval/i);

  await page.locator('#sparkApproval').check();
  await page.locator('#sparkBuildProposal').click();
  proposal=JSON.parse(await page.locator('#sparkProposalOut').textContent());
  assert.equal(proposal.schema,'SPARK/PROPOSAL/2');
  assert.equal(proposal.status,'REQUEST_DRAFT_ONLY');
  assert.equal(proposal.total_sources,proposal.total_uses);
  assert.equal(proposal.opening_pool_balance,1000);
  assert.equal(proposal.utility_surplus_proposed,500);
  assert.equal(proposal.proposed_dividend_distribution,900);
  assert.equal(proposal.protected_reserve,400);
  assert.equal(proposal.closing_pool_balance,600);
  assert.equal(proposal.closing_pool_balance-proposal.protected_reserve,200);
  assert.equal(proposal.closing_pool_balance,proposal.opening_pool_balance+proposal.utility_surplus_proposed-proposal.proposed_dividend_distribution);
  assert.equal(proposal.settlement_executed,false);
  assert.equal(proposal.native_engine_invoked,false);

  await page.locator('#sparkPoolReserve').fill('1500');
  await page.locator('#sparkBuildProposal').click();
  proposal=JSON.parse(await page.locator('#sparkProposalOut').textContent());
  assert.equal(proposal.status,'HOLD');
  assert.match(proposal.reason,/underfunded/i);

  await page.locator('#tourBtn').click();
  for(let i=0;i<5;i++) await page.locator('#tourNext').click();
  assert.equal(await page.locator('#tourStep').textContent(),'6 / 6');

  console.log('SPARK-002 browser contract: PASS');
} finally {
  if(browser) await browser.close();
  await new Promise(resolve=>server.close(resolve));
}
