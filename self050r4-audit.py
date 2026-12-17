#!/usr/bin/env python3
"""Read-only SELF-050R4 receipt completeness and adversarial mutation audit.

Does not replay SQLite trial execution, verify physical memory boundaries, or
cryptographically authenticate test authority. Rejects receipt inconsistencies.
"""
import copy,hashlib,json
from pathlib import Path
ROOT=Path(__file__).resolve().parent
CAPS=(8,16,32)
MODES=('capacity_zero','memory_budget_zero','spawn_denied','partial_batch_spawn_denied')
class Rejected(ValueError):pass

def digest(path):return hashlib.sha256(path.read_bytes()).hexdigest()
def audit(rows,summary):
    if len(rows)!=32:raise Rejected('receipt count')
    keys=set()
    for row in rows:
        key=(row['scenario'],row['cap'],row['mode'],row['repetition'])
        if key in keys: raise Rejected('duplicate key')
        keys.add(key)
        mode=row['mode']
        if row['contenders_proposed']!=169:raise Rejected('population mismatch')
        if row['failed_checks']:raise Rejected('reported failures')
        if row['elapsed_s']>=30 or row['elapsed_s']<0:raise Rejected('deadline violation')
        if row['admitted'] not in (0,1):raise Rejected('contradictory successor')
        if row['epoch']!=24+row['admitted']:raise Rejected('epoch/history disagreement')
        if row['tip']=='W24' and row['admitted']!=0:raise Rejected('tip/history disagreement')
        if row['admitted']==1 and row['tip']=='W24':raise Rejected('tip/history disagreement')
        if row['maximum_sampled_sum_child_pss_kib']>524288 or row['maximum_sampled_sum_child_pss_kib']<0:
            raise Rejected('PSS limit')
        if row['pss_budget_kib']!=524288:raise Rejected('configured budget changed')
        if mode=='normal':
            if row['scenario'] not in range(1,9) or row['cap'] not in CAPS or row['repetition']!=1:
                raise Rejected('normal trial key out of scope')
            if row['checks_passed']!=20 or row['checks_total']!=20:
                raise Rejected('normal assertions')
            if row['spawned']!=169 or row['processed']!=169:
                raise Rejected('missing contenders')
            if row['maximum_observed_live_children']>row['cap'] or row['maximum_observed_live_children']<0:
                raise Rejected('process cap exceeded')
            if row['rss_samples']<=0:raise Rejected('no resource samples')
            if row['denial'] is not None:raise Rejected('unexpected denial')
            expected=0 if row['scenario'] in (2,6) else 1
            if row['admitted']!=expected: raise Rejected('outcome inconsistent')
        else:
            if mode not in MODES or row['scenario']!=0 or row['cap']!=8 or row['repetition'] not in (1,2):
                raise Rejected('denial key out of scope')
            if row['checks_passed']!=16 or row['checks_total']!=16:
                raise Rejected('denial assertions')
            if not row['denial'] or row['admitted']!=0 or row['tip']!='W24':
                raise Rejected('denial improperly admitted')
            if row['spawned']!=(4 if mode=='partial_batch_spawn_denied' else 0) or row['processed']!=0:
                raise Rejected('denial resource cleanup')
    expected={(i,cap,'normal',1) for i in range(1,9) for cap in CAPS}
    expected|={(0,8,mode,rep) for mode in MODES for rep in (1,2)}
    if keys!=expected:raise Rejected('incomplete matrix')
    normal=[r for r in rows if r['mode']=='normal']
    denial=[r for r in rows if r['mode']!='normal']
    if sum(x['checks_passed'] for x in rows)!=608 or summary['assertions_passed']!=608:
        raise Rejected('aggregate assertion mismatch')
    if sum(x['spawned'] for x in normal)!=4056 or summary['normal_processes_launched']!=4056:
        raise Rejected('aggregate process mismatch')
    if sum(x['admitted'] for x in normal)!=18 or summary['normal_successors']!=18:
        raise Rejected('successor aggregate mismatch')
    if sum(x['admitted'] for x in denial)!=0 or len(denial)!=8 or summary['resource_denials']!=8:
        raise Rejected('resource denial aggregate mismatch')
    return True

def mutations(rows):
    changes={}
    t=copy.deepcopy(rows);t.pop();changes['missing_receipt']=t
    t=copy.deepcopy(rows);t[-1]=copy.deepcopy(t[0]);changes['duplicate_receipt']=t
    t=copy.deepcopy(rows);t[0]['admitted']=2;changes['double_successor']=t
    t=copy.deepcopy(rows);t[0]['epoch']=28;changes['wrong_epoch']=t
    t=copy.deepcopy(rows);t[0]['maximum_observed_live_children']=33;changes['process_cap_overrun']=t
    t=copy.deepcopy(rows);t[0]['maximum_sampled_sum_child_pss_kib']=524289;changes['pss_overrun']=t
    t=copy.deepcopy(rows);t[0]['elapsed_s']=30.01;changes['deadline_expired']=t
    t=copy.deepcopy(rows);t[0]['checks_passed']=19;changes['assertion_corruption']=t
    t=copy.deepcopy(rows);t[-1]['admitted']=1;changes['denied_successor']=t
    t=copy.deepcopy(rows);t[-1]['denial']=None;changes['missing_denial']=t
    t=copy.deepcopy(rows);t[0]['processed']=168;changes['missing_child']=t
    t=copy.deepcopy(rows);t[0]['spawned']=168;changes['missing_launch']=t
    t=copy.deepcopy(rows);t[0]['mode']='unknown';changes['unknown_mode']=t
    t=copy.deepcopy(rows);t[0]['repetition']=9;changes['unqualified_repetition']=t
    t=copy.deepcopy(rows);t[0]['cap']=7;changes['unqualified_cap']=t
    return changes

def main():
    receipts=ROOT/'self050r4-results.jsonl'; summary_file=ROOT/'self050r4-summary.json'
    rows=[json.loads(line) for line in receipts.read_text().splitlines() if line.strip()]
    summary=json.loads(summary_file.read_text())
    if summary['results_sha256']!=digest(receipts):raise Rejected('results digest mismatch')
    audit(rows,summary)
    outcomes={}
    for name,modified in mutations(rows).items():
        try:audit(modified,summary)
        except Rejected:outcomes[name]='PASS (rejected)'
        else:raise Rejected(f'corruption admitted: {name}')
    result={'schema':'SELF-050R4-audit/1','receipt_count':len(rows),'base_assertions':608,
            'independent_negative_controls':len(outcomes),'negative_control_results':outcomes,
            'receipt_sha256':digest(receipts),'summary_sha256':digest(summary_file),
            'scope':'read-only integrity and completeness audit; no authenticated signer'}
    target=ROOT/'self050r4-audit.json'
    payload=json.dumps(result,sort_keys=True,indent=2)+'\n'
    if target.exists():
        if target.read_text()!=payload:raise Rejected('audit output mismatch')
    else:
        with open(target,'xb') as f:f.write(payload.encode());f.flush()
    print('AUDIT',len(rows),'receipts; 608/608 execution assertions; ',len(outcomes),'/',len(outcomes),'adversarial mutation controls PASS')
    print('SHA256',result['receipt_sha256'])

if __name__=='__main__':main()
