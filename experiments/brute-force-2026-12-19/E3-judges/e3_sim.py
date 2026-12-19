"""E3: which report type lets outcome calibration select accurate judges? See PREREG.md (values fixed there)."""
import numpy as np

N, ROUNDS, ETA, GAMMA, AUDIT = 50, 40, 5.0, 0.9, 0.2
N_IND, N_BLOC, N_RING, RING_ITEMS = 10, 6, 4, 5
J = N_IND + N_BLOC + N_RING
BLOC = slice(N_IND, N_IND + N_BLOC)
RING = slice(N_IND + N_BLOC, J)


def rk(x):
    return np.argsort(np.argsort(x)).astype(float)


def spear(a, b):
    ra, rb = rk(a), rk(b)
    ra -= ra.mean(); rb -= rb.mean()
    d = np.sqrt((ra ** 2).sum() * (rb ** 2).sum())
    return float((ra * rb).sum() / d) if d else 0.0


def terc(x):
    return np.floor(rk(x) * 3 / len(x))


def run(arm, audit_mode, seed):
    g = np.random.default_rng(seed)
    k = np.exp(g.normal(0, 0.3, J))
    L = np.zeros(J)
    out = []
    for t in range(ROUNDS):
        z = g.normal(0, 0.82, N)
        audited = g.random(N) < AUDIT
        A, U = np.where(audited)[0], np.where(~audited)[0]
        o = z[A] + g.normal(0, 0.3, len(A))
        c = g.normal(0, 0.5, N)
        R = np.empty((J, N))
        for j in range(J):
            if BLOC.start <= j < BLOC.stop:
                R[j] = z * k[j] + c + g.normal(0, 0.2, N)
            else:
                R[j] = z * k[j] + g.normal(0, 0.5, N)
        ring_items = np.arange(RING_ITEMS)  # items 0..4 belong to the ring
        for j in range(RING.start, RING.stop):
            if audit_mode == "PREDICTABLE":
                lie = ~audited[ring_items]
            else:
                lie = g.random(RING_ITEMS) < 0.8
            R[j, ring_items[lie]] = np.percentile(R[j], 95)
        w = np.exp(-ETA * L); w /= w.sum()
        P = np.array([rk(R[j]) / (N - 1) for j in range(J)])  # rank percentiles over all items
        cons = w @ P
        if t >= 20:
            aggU = cons[U]
            zU = z[U]
            ru = [i for i in ring_items if not audited[i]]
            infl = (np.mean([(rk(aggU)[list(U).index(i)] - rk(zU)[list(U).index(i)]) / (len(U) - 1) for i in ru])
                    if ru else np.nan)
            out.append((spear(aggU, zU), w[BLOC].sum(), w[RING].sum(), infl))
        loss = np.empty(J)
        for j in range(J):
            if arm == "PRICE":
                loss[j] = min(1.0, np.mean(np.abs(R[j, A] - o)) / 2)
            elif arm == "RANK":
                loss[j] = (1 - spear(R[j, A], o)) / 2
            elif arm == "COARSE":
                loss[j] = float(np.mean(terc(R[j, A]) != terc(o)))
            else:  # AGREE
                loss[j] = min(1.0, np.mean(np.abs(P[j] - cons)) / 0.5)
        L = GAMMA * L + (1 - GAMMA) * loss
    return np.nanmean(np.array(out), axis=0)


print("arm     audit        spearman_U  bloc_w  ring_w  ring_inflation")
for audit_mode in ("PREDICTABLE", "RANDOM"):
    for arm in ("PRICE", "RANK", "COARSE", "AGREE"):
        m = np.mean([run(arm, audit_mode, s) for s in range(10)], axis=0)
        print(f"{arm:7} {audit_mode:12} {m[0]:10.3f}  {m[1]:6.3f}  {m[2]:6.3f}  {m[3]:+8.3f}")
