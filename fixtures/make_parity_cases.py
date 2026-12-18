"""Generate synthetic parity cases from the reference scorer.

Run from the repository root with Python 3.10 or newer:

    python -B fixtures/make_parity_cases.py

It imports `04_Analysis/sdci.py`, scores invented answer sets and writes
`fixtures/parity_cases.json`. The Rust core compares every field of every case
in both display and exact modes, so the test suite needs no Python at run
time. All inputs are fictional or random. Nothing here is a real response.
"""
from __future__ import annotations

from fractions import Fraction
import json
from pathlib import Path
import random
import sys

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "04_Analysis"))

import sdci  # noqa: E402

RATINGS = sdci.RATINGS
Matrix = list[list[int | None]]


def rows_from(a: Matrix, b: Matrix) -> sdci.Rows:
    data: sdci.Rows = {}
    for partner, matrix in (("A", a), ("B", b)):
        for domain, row in enumerate(matrix, start=1):
            data[partner, domain] = dict(zip(RATINGS, row))
    return data


def flatten(result: dict) -> list:
    """Every reported field in one fixed order. KEYS documents that order."""
    out: list = []
    felt = result["felt_closeness"]
    out += [felt["A"], felt["B"], felt["pair"], felt["absolute_gap"]]
    for p in ("A", "B"):
        one = result["individual"][p]
        out += [one["n"], one["domains"], one["mean"]]
    prof = result["profile"]
    out += [prof["n"], prof["shared_domains"], prof["A"], prof["B"], prof["pair"],
            prof["absolute_difference_of_means"], prof["mean_absolute_domain_gap"]]
    for d in sdci.DOMAINS:
        dom = result["domains"][d]
        out += [dom["A"], dom["B"], dom["pair"], dom["absolute_gap"]]
    for p in ("A", "B"):
        aux = result["auxiliary"][p]
        own = aux["own"]
        out += [own["n"], own["actual_x1"], own["ideal"], own["signed_ideal_minus_actual"],
                own["mean_absolute_mismatch"], own["fit"]]
        for key in ("predict_now", "predict_ideal"):
            out += [aux[key]["n"], aux[key]["mae"], aux[key]["ten_minus_mae"]]
    return out


KEYS: list[str] = (
    ["felt.a", "felt.b", "felt.pair", "felt.gap"]
    + [f"individual.{p}.{k}" for p in "ab" for k in ("n", "domains", "mean")]
    + ["profile.n", "profile.shared", "profile.a", "profile.b", "profile.pair",
       "profile.difference_of_means", "profile.mean_domain_gap"]
    + [f"domain.{d}.{k}" for d in sdci.DOMAINS for k in ("a", "b", "pair", "gap")]
    + [f"aux.{p}.{k}" for p in "ab"
       for k in ("own.n", "own.actual", "own.ideal", "own.signed", "own.mismatch", "own.fit",
                 "now.n", "now.mae", "now.match", "ideal.n", "ideal.mae", "ideal.match")]
)


def render(values: list, exact: bool) -> list:
    def one(value):
        if isinstance(value, Fraction):
            return str(value) if exact else sdci.display(value)
        return value
    return [one(v) for v in values]


def fictional(name: str) -> Matrix:
    return json.loads((ROOT / "fixtures" / name).read_text(encoding="utf-8"))["ratings"]


def constant(value: int | None) -> Matrix:
    return [[value] * 6 for _ in range(12)]


def without(matrix: Matrix, domains: list[int], slots: list[int]) -> Matrix:
    copy = [row[:] for row in matrix]
    for d in domains:
        for s in slots:
            copy[d - 1][s] = None
    return copy


def random_matrix(rng: random.Random, missing: float, low: int, high: int) -> Matrix:
    return [[None if rng.random() < missing else rng.randint(low, high) for _ in range(6)]
            for _ in range(12)]


def cases() -> list[tuple[str, Matrix, Matrix]]:
    a, b = fictional("Fictional_A_v0.1.json"), fictional("Fictional_B_v0.1.json")
    named: list[tuple[str, Matrix, Matrix]] = [
        ("fictional pair", a, b),
        ("fictional pair, roles swapped", b, a),
        ("all blank", constant(None), constant(None)),
        ("all zero", constant(0), constant(0)),
        ("all ten", constant(10), constant(10)),
        ("zero against ten", constant(0), constant(10)),
        ("A complete, B blank", a, constant(None)),
        ("nine shared: B drops x3 in topics 1-3", a, without(b, [1, 2, 3], [2])),
        ("eight shared: B drops x3 in topics 1-4", a, without(b, [1, 2, 3, 4], [2])),
        ("unequal personal coverage", without(a, [7, 11], [0, 1, 2]), without(b, [2], [1])),
        ("missing topic 1 for A", without(a, [1], [0]), b),
        ("first statements only", without(a, list(range(1, 13)), [1, 2]), b),
        ("one prediction short of nine", without(a, [1, 2, 3, 4], [4]), b),
        ("no wishes or guesses", without(a, list(range(1, 13)), [3, 4, 5]),
         without(b, list(range(1, 13)), [3, 4, 5])),
        # Opposite differences cancel in the means and survive in the topic gap.
        ("opposite halves", [[10] * 6] * 6 + [[6] * 6] * 6, [[6] * 6] * 6 + [[10] * 6] * 6),
        # Signed gaps on both sides of zero, including halves that round away from zero.
        ("negative wish gaps", [[9, 9, 9, 8, 9, 8]] * 12, [[8, 8, 8, 9, 8, 9]] * 12),
        ("half ties", [[1, 0, 0, 0, 1, 0]] * 3 + [[0, 0, 0, 1, 0, 1]] * 5 + [[1, 1, 0, 0, 0, 0]] * 4,
         [[0, 0, 1, 1, 0, 0]] * 8 + [[0, 1, 1, 0, 1, 1]] * 4),
    ]
    rng = random.Random(20261217)
    for index in range(80):
        missing = (0.0, 0.03, 0.08, 0.15, 0.3)[index % 5]
        low, high = ((0, 10), (6, 10), (0, 4), (4, 6))[index % 4]
        named.append((f"random {index + 1:02d}",
                      random_matrix(rng, missing, low, high),
                      random_matrix(rng, missing, low, high)))
    return named


def main() -> None:
    output = []
    for name, a, b in cases():
        values = flatten(sdci.score(rows_from(a, b)))
        assert len(values) == len(KEYS)
        output.append({"name": name, "a": a, "b": b,
                       "display": render(values, exact=False),
                       "exact": render(values, exact=True)})
    target = ROOT / "fixtures" / "parity_cases.json"
    payload = {"source": "04_Analysis/sdci.py", "note": "Synthetic inputs only.",
               "keys": KEYS, "cases": output}
    target.write_text(json.dumps(payload, separators=(",", ":")) + "\n", encoding="utf-8")
    print(f"{len(output)} cases, {len(KEYS)} fields each -> {target.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
