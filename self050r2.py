#!/usr/bin/env python3
"""SELF-050R2: 169 contenders, seven new repetitions of eight scenarios.

Synthetic local SQLite contention qualification. No authentication, independent
custody, or physical power-loss guarantees are established by this program.
"""
import argparse
import collections
import hashlib
import json
import multiprocessing as mp
import os
from pathlib import Path
import resource
import sqlite3
import tempfile
import time

from self048 import contender

HERE = Path(__file__).resolve().parent
SCENARIOS = [
    ['normal'] * 169,
    ['before'] * 169,
    ['write'] * 168 + ['normal'],
    ['begin'] * 168 + ['normal'],
    ['commit'] * 169,
    ['write'] * 169,
    ['before'] * 84 + ['normal'] * 85,
    ['begin', 'write', 'before'] * 56 + ['commit'],
]
CHECK_NAMES = [
    'origin_retained', 'at_most_one_successor', 'parent_ancestry',
    'epoch_bounds', 'epoch_history_consistency', 'refusal_retained',
    'tip_history_consistency', 'eligible_winner_or_original',
    'sqlite_integrity', 'expected_process_exits',
    'replay_authority_unchanged', 'replay_history_unchanged',
]

class QualificationError(RuntimeError):
    pass

def sha256_file(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()

def remaining(deadline, where):
    r = deadline - time.monotonic()
    if r <= 0:
        raise QualificationError(f'30-second global deadline exhausted during {where}')
    return r

def open_db(path, deadline):
    return sqlite3.connect(path, timeout=min(5.0, remaining(deadline, 'database connection')))

def cleanup(processes, gate):
    gate.set()
    for proc in processes:
        if proc.is_alive():
            proc.kill()
    for proc in processes:
        if proc.pid is not None:
            proc.join(timeout=2)

def execute(scenario_index, trial_index, deadline_seconds=30.0):
    stages = SCENARIOS[scenario_index]
    names = [f'C{k:03}' for k in range(169)]
    eligible = {n for n, s in zip(names, stages) if s in ('normal', 'commit')}
    start = time.monotonic()
    cutoff = start + deadline_seconds
    gate = mp.Event()
    ps = []
    replay = []
    try:
        with tempfile.TemporaryDirectory(prefix='self050r2_') as td:
            path = str(Path(td) / 'succession.db')
            with open_db(path, cutoff) as db:
                db.executescript("""
                    PRAGMA journal_mode=WAL;
                    PRAGMA synchronous=FULL;
                    CREATE TABLE authority(tip TEXT NOT NULL, epoch INTEGER NOT NULL, refusal TEXT NOT NULL);
                    INSERT INTO authority VALUES('W24',24,'retained');
                    CREATE TABLE history(parent TEXT UNIQUE NOT NULL, successor TEXT NOT NULL);
                    CREATE TABLE origin(value TEXT NOT NULL);
                    INSERT INTO origin VALUES('W24');
                """)
            for name, stage in zip(names, stages):
                remaining(cutoff, 'starting initial contenders')
                proc = mp.Process(target=contender, args=(path, name, stage, gate))
                proc.start()
                ps.append(proc)
            gate.set()
            for proc in ps:
                proc.join(timeout=max(0, cutoff - time.monotonic()))
            lingering = [proc.pid for proc in ps if proc.is_alive()]
            if lingering:
                raise QualificationError(f'Global deadline failure: {len(lingering)} processes still active')
            remaining(cutoff, 'post-join validation')
            with open_db(path, cutoff) as db:
                state = db.execute('SELECT tip,epoch,refusal FROM authority').fetchone()
                history = db.execute('SELECT parent,successor FROM history').fetchall()
                origin = db.execute('SELECT value FROM origin').fetchone()
                integrity = db.execute('PRAGMA integrity_check').fetchone()
            if state is None:
                raise QualificationError('Authority record absent')
            tip, epoch, refusal = state
            exit_codes = [p.exitcode for p in ps]
            checks = [
                origin == ('W24',),
                len(history) <= 1,
                all(h[0] == 'W24' for h in history),
                epoch in (24,25),
                epoch == 24 + len(history),
                refusal == 'retained',
                tip == (history[0][1] if history else 'W24'),
                tip in eligible if eligible else tip == 'W24',
                integrity == ('ok',),
                all(code in (0,10,11,12,13) for code in exit_codes),
            ]
            if history:
                remaining(cutoff, 'stale replay start')
                new_gate = mp.Event()
                new_gate.set()
                proc = mp.Process(target=contender, args=(path, 'STALE_REPLAY', 'normal', new_gate))
                proc.start()
                replay.append(proc)
                proc.join(timeout=max(0, cutoff - time.monotonic()))
                if proc.is_alive():
                    raise QualificationError('Stale replay exceeded the shared deadline')
                if proc.exitcode != 0:
                    raise QualificationError(f'Stale replay exited {proc.exitcode}')
            with open_db(path, cutoff) as db:
                checks.extend([
                    db.execute('SELECT tip,epoch,refusal FROM authority').fetchone() == state,
                    db.execute('SELECT parent,successor FROM history').fetchall() == history,
                ])
            remaining(cutoff, 'completed qualification')
            failed = [label for label, passed in zip(CHECK_NAMES, checks) if not passed]
            if failed:
                raise QualificationError(f'Failed checks: {failed}')
            elapsed = time.monotonic() - start
            codes = dict(sorted(collections.Counter(str(code) for code in exit_codes).items()))
            return {
                'scenario': scenario_index+1,
                'trial': trial_index,
                'contenders': len(ps),
                'admitted': len(history),
                'tip': tip,
                'epoch': epoch,
                'checks_passed': len(checks),
                'checks_total': len(CHECK_NAMES),
                'failed_checks': failed,
                'elapsed_s': round(elapsed, 6),
                'exitcode_census': codes,
                'rss_peak_child_kib': resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss,
            }
    finally:
        cleanup(ps + replay, gate)

def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--first', type=int, default=2)
    parser.add_argument('--last', type=int, default=8)
    parser.add_argument('--deadline', type=float, default=30.0)
    parser.add_argument('--output', type=Path, default=HERE / 'self050r2-results.json')
    args = parser.parse_args()
    if not (2 <= args.first <= args.last <= 8):
        parser.error('R2 runs repetitions 2–8; R1 contains repetition 1')
    output = args.output
    results=[]
    if output.exists():
        saved=json.loads(output.read_text())
        if saved.get('schema')!='SELF-050R2/1' or saved.get('deadline_s')!=args.deadline:
            raise QualificationError('Existing receipt incompatible; refusing overwrite')
        results=saved['trials']
    seen={(r['scenario'],r['trial']) for r in results}
    if len(seen)!=len(results):
        raise QualificationError('Duplicate existing receipt keys')
    if any(r['checks_passed']!=12 for r in results):
        raise QualificationError('Inconsistent existing receipt')
    for j in range(args.first,args.last+1):
        for i in range(8):
            if (i+1,j) in seen:
                print(f'SKIP previously-qualified scenario={i+1} repetition={j}',flush=True)
                continue
            result=execute(i,j,args.deadline)
            results.append(result)
            payload={
                'schema':'SELF-050R2/1',
                'scope':'synthetic-local-sqlite;no-authenticated-authorization',
                'deadline_s': args.deadline,
                'check_names': CHECK_NAMES,
                'inherited':{
                    'pilot_receipt_sha256':sha256_file(HERE/'self050r1-results.json'),
                    'admission_kernel_sha256':sha256_file(HERE/'self048.py'),
                },
                'trials':results,
            }
            temp=output.with_suffix(output.suffix+'.tmp')
            temp.write_text(json.dumps(payload,indent=2)+'\n')
            os.replace(temp,output)
            print(f'PASS scenario={i+1} repetition={j} tip={result["tip"]} assertions=12 elapsed={result["elapsed_s"]:.3f}s',flush=True)
    print(f'DONE R2 trials={len(results)} assertions={12*len(results)}',flush=True)

if __name__=='__main__':
    main()
