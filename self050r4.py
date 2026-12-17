#!/usr/bin/env python3
"""SELF-050R4: bounded 169-contender local SQLite succession qualification.

24 normal trials: 8 inherited interruption scenarios x live-process caps 8, 16, 32.
8 resource-denial trials: 4 fail-closed modes x 2 repetitions.
Physical OOM, kernel scheduling guarantees, cryptographic signatures and independent
custody are NOT tested. PSS comes from /proc/PID/smaps_rollup; aggregate
VmRSS separately includes shared pages and is diagnostic only.
"""
import collections
import hashlib
import json
import multiprocessing as mp
import os
from pathlib import Path
import sqlite3
import tempfile
import time
import statistics

from self048 import contender
from self050r2 import SCENARIOS

ROOT=Path(__file__).resolve().parent
CAPS=(8,16,32)
REFUSALS=('capacity_zero','memory_budget_zero','spawn_denied','partial_batch_spawn_denied')
N=169
DEADLINE_S=30.0
PSS_BUDGET_KIB=512*1024
COMMON_CHECKS=(
    'origin_retained','at_most_one_successor','parent_ancestry',
    'epoch_bounds','epoch_history_consistency','refusal_retained',
    'tip_history_consistency','eligible_winner_or_original',
    'sqlite_integrity','exit_codes_or_abort','replay_authority_unchanged',
    'replay_history_unchanged',
)
RESOURCE_CHECKS=(
    'all_contenders_launched','all_contenders_finished','process_cap_obeyed',
    'memory_budget_obeyed','positive_sampling','valid_pss_observation',
    'deadline_obeyed','no_live_child_leaks',
)
DENIAL_CHECKS=(
    'admission_denied','no_commit_on_pre_release_denial',
    'no_retained_child','no_replay_admitted',
)

class ResourceDenied(RuntimeError):
    pass

class QualificationError(RuntimeError):
    pass

