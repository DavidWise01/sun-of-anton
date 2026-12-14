import {readFileSync} from 'node:fs';
import assert from 'node:assert/strict';

const spark=readFileSync('spark.html','utf8');
const rust=readFileSync('src/spark_bridge.rs','utf8');
const lib=readFileSync('src/lib.rs','utf8');
const root=readFileSync('index.html','utf8');
const workflow=readFileSync('.github/workflows/qualification.yml','utf8');

assert(spark.includes('SPARK/BRIDGE/2'));
assert(spark.includes('SPARK/PROPOSAL/2'));
assert(spark.includes('sparkLoadObservation'));
assert(spark.includes('sparkBuildProposal'));
assert(spark.includes('native_engine_invoked:false'));
assert(spark.includes('settlement_executed:false'));
assert(spark.includes('Read-only UEP snapshot'));
assert(spark.includes('Common-pool proposal request'));
assert(spark.includes('src/spark_bridge.rs'));
assert(root.includes('href="spark.html"'));

assert(rust.includes('pub struct SystemObservation'));
assert(rust.includes('pub enum ProposalRequest'));
assert(rust.includes('pub enum ProposalDraft'));
assert(rust.includes('pub fn observe_system()'));
assert(rust.includes('pub fn prepare_proposal('));
assert(rust.includes('settlement_executed: false'));
assert(rust.includes('proposal_path_fails_closed_when_human_approval_is_absent'));
assert(lib.includes('pub mod spark_bridge;'));

assert(workflow.includes('node tests/spark_bridge.mjs'));
assert(workflow.includes('node tests/spark-ui.mjs'));
assert(workflow.includes('cp "$page" _site/'));
for (const page of ['spark.html','hegemon-ubi-002.html','hegemon-ubi-003.html','hegemon-ubi-004.html','hegemon-ubi-005.html','spore-020.html']) {
  assert(workflow.includes(page), 'Pages artifact must include '+page);
}
console.log('SPARK-002 static contract: PASS');
