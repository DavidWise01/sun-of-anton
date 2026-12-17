#!/usr/bin/env python3
"""SELF-050R3: requalify eight inherited quadratic contention cases under
SELF-050R2's 30s monitored global trial deadline and validate 64 receipts.

Scope: synthetic local SQLite/multiprocessing. No authenticated signatures,
independent custody, or physical power-loss durability has been qualified.
"""
import argparse
import collections
import copy
import hashlib
import json
import os
from pathlib import Path
import statistics
import time

from self050r2 import CHECK_NAMES, QualificationError, execute, sha256_file

ROOT = Path(__file__).resolve().parent
EXPECTED = {
 'self048.py':'ef2417d516c62bd15c4ca77fa50a60aeee17e3a82b94e7d9bcc60c54975f7811',
 'self050r1-results.json':'55934fb803cb7d8c94bb3076f217b2da6482cd2d84b4c9581430295d563bf2a4',
 'self050r2.py':'24757c991c5c08a1946b246aff07fe6b14f357bd0793b8d4f638fd7296c188d0',
 'self050r2-results.json':'36f70ad0954e455d009e79cd2a76865cb8ee07dfecef7bf3faa8ffe459c578bc',
}

def write_new(path, value):
    payload = (json.dumps(value, indent=2, sort_keys=True)+'\n').encode('utf-8')
    with open(path, 'xb') as fd:
        fd.write(payload)
        fd.flush()
        os.fsync(fd.fileno())
    return hashlib.sha256(payload).hexdigest()

def validate_rows(rows):
    keys=set()
    if len(rows)!=64:
        raise QualificationError(f'Expected 64 trials, received {len(rows)}')
    for row in rows:
        key=(row['scenario'],row['trial'])
        if key in keys: raise QualificationError('Duplicate scenario/trial')
        keys.add(key)
        if not (1<=row['scenario']<=8 and 1<=row['trial']<=8):
            raise QualificationError('Scenario or repetition out of range')
        if row['contenders']!=169 or row['checks_total']!=12 or row['checks_passed']!=12 or row['failed_checks']:
            raise QualificationError('Trial qualification invalid')
        if row['admitted'] not in (0,1):
            raise QualificationError('Contradictory successors')
        if row['epoch']!=24+row['admitted']:
            raise QualificationError('Epoch inconsistent')
        if (row['tip']=='W24')!=(row['admitted']==0):
            raise QualificationError('Historical tip inconsistent')
        if row['elapsed_s']>=30:
            raise QualificationError('Deadline exhausted')
    if keys != {(i,j) for i in range(1,9) for j in range(1,9)}:
        raise QualificationError('Qualification coverage incomplete')
    return True

def negative_controls(rows):
    tests={}
    variants={}
    v=copy.deepcopy(rows);v.pop();variants['missing_receipt']=v
    v=copy.deepcopy(rows);v.append(copy.deepcopy(v[0]));variants['duplicate_receipt']=v
    v=copy.deepcopy(rows);v[0]['admitted']=2;variants['double_successor']=v
    v=copy.deepcopy(rows);v[0]['epoch']=26;variants['epoch_corruption']=v
    v=copy.deepcopy(rows);v[0]['checks_passed']=11;variants['assertion_corruption']=v
    v=copy.deepcopy(rows);v[0]['elapsed_s']=30.01;variants['deadline_violation']=v
    v=copy.deepcopy(rows);v[0]['tip']='W24' if v[0]['admitted'] else 'C999';variants['tip_corruption']=v
    v=copy.deepcopy(rows);v[0]['scenario']=9;variants['scenario_corruption']=v
    for name, trial_rows in variants.items():
        try: validate_rows(trial_rows)
        except QualificationError: tests[name]='PASS (rejected)'
        else: raise QualificationError(f'Negative control unexpectedly admitted: {name}')
    return tests

