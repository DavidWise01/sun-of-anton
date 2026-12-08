"""One SOA Tensor facade; inherited engines remain canonical."""
from pathlib import Path
from ie_journal import GENESIS,sync_dir
from ie_highwater import advance,decode,seal,SIZE
from ie_rolling import append as execute
from ie_epoch import admit,rotate
from ie_witness import attest
import os
ENVELOPE="{{ i [[ Tensor (( ... )) ]] }}"
class Tensor:
    def __init__(self,envelope,base,root,root_id,pa,ea,pb,eb):
        if envelope!=ENVELOPE: raise ValueError("Tensor envelope")
        self.base=Path(base)
        self.paths=tuple(self.base/x for x in ("source","primary","witness-a","witness-b","highwater"))
        if len({p.resolve() for p in self.paths})!=5: raise ValueError("Tensor archive separation")
        for p in self.paths:
            if not p.is_dir(): raise ValueError("Tensor archive missing")
        self.root,self.root_id,self.pa,self.ea,self.pb,self.eb=root,root_id,pa,ea,pb,eb
    def execute(self,head,initial,orders,n,coordinate,*,binary=None):
        return execute(self.paths[0],head,initial,orders,n,coordinate,binary=binary)
    def execute_mirrored(self,initial,orders,coordinate,prior,expected_sha,*,binary=None):
        from soa_mirrored import execute_mirrored
        return execute_mirrored(initial,orders,coordinate,prior,expected_sha,binary=binary)
    def retain_mirrored(self,head,initial,orders,coordinate,*,binary=None):
        from soa_mirror_journal import append
        p=self.base/"mirrored"
        if p.resolve() in {x.resolve() for x in self.paths}: raise ValueError("mirrored archive separation")
        return append(p,head,initial,orders,coordinate,binary=binary)
    def retain_mirrored_indexed(self,head,index,expected,initial,orders,coordinate,*,binary=None):
        from soa_mirror_index import append
        p=self.base/"mirrored"
        if p.resolve() in {x.resolve() for x in self.paths}: raise ValueError("mirrored archive separation")
        return append(p,head,index,expected,initial,orders,coordinate,binary=binary)
    def retain_mirrored_rolling(self,head,initial,orders,coordinate,*,binary=None):
        from soa_mirror_rolling import append
        p=self.base/"mirrored-rolling"
        if p.resolve() in {x.resolve() for x in (*self.paths,self.base/"mirrored")}: raise ValueError("rolling archive separation")
        return append(p,head,initial,orders,coordinate,binary=binary)
    def qualify_mirrored_checkpoint(self,head,*,binary=None):
        from soa_mirror_checkpoint import qualify
        return qualify(self.base/"mirrored-rolling",head,binary=binary)
    def continue_mirrored_checkpoint(self,checkpoint,expected,head,*,binary=None):
        from soa_mirror_checkpoint import continue_from
        return continue_from(self.base/"mirrored-rolling",checkpoint,expected,head,binary=binary)
    def admit_mirrored(self,head,source_head,*,binary=None):
        from soa_mirror_custody import append
        p=self.base/"mirrored-custody"
        if p.resolve() in {x.resolve() for x in (*self.paths,self.base/"mirrored",self.base/"mirrored-rolling")}: raise ValueError("mirrored custody separation")
        return append(p,self.base/"mirrored-rolling",head,source_head,binary=binary)
    def admit(self,head,source_head,private,*,binary=None):
        return admit(self.paths[1],self.paths[0],self.root,self.root_id,head,source_head,private,binary=binary)
    def rotate(self,head,new,old_private,new_private):
        return rotate(self.paths[1],self.root,self.root_id,head,new,old_private,new_private)
    def witness(self,slot,primary_head,head,private):
        if type(slot) is not int or slot not in (0,1): raise ValueError("Tensor witness slot")
        pub,enrolled=((self.pa,self.ea),(self.pb,self.eb))[slot]
        return attest(self.paths[2+slot],self.paths[1],self.root,self.root_id,primary_head,head,pub,enrolled,private)
    def inspect(self,expected,*,locked=False):
        p=self.paths[4];names=sorted(x.name for x in p.iterdir())
        if locked:
            if "writer.lock" not in names: raise ValueError("lock absent")
            names.remove("writer.lock")
        if len(names)>1024: raise ValueError("capacity")
        tip=GENESIS;previous=None;old=(0,0,0,0)
        for name in names:
            with (p/name).open("rb") as f: raw=f.read(SIZE+1)
            nums,heads=decode(raw,seal(raw))
            if name!=f"{nums[0]:04d}.highwater" or heads[-1]!=tip or any(a<=b for a,b in zip(nums,old)):
                raise ValueError("Tensor highwater ancestry")
            if heads[4:7]!=(self.root_id,self.ea,self.eb): raise ValueError("Tensor enrollment")
            old=nums;tip=seal(raw);previous=raw
        if tip!=expected: raise ValueError("Tensor retained head")
        return previous
    def finalize(self,expected,primary_head,ha,hb):
        p=self.paths[4];lock=p/"writer.lock";stage=p/"staged"
        fd=os.open(lock,os.O_CREAT|os.O_EXCL|os.O_WRONLY,0o600);os.close(fd)
        staged=False
        try:
            previous=self.inspect(expected,locked=True)
            raw,digest=advance(self.paths[1],self.root,self.root_id,primary_head,self.paths[2],ha,self.pa,self.ea,self.paths[3],hb,self.pb,self.eb,previous,expected)
            nums,_=decode(raw,digest)
            target=p/f"{nums[0]:04d}.highwater"
            with stage.open("xb") as f:
                staged=True;f.write(raw);f.flush();os.fsync(f.fileno())
            sync_dir(p);os.link(stage,target);sync_dir(p)
            if target.read_bytes()!=raw: raise ValueError("Tensor readback")
            stage.unlink();sync_dir(p);staged=False
            return digest
        finally:
            if not staged:
                lock.unlink();sync_dir(p)
