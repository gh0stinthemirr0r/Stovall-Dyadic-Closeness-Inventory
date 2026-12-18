"""Compare the shipped HTML calculations in Node with the Python reference."""
from pathlib import Path
from random import Random
from copy import deepcopy
from tempfile import TemporaryDirectory
import sys
import json

BASE = Path(__file__).resolve().parent
KIT = BASE.parents[1]
ANALYSIS = KIT / '04_Analysis'
APP = KIT / '01_Assessment' / 'SDCI.html'
sys.dont_write_bytecode = True
sys.path.insert(0, str(ANALYSIS))
import sdci

def rows(m):
    return {(p,j+1): dict(zip(sdci.RATINGS,row)) for p,part in zip("AB",m) for j,row in enumerate(part)}

def expected(matrix):
    score=sdci.score(rows(matrix))
    def fmt(x):
        return sdci.display(x) if x is not None else '—'
    p=score['profile']
    vals=[p['n'],*[fmt(p[f]) for f in ('A','B','pair','absolute_difference_of_means','mean_absolute_domain_gap')]]
    for d in score['domains'].values():
        vals.extend(fmt(d[x]) for x in ('A','B','pair','absolute_gap'))
    for k in 'AB':
        a=score['auxiliary'][k];o=a['own']
        vals.extend([o['n'],*[fmt(o[f]) for f in ('actual_x1','ideal','signed_ideal_minus_actual','mean_absolute_mismatch','fit')]])
        for t in ('predict_now','predict_ideal'):
            vals.extend([a[t]['n'], fmt(a[t]['mae']),fmt(a[t]['ten_minus_mae'])])
    for key in "AB":
        person=score["individual"][key]
        vals.extend([person["n"], fmt(person["mean"])])
    return vals

def parity(page,ex):
    rng=Random(101)
    mats=[ex]
    for a,b in [(0,0),(0,10),(10,10),(10,0),(None,None),(5,None)]:
        mats.append([[[v]*6 for i in range(12)] for v in [a,b]])
    for i in range(256):
        prob=[0,.01,.03,.05,.10,.20,.50,.9][i%8]
        m=[[[None if rng.random()<prob else rng.randint(0,10) for k in range(6)] for j in range(12)] for p in 'AB']
        mats.append(m)
    for n in range(13):
        m=deepcopy(ex)
        for j in range(n):
            m[j%2][j][1]=None
        mats.append(m)
    js=page.evaluate("""ms=>ms.map(m=>{let s=score(m),a=[s.n,...[s.a,s.b,s.pair,s.diff,s.gap].map(fmt)];
      for(let r of s.rows)a.push(...[r.a,r.b,r.pair,r.gap].map(fmt));
      for(let k of s.aux){let o=k.own;a.push(o.n,...[o.x,o.y,o.bias,o.mae,o.match].map(fmt));
         for(let p of [k.now,k.wish])a.push(p.n,fmt(p.mae),fmt(p.match))}for(let person of m){let row=personal(person);a.push(row.n,fmt(row.value))}return a})""",mats)
    assert len(mats) == len(js)
    for i,(m,actual) in enumerate(zip(mats,js)):
        exp=expected(m)
        assert exp==actual, (i,[(j,x,y) for j,(x,y) in enumerate(zip(exp,actual)) if x!=y])
    print(f'JavaScript vs Python parity PASS for {len(js)} matrices × {len(js[0])} checked fields',flush=True)

class NodeParity:
    def evaluate(self,script,matrices):
        import subprocess
        js=APP.read_text(encoding="utf-8").split("<script>")[1].split("</script>")[0]
        js="const document={querySelector:()=>null};"+js.rsplit("home();",1)[0]
        js+="console.log(JSON.stringify(("+script+")(JSON.parse(require('fs').readFileSync(0,'utf8')))));"
        with TemporaryDirectory() as directory:
            check = Path(directory) / "check.cjs"
            check.write_text(js, encoding="utf-8")
            result = subprocess.run(
                ["node", str(check)], input=json.dumps(matrices),
                encoding="utf-8", capture_output=True, check=True
            )
        return json.loads(result.stdout)


if __name__ == "__main__":
    with (ANALYSIS / "Example.csv").open(encoding="utf-8-sig", newline="") as f:
        x = sdci.read_answers(f)
    parity(NodeParity(), [[list(x[p, d].values()) for d in sdci.DOMAINS] for p in "AB"])