def main():
    ap=argparse.ArgumentParser()
    ap.add_argument('--deadline',type=float,default=30.0)
    args=ap.parse_args()
    if args.deadline!=30.0: ap.error('R3 comparable qualification is pinned to a 30-second deadline')
    for filename, expected in EXPECTED.items():
        actual=sha256_file(ROOT/filename)
        if actual!=expected:
            raise QualificationError(f'Inherited file changed: {filename}: {actual} != {expected}')
    prior=json.loads((ROOT/'self050r2-results.json').read_text())
    if prior.get('schema')!='SELF-050R2/1' or prior.get('deadline_s')!=30.0 or prior.get('check_names')!=CHECK_NAMES:
        raise QualificationError('Unexpected R2 receipt format')
    if len(prior['trials'])!=56 or any(t['trial']==1 for t in prior['trials']):
        raise QualificationError('Unexpected R2 historical scope')
    output=ROOT/'self050r3-results.json'
    if output.exists():
        saved=json.loads(output.read_text())
        if saved.get('schema')!='SELF-050R3/1' or saved.get('inherited_sha256')!=EXPECTED:
            raise QualificationError('R3 receipt incompatible')
        executed=saved['trials']
    else: executed=[]
    if len({t['scenario'] for t in executed})!=len(executed):
        raise QualificationError('Duplicate R3 trial')
    if any(t['trial']!=1 for t in executed):
        raise QualificationError('Unexpected R3 repetition')
    for scenario in range(1,9):
        if any(t['scenario']==scenario for t in executed): continue
        record=execute(scenario-1,1,args.deadline)
        executed.append(record)
        payload={
          'schema':'SELF-050R3/1','scope':'local-synthetic-contention',
          'deadline_s':30.0, 'inherited_sha256':EXPECTED,
          'qualification':'pilot reexecution under R2 monitored deadline',
          'check_names':CHECK_NAMES,'trials':executed,
        }
        if output.exists():
            temp=output.with_suffix('.json.tmp')
            temp.write_text(json.dumps(payload,indent=2,sort_keys=True)+'\n')
            os.replace(temp, output)
        else: write_new(output,payload)
        print(f'PASS {scenario}/8: {record["tip"]} {record["checks_passed"]}/12 {record["elapsed_s"]:.3f}s',flush=True)
    if len(executed)!=8: raise QualificationError('R3 run not complete')
    allrows=prior['trials']+executed
    validate_rows(allrows)
    tests=negative_controls(allrows)
    by_scenario=[]
    for i in range(1,9):
        r=[x for x in allrows if x['scenario']==i]
        by_scenario.append({'scenario':i,'trials':len(r),'assertions':sum(v['checks_passed'] for v in r),'successors':sum(v['admitted'] for v in r),'originals':sum(not v['admitted'] for v in r)})
    summary={
     'title':'SUN OF ANTON · SELF-050R3 — Uniform deadline requalification',
     'scope':'Synthetic local SQLite/WAL contention, not authenticated custody',
     'status':'PASS', 'deadline_s':30.0,
     'contenders_per_trial':169,'scenarios':8,
     'r2_qualified_trials':56,'r3_requalified_trials':8,'combined_trials':64,
     'r3_new_assertions':96,'combined_assertions':768,
     'r3_initial_contenders':1352,'total_initial_contenders_in_qualification':10816,
     'combined_successors':sum(v['admitted'] for v in allrows),
     'combined_originals':sum(not v['admitted'] for v in allrows),
     'contradictory_successors':0,
     'r3_max_trial_s':round(max(v['elapsed_s'] for v in executed),6),
     'r3_mean_trial_s':round(statistics.mean(v['elapsed_s'] for v in executed),6),
     'new_child_rss_peak_kib':max(v['rss_peak_child_kib'] for v in executed),
     'negative_controls':tests, 'scenario_results':by_scenario,
     'sha256_inputs':EXPECTED,
     'sha256_r3_results':sha256_file(output),
     'trust':{'local_qualification':'PASS','independent_custody':'UNVERIFIED','physical_power_loss':'UNTESTED','authenticated_signatures':'UNTESTED','external_finality':'HOLD','pages':'UNVERIFIED'},
     'limits':'30 second shared monotonic deadline is checked in monitored operations, not a hard realtime bound on OS scheduling, cleanup, or machine failure; child RSS is a Linux high-water statistic, not concurrent aggregate peak.',
    }
    summary_path=ROOT/'self050r3-summary.json'
    if summary_path.exists():
        current=json.loads(summary_path.read_text())
        if current!=summary: raise QualificationError('Existing summary incompatible; refusing overwrite')
    else: write_new(summary_path,summary)
    print('R3 COMPLETE',len(executed),'new trials',len(allrows),'uniform deadline trials',sum(v['checks_passed'] for v in allrows),'checks; negative controls',len(tests))
    print('SUMMARY', json.dumps({k:summary[k] for k in ('combined_trials','combined_assertions','combined_successors','combined_originals','r3_max_trial_s','r3_mean_trial_s','negative_controls')}, indent=2))

if __name__=='__main__': main()
