"""Synthetic arithmetic and missingness checks. No real responses. Prints Markdown."""
import math
from random import Random
from statistics import fmean

from sdci import DOMAINS, PARTNERS, MIN_MATCHED, score

SEED = 1729
N = 3000
rng = Random(SEED)


def generate():
    base = rng.gauss(6.5, 1.6)
    offset = {p: rng.gauss(0, 0.85) for p in PARTNERS}
    data = {}
    for d in DOMAINS:
        shared = base + rng.gauss(0, 1.15)
        for p in PARTNERS:
            center = shared + offset[p] + rng.gauss(0, 0.85)
            values = [max(0, min(10, round(rng.gauss(center, 0.9)))) for _ in range(3)]
            data[p, d] = dict(x1=values[0], x2=values[1], x3=values[2],
                              ideal=None, guess_now=None, guess_ideal=None)
    return data


def mask(data, rate, selective):
    revised = {key: row.copy() for key, row in data.items()}
    for row in revised.values():
        for var in ("x1", "x2", "x3"):
            probability = 0.18 if selective and row[var] <= 4 else rate
            if rng.random() < probability:
                row[var] = None
    return revised


def aggregate(pairs):
    return (
        fmean((x + y) / 2 for x, y in pairs),
        fmean(math.sqrt(x * y) for x, y in pairs),
        fmean(2 * x * y / (x + y) if x + y else 0 for x, y in pairs),
        fmean(min(x, y) for x, y in pairs),
    )


def summary_row(label, values):
    print("| " + label + " | " + " | ".join(f"{v:.3f}" for v in values) + " |")


def main():
    print("# How sensitive are the scores?")
    print()
    print(f"**Synthetic exercise only.** Seed {SEED}, {N:,} invented dyads, 12 domains, "
          "3 observed ratings per partner and domain. No humans, recruitment, clinical claims or norms. "
          "The study checks arithmetic behavior under chosen assumptions. It cannot validate the instrument.")
    print()
    print("## Alternative ways to combine partners")
    print()
    print("For each domain, combine the two means using an arithmetic mean, geometric mean, "
          "harmonic mean or the lower value. Average the resulting 12 numbers. Only the arithmetic "
          "column implements the pilot score. For the harmonic calculation, two zeros give zero by convention.")
    print()
    print("| Hypothetical case | Arithmetic | Geometric | Harmonic | Lower |")
    print("|---|---:|---:|---:|---:|")
    summary_row("Both give 8 throughout", aggregate([(8, 8)] * 12))
    summary_row("A gives 10 and B gives 6 throughout", aggregate([(10, 6)] * 12))
    summary_row("10 and 6, swapping partners halfway", aggregate([(10, 6), (6, 10)] * 6))
    summary_row("Both give 9 except one domain at 10 and 0", aggregate([(9, 9)] * 11 + [(10, 0)]))
    summary_row("Both give 9 except one domain at 0 and 0", aggregate([(9, 9)] * 11 + [(0, 0)]))
    cases = [("2% independent", 0.02, False), ("5% independent", 0.05, False),
             ("1% higher ratings, 18% low", 0.01, True)]
    alternatives = []
    changes = {name: [] for name, _, _ in cases}
    for _ in range(N):
        data = generate()
        full = score(data)
        reference = float(full["profile"]["pair"])
        pairs = [(float(r["A"]), float(r["B"])) for r in full["domains"].values()]
        alternatives.append(aggregate(pairs))
        assert math.isclose(alternatives[-1][0], reference, abs_tol=1e-12)
        for name, rate, selective in cases:
            revised = score(mask(data, rate, selective))["profile"]["pair"]
            if revised is not None:
                changes[name].append(float(revised) - reference)
    summary_row("Mean across generated full profiles", map(fmean, zip(*alternatives)))
    print()
    print("Alternating who gives the lower value can leave both partners with the same profile mean "
          "despite a four-point gap on every domain. Even the lower-value rule can conceal a domain "
          "where both report zero. Keep both partners’ domain values visible. No averaging method "
          "settles whether a specific situation matters to either partner.")
    print()
    print("## What if answers are missing?")
    print()
    print(f"A summary requires at least {MIN_MATCHED} shared complete domains. Each domain needs all six "
          "observed ratings. If omissions are independent at probability p, the probability that a domain "
          "survives is (1 − p)⁶. In the selective case, each rating of 4 or less has an 18% omission "
          "probability and other ratings have a 1% probability. Shifts compare a retained dyad with "
          "its own complete score, with positive values indicating an increase. Units are points out of 10.")
    print()
    print("| Omission model | Retained dyads | Retained % | Mean shift | Mean absolute shift |")
    print("|---|---:|---:|---:|---:|")
    for name, _, _ in cases:
        c = changes[name]
        if c:
            print(f"| {name} | {len(c)} | {100 * len(c)/N:.1f}% | {fmean(c):+.3f} | {fmean(map(abs, c)):.3f} |")
        else:
            print(f"| {name} | 0 | 0% | — | — |")
    print()
    print("Selective omissions can raise retained scores and change which dyads qualify. These shifts "
          "exclude suppressed cases. They describe sensitivity under these assumptions and cannot estimate "
          "real-world bias. Do not pressure people to fill missing answers. Compare patterns of missing "
          "domains and test alternative reporting thresholds in a future pilot.")
    print()
    print("## Generating assumptions")
    print()
    print("Each score starts with one shared dyad draw with mean 6.5 and standard deviation 1.6. "
          "Add independent zero-mean normal effects for partner (SD 0.85), shared domain (1.15), "
          "partner within domain (0.85), and item (0.90). The shared draw is also normal. Round to "
          "nearest integer and clamp at 0 and 10. Auxiliary responses are left blank. The assumptions "
          "are illustrative and were chosen without fitting observations. The model does not address "
          "retest stability, cultural variation, response styles, empirical factor structure or prediction.")
    print()
    print("Run `python -B simulate.py` to reproduce the tables. Only the synthetic analysis is rounded "
          "to three decimals for small differences. The reference report uses two decimals.")


if __name__ == "__main__":
    main()
