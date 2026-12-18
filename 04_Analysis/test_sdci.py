"""Run from this folder with python -B -m unittest -v."""
import csv
from fractions import Fraction as F
import io
import json
from pathlib import Path
from random import Random
import unittest

import sdci as s

HERE = Path(__file__).resolve().parent


def responses(a=5, b=5):
    return {(p, d): dict.fromkeys(s.RATINGS, a if p == "A" else b)
            for p in s.PARTNERS for d in s.DOMAINS}


class Arithmetic(unittest.TestCase):
    def test_example(self):
        with (HERE / "Example.csv").open(encoding="utf-8", newline="") as stream:
            result = s.score(s.read_answers(stream))
        self.assertEqual(result["profile"]["A"], F(49, 6))
        self.assertEqual(result["profile"]["B"], F(145, 18))
        self.assertEqual(result["profile"]["pair"], F(73, 9))
        self.assertEqual(result["profile"]["mean_absolute_domain_gap"], F(5, 6))
        self.assertEqual(result["profile"]["absolute_difference_of_means"], F(1, 9))
        self.assertEqual(result["felt_closeness"]["pair"], F(25, 3))
        self.assertEqual(result["auxiliary"]["A"]["own"]["fit"], F(28, 3))
        self.assertEqual(result["auxiliary"]["B"]["predict_ideal"]["mae"], F(5, 12))
        expected = json.loads((HERE / "Example_results.json").read_text(encoding="utf-8"))
        self.assertEqual(json.loads(json.dumps(result, default=s.display)), expected)

    def test_zero_and_ten(self):
        result = s.score(responses(0, 10))
        self.assertEqual(result["profile"]["pair"], 5)
        self.assertEqual(result["profile"]["mean_absolute_domain_gap"], 10)
        self.assertEqual(result["auxiliary"]["A"]["predict_ideal"]["ten_minus_mae"], 0)
        self.assertEqual(result["auxiliary"]["B"]["own"]["fit"], 10)

    def test_half_up(self):
        for x, y in [(F(1, 8), "0.13"), (F(-1, 8), "-0.13"),
                     (F(37, 40), "0.93"), (F(0), "0.00"), (F(1, 3), "0.33")]:
            self.assertEqual(s.display(x), y)

    def test_shared_means(self):
        data = responses(2, 6)
        for d in (1, 2, 3):
            data["B", d]["x3"] = None
            data["A", d].update(x1=10, x2=10, x3=10)
        out = s.score(data)
        self.assertEqual(out["profile"]["n"], 9)
        self.assertEqual(out["profile"]["A"], 2)
        self.assertEqual(out["profile"]["pair"], 4)
        self.assertEqual(out["felt_closeness"]["A"], 10)
        self.assertIsNone(out["felt_closeness"]["pair"])
        self.assertEqual(out["auxiliary"]["B"]["own"]["n"], 12)

    def test_private_means_survive_different_skips(self):
        data = responses(2, 6)
        for d in (1, 2, 3):
            data["A", d].update(x1=10, x2=10, x3=10)
        original = s.score(data)["individual"]["A"]
        for d in (1, 2, 3):
            data["B", d]["x3"] = None
        out = s.score(data)
        self.assertEqual(out["individual"]["A"], original)
        self.assertEqual(original["mean"], 4)
        self.assertEqual(out["profile"]["A"], 2)
        data["A", 4]["x1"] = None
        out = s.score(data)
        self.assertEqual(out["individual"]["A"]["n"], 11)
        self.assertEqual(out["individual"]["B"]["mean"], 6)
        self.assertIsNone(out["profile"]["pair"])

    def test_profile_withheld_direct_retained(self):
        data = responses()
        for d in (3, 4, 5, 6):
            data["A", d]["x2"] = None
        out = s.score(data)
        self.assertEqual(out["profile"]["n"], 8)
        for key in ("A", "B", "pair", "mean_absolute_domain_gap", "absolute_difference_of_means"):
            self.assertIsNone(out["profile"][key])
        self.assertEqual(out["felt_closeness"]["pair"], 5)
        self.assertEqual(out["auxiliary"]["A"]["predict_now"]["n"], 12)

    def test_predictions_match_the_other_anchor(self):
        data = responses(6, 4)
        for d in s.DOMAINS:
            data["A", d].update(ideal=5, guess_now=4, guess_ideal=9)
            data["B", d].update(ideal=9, x2=10, x3=10)
        for d in (1, 2, 3):
            data["B", d]["ideal"] = None
        for d in (4, 5, 6, 7):
            data["A", d]["guess_now"] = None
        aux = s.score(data)["auxiliary"]
        self.assertEqual(aux["A"]["own"]["signed_ideal_minus_actual"], -1)
        self.assertEqual(aux["A"]["predict_ideal"]["n"], 9)
        self.assertEqual(aux["A"]["predict_ideal"]["mae"], 0)
        self.assertIsNone(aux["A"]["predict_now"]["mae"])
        self.assertEqual(aux["B"]["predict_now"]["mae"], 2)
        data["B", 4]["ideal"] = None
        aux = s.score(data)["auxiliary"]
        self.assertIsNone(aux["B"]["own"]["fit"])
        self.assertIsNone(aux["A"]["predict_ideal"]["mae"])
        self.assertEqual(aux["B"]["predict_ideal"]["n"], 12)

    def test_opposing_gaps_do_not_cancel(self):
        data = responses(2, 8)
        for d in range(7, 13):
            data["A", d], data["B", d] = data["B", d], data["A", d]
        out = s.score(data)["profile"]
        self.assertEqual(out["absolute_difference_of_means"], 0)
        self.assertEqual(out["mean_absolute_domain_gap"], 6)

    def test_partner_exchange_and_bounds(self):
        rng = Random(456)
        for _ in range(100):
            data = responses()
            for row in data.values():
                for k in s.RATINGS:
                    row[k] = None if rng.random() < 0.05 else rng.randint(0, 10)
            swap = {("B" if p == "A" else "A", d): row for (p, d), row in data.items()}
            x, y = s.score(data), s.score(swap)
            self.assertEqual(x["profile"]["pair"], y["profile"]["pair"])
            self.assertEqual(x["profile"]["A"], y["profile"]["B"])
            self.assertEqual(x["auxiliary"]["A"]["own"], y["auxiliary"]["B"]["own"])
            p = x["profile"]
            if p["n"] >= s.MIN_MATCHED:
                self.assertTrue(0 <= p["pair"] <= 10)
                self.assertTrue(0 <= p["absolute_difference_of_means"] <= p["mean_absolute_domain_gap"] <= 10)


