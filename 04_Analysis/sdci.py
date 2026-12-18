"""Reference scoring for one SDCI pilot dyad. Python 3.10+, standard library only."""
from __future__ import annotations

import argparse
import csv
from fractions import Fraction
import json
from pathlib import Path
import re
from typing import Iterable, TextIO

PARTNERS = ("A", "B")
DOMAINS = tuple(range(1, 13))
RATINGS = ("x1", "x2", "x3", "ideal", "guess_now", "guess_ideal")
HEADER = ("partner", "domain", *RATINGS)
MIN_MATCHED = 9
Rows = dict[tuple[str, int], dict[str, int | None]]
Scalar = int | Fraction


def read_answers(stream: TextIO) -> Rows:
    """Parse and validate the complete matrix. A blank rating is distinct from zero."""
    csv_rows = csv.reader(stream, strict=True)
    header = tuple(s.strip() for s in next(csv_rows, []))
    if header != HEADER:
        raise ValueError("Expected header " + ",".join(HEADER))
    data: Rows = {}
    for fields in csv_rows:
        line = csv_rows.line_num
        if not fields:
            continue
        if len(fields) != len(HEADER):
            raise ValueError(f"Line {line} must contain exactly {len(HEADER)} fields.")
        p, domain, *values = [s.strip() for s in fields]
        if p not in PARTNERS or not re.fullmatch(r"0?[1-9]|1[0-2]", domain):
            raise ValueError(f"Line {line} requires partner A or B and domain 1 through 12.")
        key = p, int(domain)
        if key in data:
            raise ValueError(f"Line {line} duplicates partner {p}, domain {domain}.")
        row = {}
        for name, value in zip(RATINGS, values):
            if value and not re.fullmatch(r"[0-9]|10", value):
                raise ValueError(f"Line {line} field {name} must be blank or an integer 0 through 10.")
            row[name] = int(value) if value else None
        data[key] = row
    missing = [f"{p}{d}" for p in PARTNERS for d in DOMAINS if (p, d) not in data]
    if missing:
        raise ValueError("Missing rows for " + ", ".join(missing))
    return data


def mean(values: Iterable[Scalar]) -> Fraction:
    seq = tuple(values)
    return sum(seq, Fraction()) / len(seq)


def domain_score(row: dict[str, int | None]) -> Fraction | None:
    observed = [row[key] for key in ("x1", "x2", "x3")]
    return None if None in observed else mean(observed)


def compare(x: Fraction | None, y: Fraction | None) -> dict:
    if x is None or y is None:
        return dict(A=x, B=y, pair=None, absolute_gap=None)
    return dict(A=x, B=y, pair=(x + y) / 2, absolute_gap=abs(x - y))


def auxiliary(data: Rows, partner: str) -> dict:
    other = "B" if partner == "A" else "A"

    def matched(left: str, right: str, target: str) -> list[tuple[int, int]]:
        pairs = [(data[partner, d][left], data[target, d][right]) for d in DOMAINS]
        return [(x, y) for x, y in pairs if x is not None and y is not None]

    def prediction(guess: str, reference: str) -> dict:
        pairs = matched(guess, reference, other)
        mae = mean(abs(x - y) for x, y in pairs) if len(pairs) >= MIN_MATCHED else None
        return dict(target=other, n=len(pairs), mae=mae,
                    ten_minus_mae=None if mae is None else 10 - mae)

    own = matched("x1", "ideal", partner)
    actual = ideal = signed = mae = fit = None
    if len(own) >= MIN_MATCHED:
        actual, ideal = (mean(pair[i] for pair in own) for i in (0, 1))
        signed = ideal - actual
        mae = mean(abs(x - y) for x, y in own)
        fit = 10 - mae
    return dict(own=dict(n=len(own), actual_x1=actual, ideal=ideal, signed_ideal_minus_actual=signed,
                         mean_absolute_mismatch=mae, fit=fit),
                predict_now=prediction("guess_now", "x1"),
                predict_ideal=prediction("guess_ideal", "ideal"))


def score(data: Rows) -> dict:
    """Score validated data. Keep exact rational values through the final operation."""
    domains = {d: compare(*(domain_score(data[p, d]) for p in PARTNERS)) for d in DOMAINS}
    individual = {}
    for p in PARTNERS:
        used = [d for d, r in domains.items() if r[p] is not None]
        value = mean(domains[d][p] for d in used) if len(used) >= MIN_MATCHED else None
        individual[p] = dict(n=len(used), domains=used, mean=value)
    shared = [d for d, r in domains.items() if r["pair"] is not None]
    eligible = len(shared) >= MIN_MATCHED
    means = [mean(domains[d][p] for d in shared) if eligible else None for p in PARTNERS]
    profile = compare(*means)
    profile["absolute_difference_of_means"] = profile.pop("absolute_gap")
    profile["mean_absolute_domain_gap"] = (
        mean(domains[d]["absolute_gap"] for d in shared) if eligible else None
    )
    return {
        "status": "Exploratory pilot. No norms or diagnostic interpretation.",
        "felt_closeness": domains[1].copy(),
        "individual": individual,
        "profile": dict(n=len(shared), shared_domains=shared, **profile),
        "domains": domains,
        "auxiliary": {p: auxiliary(data, p) for p in PARTNERS},
    }


def display(value: Fraction) -> str:
    """Round half away from zero at the second decimal, without binary floats."""
    hundredths, remainder = divmod(abs(value.numerator) * 100, value.denominator)
    if 2 * remainder >= value.denominator:
        hundredths += 1
    sign = "-" if value < 0 and hundredths else ""
    return f"{sign}{hundredths // 100}.{hundredths % 100:02d}"


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("input", type=Path, help="One UTF-8 CSV containing partners A and B")
    parser.add_argument("--exact", action="store_true", help="Show exact fractions in JSON strings")
    args = parser.parse_args()
    try:
        with args.input.open("r", encoding="utf-8-sig", newline="") as source:
            result = score(read_answers(source))
    except (OSError, ValueError, csv.Error) as exc:
        parser.error(str(exc))
    print(json.dumps(result, default=str if args.exact else display, indent=2))


if __name__ == "__main__":
    main()
