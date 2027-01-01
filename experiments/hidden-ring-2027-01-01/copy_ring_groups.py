"""Does the group search of hidden_ring.py find a ring that copies how honest accounts look one by one?
Made after VovkaBtelege's rule search (2027-01-01), whose rules miss this ring. The ring is hidden in the real crates.io links.
Ring: 60 accounts with 5 plain users each, each uses the next 2; 100 fakes, one opener each, each fake uses 1 to 5 other ring accounts.
OUT: links each ring account and fake makes to real packages (free for the ring). No real account uses the ring.
Input: as hidden_ring.py.   Run: python copy_ring_groups.py <cache folder> <OUT>   (the .out file holds OUT 0, then OUT 10)"""
import json, sys, numpy as np, networkx as nx
D=sys.argv[1]; OUT=int(sys.argv[2])
owners={int(k):frozenset(v) for k,v in json.load(open(D+"/owners.json")).items()}; ids={}
acc=lambda c: ids.setdefault(owners[c],len(ids))
R=np.array([(acc(s),acc(d)) for s,d,_ in np.load(D+"/edges.npy").tolist() if owners.get(s) and owners.get(d)]); R=R[R[:,0]!=R[:,1]]
n0=len(ids); NR,NF=60,100
for seed in range(1,6):
    r=np.random.default_rng(seed); E=[]; ring=[n0+i for i in range(NR)]; fk=[n0+NR+i for i in range(NF)]; pl=[n0+NR+NF+i for i in range(5*NR)]
    for i,p in enumerate(pl): E.append((p,ring[i//5]))
    for i in range(NR): E+=[(ring[i],ring[(i+1)%NR]),(ring[i],ring[(i+2)%NR])]
    for i,f in enumerate(fk):
        E.append((ring[i%NR],f))
        for q in r.choice([j for j in range(NR) if j!=i%NR],r.integers(1,6),replace=False): E.append((f,ring[q]))
    for a in ring+fk: E+=[(a,int(t)) for t in r.choice(R[:,1],OUT)]
    X=np.r_[R,np.array(E)]; n=n0+NR+NF+5*NR
    pair,c=np.unique(np.minimum(X[:,0],X[:,1]).astype(np.int64)*n+np.maximum(X[:,0],X[:,1]),return_counts=True)
    g=nx.Graph(); g.add_weighted_edges_from(zip((pair//n).tolist(),(pair%n).tolist(),c.tolist()))
    com=nx.community.louvain_communities(g,resolution=30,seed=seed); of=np.full(n,-1)
    for i,s in enumerate(com): of[list(s)]=i
    rec=np.bincount(of[X[:,1]],minlength=len(com)); ins=np.bincount(of[X[:,1]][of[X[:,0]]==of[X[:,1]]],minlength=len(com)); sh=ins/np.maximum(rec,1)
    real=np.bincount(of[:n0][of[:n0]>=0],minlength=len(com)); size=np.array([len(s) for s in com]); fake=size-real
    alarm=sh>0.9; mostly=fake>size/2
    print(f"out {OUT} seed {seed}: fakes in alarmed groups {sum(alarm[of[f]] and mostly[of[f]] for f in fk)}/100, ring accounts {sum(alarm[of[f]] and mostly[of[f]] for f in ring)}/60 | real groups of 30 to 500 alarmed {((alarm)&(~mostly)&(size>=30)&(size<=500)).sum()} of {((~mostly)&(size>=30)&(size<=500)).sum()} | groups with fakes: {len(set(of[fk]))}",flush=True)