def sha(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()

def rss_kib(pid):
    try:
        with open(f'/proc/{pid}/status',encoding='ascii') as f:
            for line in f:
                if line.startswith('VmRSS:'):
                    return int(line.split()[1])
    except (FileNotFoundError, ProcessLookupError, PermissionError):
        return 0
    return 0

def pss_kib(pid):
    try:
        with open(f'/proc/{pid}/smaps_rollup',encoding='ascii') as f:
            for line in f:
                if line.startswith('Pss:'):
                    return int(line.split()[1])
    except (FileNotFoundError, ProcessLookupError):
        return 0
    except PermissionError as error:
        raise QualificationError(f'PSS access required for enforcement: {error}')
    raise QualificationError(f'PSS not available for process {pid}')

def remaining(cutoff,stage):
    left=cutoff-time.monotonic()
    if left<=0:
        raise QualificationError(f'global deadline expired at {stage}')
    return left

def inspect_db(path):
    with sqlite3.connect(path, timeout=5) as db:
        state=db.execute('SELECT tip,epoch,refusal FROM authority').fetchone()
        history=db.execute('SELECT parent,successor FROM history').fetchall()
        origin=db.execute('SELECT value FROM origin').fetchone()
        integrity=db.execute('PRAGMA integrity_check').fetchone()
    return state,history,origin,integrity

def seeded_db(path):
    with sqlite3.connect(path,timeout=5) as db:
        db.executescript('''
            PRAGMA journal_mode=WAL;
            PRAGMA synchronous=FULL;
            CREATE TABLE authority(tip TEXT NOT NULL,epoch INTEGER NOT NULL,refusal TEXT NOT NULL);
            INSERT INTO authority VALUES('W24',24,'retained');
            CREATE TABLE history(parent TEXT UNIQUE NOT NULL,successor TEXT NOT NULL);
            CREATE TABLE origin(value TEXT NOT NULL);
            INSERT INTO origin VALUES('W24');
        ''')

def kill_and_reap(processes):
    for proc in processes:
        if proc.pid is not None and proc.is_alive(): proc.kill()
    for proc in processes:
        if proc.pid is not None: proc.join(timeout=2)
    return sum(bool(proc.pid is not None and proc.is_alive()) for proc in processes)

def run(scenario,cap,mode=None,repetition=1):
    stage_list=SCENARIOS[scenario-1] if scenario else ['normal']*N
    assert len(stage_list)==N
    names=[f'C{k:03}' for k in range(N)]
    eligible={n for n,stage in zip(names,stage_list) if stage in ('normal','commit')}
    start=time.monotonic(); cutoff=start+DEADLINE_S
    ps=[]; exited=[]; peak_process_count=0; peak_rss=0; peak_pss=0; samples=0
    spawned=0; denied=None; live_after_cleanup=0
    with tempfile.TemporaryDirectory(prefix='self050r4_') as td:
        db_path=str(Path(td)/'authority.sqlite3')
        seeded_db(db_path)
        try:
            if mode in ('capacity_zero','memory_budget_zero','spawn_denied'):
                if mode=='capacity_zero': raise ResourceDenied('process capacity=0')
                if mode=='memory_budget_zero': raise ResourceDenied('rss budget=0 KiB')
                raise ResourceDenied('synthetic spawn failure before process creation')
            for offset in range(0,N,cap):
                remaining(cutoff,'new process wave')
                wave=[]; gate=mp.Event()
                try:
                    for idx in range(offset,min(N,offset+cap)):
                        remaining(cutoff,'wave process creation')
                        # Inject denial after some children have been created but while
                        # every child is blocked on the unpublished launch gate.
                        if mode=='partial_batch_spawn_denied' and spawned==4:
                            raise ResourceDenied('synthetic spawn denial before gate release')
                        p=mp.Process(target=contender,args=(db_path,names[idx],stage_list[idx],gate))
                        p.start(); wave.append(p);ps.append(p);spawned+=1
                    gate.set()
                    while any(p.is_alive() for p in wave):
                        remaining(cutoff,'process-wave execution')
                        active=[p for p in wave if p.is_alive()]
                        peak_process_count=max(peak_process_count,len(active))
                        rss=sum(rss_kib(p.pid) for p in active if p.pid)
                        pss=sum(pss_kib(p.pid) for p in active if p.pid)
                        peak_rss=max(peak_rss,rss)
                        peak_pss=max(peak_pss,pss)
                        samples+=1
                        if pss>PSS_BUDGET_KIB:
                            raise ResourceDenied(f'observed aggregate PSS {pss} KiB exceeds budget {PSS_BUDGET_KIB}')
                        time.sleep(.005)
                    for p in wave: p.join(timeout=0)
                    exited.extend([p.exitcode for p in wave])
                except BaseException:
                    # Abort without opening an unpublished gate: no contender in
                    # this wave can execute its SQLite transaction.
                    live_after_cleanup+=kill_and_reap(wave)
                    raise
                finally:
                    # All cleanly completed processes have been reaped.
                    pass
            if mode is not None:
                raise QualificationError(f'denial was never exercised: {mode}')
        except ResourceDenied as error:
            denied=str(error)
            live_after_cleanup+=kill_and_reap(ps)
        except BaseException:
            kill_and_reap(ps)
            raise
        state,history,origin,integrity=inspect_db(db_path)
        if state is None: raise QualificationError('missing authority record')
        tip,epoch,refusal=state
        replay_codes=[]
        if history:
            remaining(cutoff,'replay')
            gate=mp.Event();gate.set()
            replay=mp.Process(target=contender,args=(db_path,'STALE_REPLAY','normal',gate))
            replay.start()
            replay.join(timeout=min(5,remaining(cutoff,'replay completion')))
            if replay.is_alive(): kill_and_reap([replay]);raise QualificationError('replay stalled')
            replay_codes.append(replay.exitcode)
        final_state,final_history,final_origin,final_integrity=inspect_db(db_path)
        elapsed=time.monotonic()-start
        checks=[
            origin==('W24',),
            len(history)<=1,
            all(x[0]=='W24' for x in history),
            epoch in (24,25),
            epoch==24+len(history),
            refusal=='retained',
            tip==(history[0][1] if history else 'W24'),
            (tip in eligible if eligible else tip=='W24') if mode is None else tip=='W24',
            integrity==('ok',),
            all(c in (0,10,11,12,13) for c in exited) and all(c==0 for c in replay_codes),
            final_state==state and final_origin==origin and final_integrity==integrity,
            final_history==history,
        ]
        if mode is None:
            checks+= [
                spawned==N,
                len(exited)==N,
                peak_process_count<=cap,
                peak_pss<=PSS_BUDGET_KIB,
                samples>0,
                isinstance(peak_pss,int) and peak_pss>=0,
                elapsed<DEADLINE_S,
                all(not p.is_alive() for p in ps) and live_after_cleanup==0,
            ]
            check_names=COMMON_CHECKS+RESOURCE_CHECKS
        else:
            checks += [
                denied is not None,
                len(history)==0 and tip=='W24' and epoch==24,
                all(not p.is_alive() for p in ps) and live_after_cleanup==0,
                not replay_codes,
            ]
            check_names=COMMON_CHECKS+DENIAL_CHECKS
        if not all(checks):
            raise QualificationError(f'{scenario=} {cap=} {mode=} denied={denied} spawned={spawned} peak_pss={peak_pss} peak_count={peak_process_count} failed: {[n for n,c in zip(check_names,checks) if not c]}')
        return {
            'scenario':scenario,'cap':cap,'mode':mode or 'normal',
            'repetition':repetition,'contenders_proposed':N,
            'spawned':spawned,'processed':len(exited),
            'admitted':len(history),'tip':tip,'epoch':epoch,
            'denial':denied,
            'maximum_observed_live_children':peak_process_count,
            'maximum_sampled_sum_child_vmrss_kib':peak_rss,
            'maximum_sampled_sum_child_pss_kib':peak_pss,
            'rss_samples':samples,'pss_budget_kib':PSS_BUDGET_KIB,
            'elapsed_s':round(elapsed,6),'deadline_s':DEADLINE_S,
            'exit_census':dict(sorted(collections.Counter(str(c) for c in exited).items())),
            'checks_passed':sum(checks),'checks_total':len(checks),
            'failed_checks':[],
        }

def append_receipt(path,obj):
    row=(json.dumps(obj,sort_keys=True,separators=(',',':'))+'\n').encode()
    with open(path,'ab') as f:
        f.write(row); f.flush();os.fsync(f.fileno())

def main():
    inherited={'self048.py':sha(ROOT/'self048.py'),
               'self050r2.py':sha(ROOT/'self050r2.py'),
               'self050r3-summary.json':sha(ROOT/'self050r3-summary.json')}
    # Pin to the exact inputs qualified in preceding generations.
    expected={'self048.py':'ef2417d516c62bd15c4ca77fa50a60aeee17e3a82b94e7d9bcc60c54975f7811',
              'self050r2.py':'24757c991c5c08a1946b246aff07fe6b14f357bd0793b8d4f638fd7296c188d0',
              'self050r3-summary.json':'4dccac839cbf51f240d8738776b2651c4f2facbc7d3eda56a6b05201971f0773'}
    for name,digest in expected.items():
        if inherited[name]!=digest: raise QualificationError(f'input hash mismatch: {name}')
    output=ROOT/'self050r4-results.jsonl'
    if output.exists():
        rows=[json.loads(line) for line in output.read_text().splitlines() if line.strip()]
    else: rows=[]
    tasks=[(i,cap,None,1) for cap in CAPS for i in range(1,9)]
    tasks += [(0,8,mode,r) for mode in REFUSALS for r in (1,2)]
    def key(t): return (t[0],t[1],t[2] or 'normal',t[3])
    done={(r['scenario'],r['cap'],r['mode'],r['repetition']) for r in rows}
    if len(done)!=len(rows): raise QualificationError('duplicate retained receipts')
    if done-{key(t) for t in tasks}: raise QualificationError('unexpected retained receipt key')
    for t in tasks:
        if key(t) in done: continue
        row=run(*t)
        append_receipt(output,row)
        rows.append(row);done.add(key(t))
        print(f'PASS {len(rows):02}/{len(tasks)} scenario={row["scenario"]} cap={row["cap"]} {row["mode"]} '
              f'checks={row["checks_passed"]} pss={row["maximum_sampled_sum_child_pss_kib"]} KiB '
              f'time={row["elapsed_s"]:.3f}s',flush=True)
    if len(rows)!=len(tasks):raise QualificationError('incomplete receipts')
    normal=[r for r in rows if r['mode']=='normal']
    deny=[r for r in rows if r['mode']!='normal']
    summary={
        'schema':'SELF-050R4/1',
        'scope':'synthetic-local-SQLite-process-cap-and-denial-tests',
        'contenders_per_normal_trial':N,'normal_trials':len(normal),'denial_trials':len(deny),
        'normal_processes_launched':sum(r['spawned'] for r in normal),
        'denial_processes_launched':sum(r['spawned'] for r in deny),
        'assertions_passed':sum(r['checks_passed'] for r in rows),
        'assertions_total':sum(r['checks_total'] for r in rows),
        'max_observed_live_children':max(r['maximum_observed_live_children'] for r in normal),
        'max_sampled_sum_child_vmrss_kib':max(r['maximum_sampled_sum_child_vmrss_kib'] for r in normal),
        'max_sampled_sum_child_pss_kib':max(r['maximum_sampled_sum_child_pss_kib'] for r in normal),
        'memory_budget_kib':PSS_BUDGET_KIB,
        'mean_normal_elapsed_s':round(statistics.mean(r['elapsed_s'] for r in normal),6),
        'max_normal_elapsed_s':max(r['elapsed_s'] for r in normal),
        'normal_successors':sum(r['admitted'] for r in normal),
        'normal_originals':sum(1-r['admitted'] for r in normal),
        'resource_denials':len(deny),
        'contradictory_successors':sum(r['admitted']>1 for r in rows),
        'per_cap':{str(cap):{
            'trials':sum(r['cap']==cap for r in normal),
            'peak_vmrss_kib':max(r['maximum_sampled_sum_child_vmrss_kib'] for r in normal if r['cap']==cap),
            'peak_pss_kib':max(r['maximum_sampled_sum_child_pss_kib'] for r in normal if r['cap']==cap),
            'peak_observed_live_children':max(r['maximum_observed_live_children'] for r in normal if r['cap']==cap),
        } for cap in CAPS},
        'input_sha256':inherited,'results_sha256':sha(output),
        'limits':[
          'Sum of sampled PSS is proportional memory and may miss peaks; this is a sampled operational guard, not hard kernel memory reservation. VmRSS sums overcount shared pages.',
          'Resource denial is explicitly injected, not a kernel OOM or RLIMIT failure.',
          'A 30-second monotonic deadline is monitored and is not hard real-time.',
          'Process-capacity bound applies to intentionally gated contender batches, not unrelated system processes.',
          'No cryptographic signatures, external witness, cold restart after machine failure, or external finality qualified.',
        ],
        'trust':{'synthetic_qualification':'PASS','authenticated_authority':'UNTESTED',
                 'independent_external_custody':'UNVERIFIED','physical_power_loss':'UNTESTED',
                 'external_finality':'HOLD','live_pages':'UNVERIFIED'},
    }
    path=ROOT/'self050r4-summary.json'
    payload=json.dumps(summary,sort_keys=True,indent=2)+'\n'
    if path.exists():
        if path.read_text()!=payload: raise QualificationError('summary immutable mismatch')
    else:
        with open(path,'xb') as f: f.write(payload.encode());f.flush();os.fsync(f.fileno())
    print('SUMMARY',json.dumps({k:summary[k] for k in ('normal_trials','denial_trials','normal_processes_launched','assertions_passed','assertions_total','max_observed_live_children','max_sampled_sum_child_pss_kib','normal_successors','normal_originals')},indent=2),flush=True)

if __name__=='__main__':main()
