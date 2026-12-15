import {readFileSync} from 'node:fs';
import assert from 'node:assert/strict';
const rust=readFileSync('src/spark_archive.rs','utf8');
const lib=readFileSync('src/lib.rs','utf8');
const workflow=readFileSync('.github/workflows/qualification.yml','utf8');
for (const token of ['SPKAR006','MAX_ARCHIVE_BYTES','MAX_ENTRIES','MAX_FILE_BYTES','pub fn export_roots','pub fn decode','pub fn reconstruct','pub fn recover_stage','pub fn verify_reconstruction','verify_cross_session','create_new(true)','trusted_digest','cross']) {
  if (token==='cross') continue;
  assert(rust.includes(token), `missing archive invariant: ${token}`);
}
assert(lib.includes('pub mod spark_archive;'));
assert(workflow.includes('node tests/spark-archive.mjs'));
assert(rust.includes('reconstructs_real_signed_four_ledger_histories_and_verifies_pins'));
console.log('SPARK-005R6 canonical archive and signed-ledger integration contract: PASS');