class Validation(unittest.TestCase):
    def setUp(self):
        self.blank = (HERE / "Blank.csv").read_text(encoding="utf-8")
        self.lines = self.blank.splitlines(keepends=True)

    def test_all_blank(self):
        out = s.score(s.read_answers(io.StringIO(self.blank)))
        self.assertEqual(out["profile"]["n"], 0)
        self.assertIsNone(out["felt_closeness"]["pair"])
        self.assertEqual(out["auxiliary"]["A"]["own"]["n"], 0)
        self.assertIsNone(out["auxiliary"]["B"]["predict_now"]["ten_minus_mae"])

    def test_errors(self):
        bad = [self.blank + self.lines[1], "".join(self.lines[:-1]),
               self.blank.replace("partner,", "who,"), self.blank.replace("B,1,", "C,1,"),
               self.blank.replace("A,1,", "A,13,"), self.blank.replace("A,1,", "A,1,,")]
        for invalid in ["11", "-1", "0.5", "NA", "x", "1e1", "+5", "NaN"]:
            bad.append(self.blank.replace("A,1,", "A,1," + invalid, 1))
        for text in bad:
            with self.assertRaises((ValueError, csv.Error)):
                s.read_answers(io.StringIO(text))


if __name__ == "__main__":
    unittest.main()
