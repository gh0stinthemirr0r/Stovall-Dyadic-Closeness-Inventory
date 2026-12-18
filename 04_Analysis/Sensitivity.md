# How sensitive are the scores?

**Synthetic exercise only.** Seed 1729, 3,000 invented dyads, 12 domains, 3 observed ratings per partner and domain. No humans, recruitment, clinical claims or norms. The study checks arithmetic behavior under chosen assumptions. It cannot validate the instrument.

## Alternative ways to combine partners

For each domain, combine the two means using an arithmetic mean, geometric mean, harmonic mean or the lower value. Average the resulting 12 numbers. Only the arithmetic column implements the pilot score. For the harmonic calculation, two zeros give zero by convention.

| Hypothetical case | Arithmetic | Geometric | Harmonic | Lower |
|---|---:|---:|---:|---:|
| Both give 8 throughout | 8.000 | 8.000 | 8.000 | 8.000 |
| A gives 10 and B gives 6 throughout | 8.000 | 7.746 | 7.500 | 6.000 |
| 10 and 6, swapping partners halfway | 8.000 | 7.746 | 7.500 | 6.000 |
| Both give 9 except one domain at 10 and 0 | 8.667 | 8.250 | 8.250 | 8.250 |
| Both give 9 except one domain at 0 and 0 | 8.250 | 8.250 | 8.250 | 8.250 |
| Mean across generated full profiles | 6.444 | 6.369 | 6.303 | 5.760 |

Alternating who gives the lower value can leave both partners with the same profile mean despite a four-point gap on every domain. Even the lower-value rule can conceal a domain where both report zero. Keep both partners’ domain values visible. No averaging method settles whether a specific situation matters to either partner.

## What if answers are missing?

A summary requires at least 9 shared complete domains. Each domain needs all six observed ratings. If omissions are independent at probability p, the probability that a domain survives is (1 − p)⁶. In the selective case, each rating of 4 or less has an 18% omission probability and other ratings have a 1% probability. Shifts compare a retained dyad with its own complete score, with positive values indicating an increase. Units are points out of 10.

| Omission model | Retained dyads | Retained % | Mean shift | Mean absolute shift |
|---|---:|---:|---:|---:|
| 2% independent | 2873 | 95.8% | +0.002 | 0.086 |
| 5% independent | 1811 | 60.4% | -0.006 | 0.135 |
| 1% higher ratings, 18% low | 2134 | 71.1% | +0.120 | 0.147 |

Selective omissions can raise retained scores and change which dyads qualify. These shifts exclude suppressed cases. They describe sensitivity under these assumptions and cannot estimate real-world bias. Do not pressure people to fill missing answers. Compare patterns of missing domains and test alternative reporting thresholds in a future pilot.

## Generating assumptions

Each score starts with one shared dyad draw with mean 6.5 and standard deviation 1.6. Add independent zero-mean normal effects for partner (SD 0.85), shared domain (1.15), partner within domain (0.85), and item (0.90). The shared draw is also normal. Round to nearest integer and clamp at 0 and 10. Auxiliary responses are left blank. The assumptions are illustrative and were chosen without fitting observations. The model does not address retest stability, cultural variation, response styles, empirical factor structure or prediction.

Run `python -B simulate.py` to reproduce the tables. Only the synthetic analysis is rounded to three decimals for small differences. The reference report uses two decimals.
