"""Local signed qualification receipts; no restoration authority."""
from rsi133 import *
from cryptography.exceptions import InvalidSignature
TAG=b'RSI134/qualification\0'

def verify_signed(trusted,claim,sig):
    if type(claim) is not bytes or not 0<len(claim)<=4096 or type(sig) is not bytes or len(sig)!=64: return 'REJECT_FORMAT'
    try: trusted.verify(sig,TAG+claim)
    except InvalidSignature: return 'REJECT_SIGNATURE'
    return 'AUTHENTICATED'

def run():
    k=Ed25519PrivateKey.generate(); other=Ed25519PrivateKey.generate(); counts={}
    def check(got,want,label):
        assert got==want,(label,got,want)
        counts[label]=counts.get(label,0)+1
    for n in range(3):
        claim=json.dumps({'schema':'RSI132','start':n,'restoration':False},sort_keys=True,separators=(',',':')).encode()
        sig=k.sign(TAG+claim)
        check(verify_signed(k.public_key(),claim,sig),'AUTHENTICATED','authentic')
        check(verify_signed(other.public_key(),claim,sig),'REJECT_SIGNATURE','wrong_key')
        check(verify_signed(k.public_key(),claim+b' ',sig),'REJECT_SIGNATURE','changed_receipt')
        check(verify_signed(k.public_key(),claim,sig[:-1]+bytes([sig[-1]^1])),'REJECT_SIGNATURE','changed_signature')
        check(verify_signed(k.public_key(),claim,k.sign(b'other\0'+claim)),'REJECT_SIGNATURE','wrong_domain')
        check(verify_signed(k.public_key(),claim,sig[:-1]),'REJECT_FORMAT','truncation')
    prior=__import__('rsi133').run()
    return dict(checks=sum(counts.values()),counts=counts,prior_regression=prior)
if __name__=='__main__': print(json.dumps(run(),sort_keys=True))
