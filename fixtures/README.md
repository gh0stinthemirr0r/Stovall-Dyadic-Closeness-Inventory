# Fixtures

Everything in this folder is invented. Nothing here is a real response, and nothing real belongs here.

| File | What it is | Used by |
| --- | --- | --- |
| [`Fictional_A_v0.1.json`](Fictional_A_v0.1.json) and [`Fictional_B_v0.1.json`](Fictional_B_v0.1.json) | The fictional example pair, one file per person. The same answers as [`04_Analysis/Example.csv`](../04_Analysis/Example.csv) | The Rust and interface tests, the offline assessment's **Combine files** route and its flow check |
| [`Answer_v0.1.schema.json`](Answer_v0.1.schema.json) | The single-person answer file contract: the format marker and twelve ordered rows of six whole numbers from 0 to 10, or null | Reference for the offline assessment's saved files. The Rust core enforces the same shape |
| [`parity_cases.json`](parity_cases.json) | 97 synthetic answer sets with every field the reference scorer reports, as two-decimal displays and as exact fractions | The Rust parity test |
| [`make_parity_cases.py`](make_parity_cases.py) | Regenerates `parity_cases.json` from [`04_Analysis/sdci.py`](../04_Analysis/sdci.py) | Run by hand when the instrument or the reference scorer changes |

## The fictional pair

Each row is one topic in questionnaire order. The six numbers are the three experience ratings, then the three optional ratings about the first statement: my wish, my guess at my partner's experience and my guess at my partner's wish.

Scored together, the pair gives personal averages of 8.17 and 8.06, a matched profile of 8.11 and felt closeness of 8.33. The full expected output is in [`04_Analysis/Example_results.json`](../04_Analysis/Example_results.json).

## Regenerating the parity cases

From the repository root, with Python 3.10 or newer:

```sh
python -B fixtures/make_parity_cases.py
```

The script is deterministic. If the output changes, the reference scorer or the fictional pair changed, and the difference needs a review before it is committed.

An answer file is sensitive cleartext when it holds real answers. Keep real ones out of this repository. The [ignore rules](../.gitignore) cover the usual file names, but they cannot protect a file saved over one of these.
