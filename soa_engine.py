"""SOA I-E: one bounded constructor/VM pipeline for trusted scalar requests.
Imported I-13 is unchanged. The envelope is a new SOA grammar, not IVM syntax.
"""
import hashlib
import json
import re
from pathlib import Path
from constructor import Sphere, build_fold, verify_fold
from jitonf import lex, parse, compile_s, validate_s, exec_s, jit

ROOT = "549f129365038e0d9e812cfc8e09074c920f86df321cff8158e56b34afb972c2"
ENVELOPE = r"{{ i [[ id (( sid \e1/\e2/ )) ]] }}"
OPS = {"add": "+", "sub": "-", "mul": "*"}
BODIES = {"i": 0, "id": 1, "sid": 2}
MAX_DEPTH = 16

def verify_factory():
    path = Path(__file__).resolve().parent / "i13" / "factory.dlw.fold"
    doc = json.loads(path.read_text(encoding="utf-8"))
    if doc["root"] != ROOT or not verify_fold(doc["seal"], doc["proof"], ROOT)[0]:
        raise ValueError("factory root mismatch")
    return ROOT

def execute(envelope, initial, orders, n=1, coordinate=None):
    if envelope != ENVELOPE:
        raise ValueError("I-E envelope")
    if type(n) is not int or not 1 <= n <= 27:
        raise ValueError("dimension")
    c = [0] * 48 if coordinate is None else coordinate
    if not isinstance(c, (list, tuple)) or len(c) != 48 or any(type(x) is not int or not 0 <= x < n for x in c):
        raise ValueError("matrix coordinate")
    if type(initial) is not int or abs(initial) > 1000000 or not isinstance(orders, list) or not 1 <= len(orders) <= MAX_DEPTH:
        raise ValueError("bounded order")
    root = verify_factory()
    value = initial
    receipts = []
    prior = root
    for ordinal, order in enumerate(orders, 1):
        if not isinstance(order, dict) or set(order) != {"e1", "e2"}:
            raise ValueError("constructor pair required")
        for name in ("e1", "e2"):
            spec = order[name]
            if not isinstance(spec, dict) or set(spec) != {"op", "arg"} or spec["op"] not in OPS or type(spec["arg"]) is not int or abs(spec["arg"]) > 1000000:
                raise ValueError("constructor request")
            arg = spec["arg"]
            source = f"I x <- {value} ; I result <- x {OPS[spec['op']]} ({arg}) ;"
            # Generate subtraction without assuming unary minus support.
            if value < 0 or arg < 0:
                left = str(value) if value >= 0 else f"(0 - {abs(value)})"
                right = str(arg) if arg >= 0 else f"(0 - {abs(arg)})"
                source = f"I x <- {left} ; I result <- x {OPS[spec['op']]} {right} ;"
            program = compile_s(parse(lex(source)))
            validation = validate_s(program)
            if not validation["ok"]:
                raise ValueError("I-13 validation rejected")
            vm = exec_s(program, limit=256)["env"]["v"]["result"]
            native = jit(program)["run"]()["result"]
            if type(vm) is not int or vm != native or abs(vm) > 1000000:
                raise ValueError("runtime parity or bounded result")
            payload = json.dumps({"owner": 2, "ordinal": ordinal, "constructor": name, "n": n, "coordinate": list(c), "source": source, "result": vm, "prior": prior}, sort_keys=True, separators=(",", ":"))
            fold = build_fold([Sphere(name=name, slug=f"t2-{ordinal}-{name}", blurb=payload)])[0]
            if not verify_fold(fold["seal"], fold["proof"], fold["root"])[0]:
                raise ValueError("constructor fold")
            prior = hashlib.sha256((prior + fold["root"]).encode()).hexdigest()
            receipts.append({"payload": json.loads(payload), "fold": fold, "head": prior})
            value = vm
    return {"factory": root, "bodies": BODIES.copy(), "result": value, "receipts": receipts, "head": prior}


def execute_matrix(initial, orders, n=1, coordinate=None, *, binary=None):
    """Execute the complete pair pipeline before admitting one final matrix cell."""
    import struct
    import subprocess
    c = [0] * 48 if coordinate is None else coordinate
    result = execute(ENVELOPE, initial, orders, n, c)
    root = Path(__file__).resolve().parent
    binary = Path(binary) if binary is not None else root / "target" / "debug" / "ie_matrix"
    request = b"IEMAT002" + struct.pack(">HHHH48Hi", n, 1, 1, 2, *c, result["result"])
    completed = subprocess.run([str(binary.resolve())], input=request, capture_output=True, check=True, timeout=10)
    snapshot = completed.stdout
    expected = b"MATRIX01" + struct.pack(">HH48Hb", n, 1, *c, (result["result"] > 0) - (result["result"] < 0))
    if snapshot != expected:
        raise ValueError("native matrix readback mismatch")
    result["matrix"] = {"owner": 1, "executor": 2, "snapshot": snapshot.hex(), "sha256": hashlib.sha256(snapshot).hexdigest(), "element": (result["result"] > 0) - (result["result"] < 0)}
    result["matrix_head"] = hashlib.sha256(b"SOA/IE/002" + bytes.fromhex(result["head"]) + bytes.fromhex(result["matrix"]["sha256"])).hexdigest()
    return result

if __name__ == "__main__":
    print(json.dumps(execute_matrix(1, [{"e1":{"op":"add","arg":2},"e2":{"op":"mul","arg":3}}]), indent=2))
