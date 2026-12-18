# SDCI scoring reference

Use this folder to audit the pilot arithmetic independently of the interactive questionnaire. The Python code needs version 3.10 or later and the standard library. It runs locally, reads one CSV, and prints a report without transmitting responses or writing a database. **The CSV and any report you save contain sensitive information in plain text.** Use a private device and share only what both partners agree to share.

## Run the example

Open a terminal in this folder. On Windows, replace `python` with `py -3` if needed. On macOS or Linux the command may be `python3`.

```text
python -B sdci.py Example.csv
python -B sdci.py Example.csv --exact
python -B -m unittest -v
python -B simulate.py
```

The first command prints the report shown in `Example_results.json`. The example is fictional. The second displays unrounded fractions. The tests check valid and invalid data, missingness, direction, partner exchange, bounds, rounding, cancellation and the example. The final command reproduces `Sensitivity.md` using 3,000 invented dyads. The reference run used CPython 3.12.16. Small differences in simulated results are possible across Python implementations.

## Enter a new pair

1. Copy `Blank.csv` to `Responses.csv` in a private location. Use one file per pair and time point. Only combine answers with permission from both partners.
2. Keep the comma-separated UTF-8 header, the 24 A/B and domain combinations, and the field order unchanged. The rows can appear in any order. Leave missing or skipped ratings blank, including any inapplicable domain. Enter 0 only if it was selected.
3. Run `python -B sdci.py Responses.csv`. Use a quoted path if the file lives elsewhere. Only save a copy if both partners agree. Terminal scrollback may persist.

| Field | Meaning |
|---|---|
| partner | A or B. Roles are interchangeable. |
| domain | Question block number 1–12. |
| x1 | The respondent’s current rating on the first statement in the block. |
| x2, x3 | Current ratings on the second and third statements. |
| ideal | How the respondent would like to rate the first statement. |
| guess_now | The respondent's estimate of the other person's x1 rating. |
| guess_ideal | The respondent's estimate of the other person's ideal rating. |

Each rating uses a whole number from 0 to 10 or a blank. The reader accepts a UTF-8 byte order mark, surrounding whitespace and zero-padded single-digit domain identifiers. Omitted rows, duplicate rows, unexpected fields and invalid values cause a parsing error. The reader can check format but cannot catch valid values entered in the wrong column.

## Read the report

- **Felt closeness** uses only domain 1. It stands on its own even if fewer than nine other domains are available. A missing rating within the domain suppresses that respondent’s domain mean and the corresponding pair calculation.
- **Individual** uses each person’s own complete sections, with a minimum of nine. The result is independent of what their partner completes.
- **Matched profile** uses domains with all three observed items available for each partner. Each matched average uses the identical shared subset. The pair mean gives each partner equal weight. All headline profile measures require at least nine shared domains. The domain list accompanies the count. A respondent’s matched profile may therefore change if the other partner skips a domain.
- **Gaps** answer two different questions. The absolute difference of means compares the two matched averages. The mean absolute domain gap averages the unsigned domain differences. Opposing differences can cancel in the first measure. Read both with the individual domains. A small difference alone says nothing about the level of either score.
- **Own** matches each person's x1 and ideal. A positive signed difference means a higher rating was wanted on average. Fit is 10 minus the mean absolute discrepancy. This describes correspondence between ratings, not whether the relationship fulfills a person's needs.
- **Predictions** match a person's guesses against the other partner's own x1 or ideal. MAE means mean absolute error in points. The complementary score is 10 minus MAE. An exact guess can arise from similar preferences or chance. Do not infer knowledge or intentions from this score alone.
- **Coverage** for own, predict_now and predict_ideal is calculated independently. Each requires at least nine valid matches, even when the profile has fewer than nine shared domains. A count is always shown. Missing x2 or x3 can suppress a domain while leaving all auxiliary comparisons possible.

The nine-domain rule and equal weighting are provisional design choices. No aggregation rule overrides concerns raised in individual answers. Scores do not assign blame, establish safety, compare couples, diagnose a problem or forecast a breakup.

## For researchers

The Python API accepts validated answers via `score(read_answers(stream))`. It retains exact rational arithmetic. JSON keeps counts and domain numbers as integers, missing estimates as `null`, and scores as decimal strings rounded half up to two places. With `--exact`, score strings instead contain exact integer or fractional values. Avoid calculating new summaries from rounded display values. The example's two printed personal means average to 8.115, while the unrounded pair result is 73/9, displayed as 8.11.

No auxiliary statistic is included in the profile. Longitudinal comparisons require inspecting the same domains and coverage at both times. A numerical change has no established threshold for meaningful improvement or deterioration.
