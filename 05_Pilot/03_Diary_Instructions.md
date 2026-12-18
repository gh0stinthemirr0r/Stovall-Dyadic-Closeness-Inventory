# Daily connection diary

**Proposed research measure for review.** This item has no established psychometric properties. It supplies a separately collected self-report for a future study. The same participant answers both instruments, so this comparison remains vulnerable to shared reporting bias. The home exercise does not require a diary.

## Candidate evening prompts

Use the same local evening window each day. Present only today’s questions in a private, reviewed collection system. Hide past entries, scores and the partner’s responses. Never ask participants to send a spreadsheet.

1. **Looking back over today, how strong was the bond you felt with your partner?** Choose one whole number from 0 (I felt no bond today) to 10 (I felt a very strong bond today), or skip. Answer even on days apart if you wish.
2. **Was there a practical chance to be in touch today, in person or at a distance?** Choose Yes, No, Unsure or Skip. You can have a chance to be in touch and choose not to use it.

The two questions are independent. Answering No to the second question leaves the first rating entirely up to the participant.

## Blank analyst template

[03_Daily_Diary.csv](03_Daily_Diary.csv) has 84 scheduled rows for one participant. All response cells are blank. For a single-window pilot, use rows with window 1 only. Duplicate the schedule under a new random code for each participant inside the approved study system. The couple linkage table stays separate.

| Field | Encoding |
|---|---|
| participant_code | Random study code stored as text. No names, initials, contact details or embedded pair identifiers. |
| study_day | Integer 1–84 from the scheduled start. A missed day keeps its original row. |
| window | 1 for days 1–28, 2 for days 29–56, 3 for days 57–84. |
| connection_0_10 | Whole number 0–10 or blank. A recorded zero is valid. |
| contact_opportunity | Y, N, U for yes, no, unsure, or blank for no response. |

Do not add free text. Flag invalid codes, out-of-range values and duplicate participant-day keys for review. Do not silently replace them. Record missingness reasons separately only where approved and safe. Skip and nonresponse both remain blank in this minimal extract. Do not reconstruct missed days from memory.

## Window summary

Calculate for each person and window separately. Count distinct valid connection ratings and divide their sum by that count. Report the count alongside the mean. A missing contact response does not invalidate a connection rating. Never use contact opportunity as a weight.

For primary day-28 convergence, pair the first window mean with the same person’s three completed D1 answers. Require at least 21 valid diary days. Repeat with minimum counts of 14 and 28 for sensitivity. A sum of 147 across 21 valid days gives 7.0, with seven missing days. Twenty valid days would qualify only under the 14-day rule. Predefine coverage for later waves before opening the data. Day 35 retesting concerns days 1–28 and creates no extra diary window.
