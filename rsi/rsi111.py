"""Offline temporal classification of authenticated observation fixtures."""
from rsi110 import issue, verify, raw, Ed25519PrivateKey, sha256
from itertools import product
import json

def temporal(rows, keys, domain, observed, evidence, decision, current):
    if type(observed) is not int or not 0 <= observed <= 1024:
        return 'REJECT'
    state = verify(rows, keys, domain, observed, evidence, decision)
    if state != 'MATCH':
        return state
    if current is None:
        return 'HOLD_NO_REFERENCE'
    if type(current) is not int or not 0 <= current <= 1024:
        return 'REJECT'
    return 'HISTORICAL' if observed < current else 'HOLD_FUTURE' if observed > current else 'CURRENT'

def run():
    priv = [Ed25519PrivateKey.generate() for _ in range(3)]
    keys = {raw(k.public_key()): k.public_key() for k in priv}
    d = sha256(b'RSI111 fixture').digest()
    counts = {}
    def check(got, expected):
        assert got == expected, (got, expected)
        counts[got] = counts.get(got, 0) + 1
    for n in range(10):
        e = sha256(n.to_bytes(8, 'big')).digest()
        for s in product((-1, 0, 1), repeat=3):
            rows = [issue(k, d, n, e, v) for k, v in zip(priv, s)]
            for current in range(10):
                check(temporal(rows, keys, d, n, e, min(s), current), 'HISTORICAL' if n < current else 'HOLD_FUTURE' if n > current else 'CURRENT')
            check(temporal(rows, keys, d, n, e, min(s), None), 'HOLD_NO_REFERENCE')
            check(temporal(rows, keys, d, n, e, min(s), n), 'CURRENT')
            check(temporal(rows, keys, d, n, e, min(s), n+1), 'HISTORICAL')
            check(temporal(rows, keys, d, n+1, e, min(s), n+1), 'REJECT')
            check(temporal(rows[:-1], keys, d, n, e, min(s), n), 'HOLD')
    return dict(checks=sum(counts.values()), results=counts)
if __name__ == '__main__':
    print(json.dumps(run(), sort_keys=True))
