import time, sqlite3, multiprocessing as mp, tempfile, json
from pathlib import Path
from self048 import contender

def run():
    scenarios=[['normal']*169,['before']*169,['write']*168+['normal'],['begin']*168+['normal'],['commit']*169,['write']*169,['before']*84+['normal']*85,['begin','write','before']*56+['commit']]
    results=[]
    for i,stages in enumerate(scenarios):
        for j in range(1):
            with tempfile.TemporaryDirectory() as d:
                p=str(Path(d)/'db'); db=sqlite3.connect(p)
                db.executescript("PRAGMA journal_mode=WAL; PRAGMA synchronous=FULL; CREATE TABLE authority(tip TEXT,epoch INTEGER,refusal TEXT); INSERT INTO authority VALUES('W24',24,'retained'); CREATE TABLE history(parent TEXT UNIQUE,successor TEXT); CREATE TABLE origin(value TEXT); INSERT INTO origin VALUES('W24');")
                db.close(); gate=mp.Event(); names=[f'C{k:02}' for k in range(169)]; ps=[mp.Process(target=contender,args=(p,n,s,gate)) for n,s in zip(names,stages)]
                start=time.monotonic(); deadline=start+30
                for x in ps:x.start()
                gate.set()
                for x in ps:x.join(max(0,deadline-time.monotonic()))
                alive=[x for x in ps if x.is_alive()]
                for x in alive:x.kill()
                for x in alive:x.join()
                assert not alive
                db=sqlite3.connect(p); state=db.execute('SELECT * FROM authority').fetchone(); h=db.execute('SELECT * FROM history').fetchall(); tip,epoch,ref=state
                eligible=[n for n,s in zip(names,stages) if s in ('normal','commit')]
                checks=[db.execute('SELECT value FROM origin').fetchone()==('W24',),len(h)<=1,all(x[0]=='W24' for x in h),epoch in (24,25),epoch==24+len(h),ref=='retained',tip==(h[0][1] if h else 'W24'),tip in eligible if eligible else tip=='W24',db.execute('PRAGMA integrity_check').fetchone()==('ok',),all(x.exitcode in (0,10,11,12,13) for x in ps)]
                db.close()
                if h:
                    gate=mp.Event();gate.set(); x=mp.Process(target=contender,args=(p,'replay','normal',gate));x.start();x.join(max(0,deadline-time.monotonic())); assert x.exitcode==0
                db=sqlite3.connect(p);checks.extend([db.execute('SELECT * FROM authority').fetchone()==state,db.execute('SELECT * FROM history').fetchall()==h]);db.close()
                assert all(checks),(i,j,checks)
                results.append(dict(scenario=i+1,trial=j+1,tip=tip,checks=sum(checks),elapsed=time.monotonic()-start,exitcodes=[x.exitcode for x in ps]))
    return results
if __name__=='__main__':
    r=run(); Path(__file__).with_name('self050r1-results.json').write_text(json.dumps(r,indent=2));print(len(r),sum(x['checks'] for x in r),sum(x['tip']!='W24' for x in r))
