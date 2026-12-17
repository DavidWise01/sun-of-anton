"""SELF-063R15. Run python3 self-063r15.py > receipt.json in the checkout.
Requires NumPy, SciPy and g++ with OpenMP. No writes to predecessor files.
"""
import csv
import hashlib
import json
import math
import os
from pathlib import Path
import subprocess
import tempfile
from collections import Counter

os.environ["OPENBLAS_NUM_THREADS"] = os.environ["OMP_NUM_THREADS"] = "1"
import numpy as np
import scipy
from scipy.linalg import expm

ROOT = Path(__file__).resolve().parent
N = 169
TOL = 1e-10
PARENT = "d30a8b7e9cc790df4fe1c097223e5b7e9f52f7c2"
SOURCE = "2fecc4ec9bbd5edb0c5509febfa8a7de032e7105aaa69bec3d1ac8682310a01b"


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def replay():
    src = ROOT / "self063-qualification.cpp"
    if digest(src) != SOURCE:
        raise ValueError("unexpected geometry source")
    with tempfile.TemporaryDirectory() as tmp:
        exe, pairs = Path(tmp)/"links", Path(tmp)/"pairs.csv"
        subprocess.run(["g++", "-std=c++17", "-O3", "-ffp-contract=off",
                        "-fopenmp", src, "-o", exe], check=True)
        with pairs.open("wb") as table:
            raw = subprocess.check_output([exe], stderr=table)
        summary = json.loads(raw)
        if (summary["status"] != "PASS" or summary["positive"] != 14196
                or not summary["controls"]["passed"]):
            raise ValueError("geometry replay failed")
        adjacency = np.zeros((N, N))
        with pairs.open() as table:
            for row in csv.DictReader(table):
                i, j = int(row["a"]), int(row["b"])
                if not (0 <= i < j < N and adjacency[i,j] == 0
                        and row["pass"] == row["disk_ab"] == row["disk_ba"] == "1"
                        and all(abs(float(row[k])-1) < 1e-8 for k in ("base","shifted"))):
                    raise ValueError("invalid or duplicate pair")
                adjacency[i,j] = adjacency[j,i] = abs(int(row["disk_ab"]))
        if adjacency.sum() != N*(N-1):
            raise ValueError("incomplete graph")
        return adjacency, dict(source_sha256=SOURCE, pairs_sha256=digest(pairs),
            identical_summary=raw == (ROOT/"self063-results.json").read_bytes(),
            positive_pairs=summary["positive"], controls=summary["controls"],
            max_phase_drift=summary["max_abs_shift_minus_base"]["value"])


def step(x, c, rate, dt):
    """Constant consent during this interval. No implicit truth conversion."""
    if not isinstance(c, np.ndarray) or c.shape != (N,) or c.dtype != np.bool_:
        raise ValueError("expected 169 explicit Boolean flags")
    x = np.asarray(x, dtype=float)
    if x.shape != (N,) or not np.isfinite(x).all():
        raise ValueError("invalid state")
    if not all(math.isfinite(v) and v >= 0 for v in (rate, dt)):
        raise ValueError("invalid time or rate")
    y = x.copy()
    m = int(c.sum())
    if m > 1 and rate and dt:
        mean = math.fsum(x[c]) / m
        y[c] = mean + math.exp(-m*rate*dt)*(x[c]-mean)
    return y


def run():
    adjacency, geometry = replay()
    checks, errors = Counter(), Counter()
    def require(name, ok):
        if not ok:
            raise AssertionError((name, dict(checks)))
        checks[name] += 1

    def close(name, a, b):
        error = float(np.max(np.abs(a-b)))
        require(name, error <= TOL)
        errors[name] = max(error, errors[name])

    def trial(x, c, k, t):
        y = step(x, c, k, t)
        m = int(c.sum())
        # Independent reference from the replayed edges, with no active-mean formula.
        w = adjacency * np.logical_and.outer(c,c)
        lap = np.diag(w.sum(axis=1))-w
        require("edge_count", w.sum() == m*(m-1))
        close("dense_exponential", y, expm(-k*t*lap) @ x)
        close("global_mean", y.mean(), x.mean())
        if m:
            close("active_mean", y[c].mean(), x[c].mean())
        if m > 1:
            e0 = np.sum((x[c]-x[c].mean())**2)
            e1 = np.sum((y[c]-y[c].mean())**2)
            close("active_energy", e1, e0*math.exp(-2*m*k*t))
        if m < N:
            require("frozen_bits", y[~c].tobytes() == x[~c].tobytes())
        if 0 < m < N:
            changed = x.copy()
            changed[~c] += 1000
            require("no_influence", y[c].tobytes() == step(changed,c,k,t)[c].tobytes())
        if m < 2 or not k or not t:
            require("identity", y.tobytes() == x.tobytes())
        if m == N:
            close("R14", y, x.mean()+np.exp(-169*k*t)*(x-x.mean()))
        return y

    ids = np.arange(N)
    initial = np.sin(ids+1) + 0.1*np.cos(3*ids)
    initial[0] = -0.0
    for m in range(N+1):
        mask = (37*ids+11*m) % N < m
        require("mask_count", mask.sum() == m)
        trial(initial, mask, .01, 1.)
    all_in = ids >= 0
    for i in ids:
        trial(initial, ids != i, .02, .25)
    for k, t in [(0., 1.), (.05, 0.), (1., 10.)]:
        trial(initial, all_in, k, t)
    # Overlapping groups. Withdrawing freezes the current value, not the origin.
    masks = [all_in, ids < 84, ids >= 42, all_in]
    x = initial.copy()
    track = [float(x[120])]
    for c in masks:
        x = trial(x, c, .01, .5)
        track.append(float(x[120]))
    require("withdraw_and_rejoin", track[0] != track[1] == track[2] != track[3])
    close("switching_mean", x.mean(), initial.mean())
    # A one-sided gate would let isolated states drive the active group.
    c = ids < 84
    wrong = initial.copy()
    wrong[c] = trial(initial, all_in, .01, .5)[c]
    require("detect_one_sided_leak", abs(wrong.mean()-initial.mean()) > TOL)
    for bad in (None, ids[:168] > 0, np.ones(N), np.full(N, np.nan), ids):
        try:
            step(initial, bad, .01, 1.)
        except ValueError:
            require("reject_invalid_consent", True)
        else:
            raise AssertionError("invalid consent admitted")
    return dict(stage="SELF-063R15", parent=PARENT, status="PASS",
                numpy=np.__version__, scipy=scipy.__version__, geometry=geometry,
                tolerance_absolute=TOL, trials=checks["dense_exponential"],
                checks=dict(checks), assertions=sum(checks.values()), failed=0,
                max_absolute_errors=dict(errors), fiber_120=track,
                schedule=["all","0..83","42..168","all"],
                scope="Synthetic Boolean masks. No authentication, custody or external finality.")


if __name__ == "__main__":
    print(json.dumps(run(), indent=2, allow_nan=False))
