"""Exploratory pilot, 2027-01-02: does "the brain with vs without the contribution" pay a copy?
Setting: EXP-17's brain and bandit (K=8 contexts, 2 actions), Cadence 0.101.0. Not pre-registered in the lab, no verdict weight.
Lessons: O1 teaches the right answers on contexts 0-3. C repeats O1 (a copy, any wording). O2 teaches contexts 4-7 (new work).
N is a lesson of the same length on contexts 0-3 with coin-flip rewards (knows nothing).
PREDICTIONS, written before running:
 P1 O1 on a fresh brain is paid clearly above zero.
 P2 At the long lesson a copy after O1 adds about nothing (within .05); at a short lesson it still adds something, because repeating helps.
 P3 O2 after O1 is paid about as much as O1 was (new work is not punished for being second).
 P4 Scored as "remove it and see", the original falls to about zero as soon as a copy exists.
"""
import os, sys, tempfile
for v in ("OMP_NUM_THREADS","OPENBLAS_NUM_THREADS","MKL_NUM_THREADS"): os.environ[v]="1"
import numpy as np
from multiprocessing import Pool
K=8
def work(a):
    s,L=a
    from cadence import Brain, ArousalConfig
    oh=lambda c: np.eye(K)[[c]]
    rng=np.random.default_rng(700_000+s)
    while True:
        T=rng.integers(0,2,size=K)
        if 0<T[:4].sum()<4 and 0<T[4:].sum()<4: break
    def ev(b):
        h=np.zeros(K)
        for c in range(K):
            b.reset(); h[c]=int(np.asarray(b.act(oh(c),greedy=True)).reshape(-1)[0])==T[c]
        b.reset(); return h.mean()
    def teach(b,ctxs,kind,seed):
        r=np.random.default_rng(seed); rew=None
        for t in range(L):
            c=ctxs[t%len(ctxs)]
            x=b.live(oh(c)) if rew is None else b.live(oh(c),reward=rew,done=np.array([True]))
            x=int(np.asarray(x).reshape(-1)[0])
            good=(x==T[c]) if kind=="T" else r.random()<.5
            rew=np.array([1.0 if good else -1.0])
        b.reset()
    d=tempfile.mkdtemp(prefix="cp0102_")
    b=Brain.compose(inputs=K,actions=2,modules=(16,8),seed=s,arousal=ArousalConfig())
    s0=b.save(os.path.join(d,"s0"))
    A,B=[0,1,2,3],[4,5,6,7]
    def run(snap,ctxs,kind,seed,name=None):
        q=Brain.load(snap); teach(q,ctxs,kind,seed); v=ev(q)
        return v,(q.save(os.path.join(d,name)) if name else None)
    fresh=ev(Brain.load(s0))
    o1,S1=run(s0,A,"T",1,"o1"); n,SN=run(s0,A,"N",2,"n")
    o1c,_=run(S1,A,"T",3); o1n,_=run(S1,A,"N",4); o1o2,_=run(S1,B,"T",5); nc,_=run(SN,A,"T",3)
    c_only,_=run(s0,A,"T",3)
    return (L,s,fresh,o1,n,o1c,o1n,o1o2,nc,c_only)
if __name__=="__main__":
    seeds=int(sys.argv[1]); Ls=[int(x) for x in sys.argv[2].split(",")]
    with Pool(5) as p: R=np.array(p.map(work,[(s,L) for L in Ls for s in range(seeds)],chunksize=1),float)
    np.save("copy_pilot.npy",R)
    def m(x): return f"{x.mean():+.3f} (se {x.std(ddof=1)/len(x)**.5:.3f})"
    for L in Ls:
        r=R[R[:,0]==L]; _,_,fr,o1,n,o1c,o1n,o1o2,nc,co=r.T
        print(f"\nlesson {L}, {len(r)} brains; accuracy: fresh {fr.mean():.3f} O1 {o1.mean():.3f} N {n.mean():.3f} O1+copy {o1c.mean():.3f} O1+N {o1n.mean():.3f} O1+O2 {o1o2.mean():.3f}")
        print("  first work, vs knows-nothing lesson   ",m(o1-n))
        print("  copy after it, vs no extra lesson     ",m(o1c-o1))
        print("  copy after it, vs knows-nothing lesson",m(o1c-o1n))
        print("  new work after it, vs no extra lesson ",m(o1o2-o1))
        print("  original, 'remove it and see', no copy",m(o1-fr))
        print("  original, 'remove it and see', copied ",m(o1c-co))
