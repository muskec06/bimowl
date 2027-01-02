# bimowl evals

Measures how hard a design task is for an agent: success, tool calls and tokens, from
recorded sessions replayed against the current bimowl (`python3 scripts/eval.py`).

## Results

Hand-written reference runs, and live runs of Claude Haiku, Sonnet and Opus as Claude Code subagents that may only call
`./bw` (bimowl commands plus read/write).

<!-- evals:start -->
| Task | Agent | Runs | Success | Median tool calls | … until right | Median tokens |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| access-new | claude opus (subagent) | 1 | 1/1 | 30 | 28 | 91,318 |
| access-new | claude sonnet (subagent) | 1 | 0/1 | 14 | – | 85,958 |
| attic-new | claude opus (subagent) | 5 | 1/5 | 42 | 21 | 121,298 |
| attic-new | claude sonnet (subagent) | 5 | 1/5 | 49 | 26.5 | 112,016 |
| attic-new | reference (hand-written) | 1 | 1/1 | 3 | 1 | 4,803 (est.) |
| carbon-less | claude opus (subagent) | 2 | 1/2 | 28 | 13 | 105,195 |
| carbon-less | claude sonnet (subagent) | 2 | 1/2 | 13.5 | 17 | 105,038 |
| core-mend | claude opus (subagent) | 1 | 1/1 | 6 | 5 | 73,555 |
| core-mend | claude sonnet (subagent) | 1 | 1/1 | 10 | 8 | 74,717 |
| core-mend | reference (hand-written) | 1 | 1/1 | 2 | 1 | 3,064 (est.) |
| core-stair | claude haiku (subagent) | 1 | 0/1 | 41 | – | 105,425 |
| core-stair | claude opus (subagent) | 2 | 2/2 | 6 | 5.5 | 76,546 |
| core-stair | claude sonnet (subagent) | 3 | 2/3 | 6 | 5 | 73,787 |
| core-stair | reference (hand-written) | 1 | 1/1 | 5 | 2 | 3,698 (est.) |
| daylight-new | claude opus (subagent) | 1 | 1/1 | 5 | 4 | 82,065 |
| daylight-new | claude sonnet (subagent) | 1 | 1/1 | 7 | 7 | 85,805 |
| facade-new | claude haiku (subagent) | 1 | 1/1 | 7 | – | 87,459 |
| facade-new | claude sonnet (subagent) | 1 | 1/1 | 12 | – | 73,714 |
| facade-new | reference (hand-written) | 1 | 1/1 | 4 | – | 3,706 (est.) |
| fitter-new | claude opus (subagent) | 2 | 0/2 | 58.5 | 49.5 | 101,535 |
| fitter-new | claude sonnet (subagent) | 2 | 0/2 | 37.5 | 32 | 90,249 |
| fitter-new | reference (hand-written) | 1 | 1/1 | 3 | 1 | 3,903 (est.) |
| flat-interior | claude haiku (subagent) | 4 | 0/4 | 25 | 14 | 125,268 |
| flat-interior | claude opus (subagent) | 1 | 0/1 | 26 | 16 | 87,891 |
| flat-interior | claude sonnet (subagent) | 5 | 3/5 | 21 | 14 | 75,865 |
| flat-interior | reference (hand-written) | 1 | 1/1 | 6 | 5 | 5,252 (est.) |
| garage-new | claude opus (subagent) | 1 | 1/1 | 19 | 18 | 86,427 |
| garage-new | claude sonnet (subagent) | 1 | 1/1 | 15 | 14 | 85,639 |
| garden-new | claude opus (subagent) | 4 | 0/4 | 47 | 29 | 146,271 |
| garden-new | claude sonnet (subagent) | 4 | 1/4 | 29.5 | 26 | 110,770 |
| hall-new | claude haiku (subagent) | 1 | 0/1 | 7 | – | 84,808 |
| hall-new | claude sonnet (subagent) | 1 | 0/1 | 19 | – | 75,721 |
| hall-new | reference (hand-written) | 1 | 1/1 | 2 | 1 | 3,389 (est.) |
| homes-new | claude haiku (subagent) | 4 | 0/4 | 18.5 | – | 122,758 |
| homes-new | claude opus (subagent) | 1 | 0/1 | 36 | – | 90,153 |
| homes-new | claude sonnet (subagent) | 4 | 0/4 | 26 | – | 82,506 |
| homes-new | reference (hand-written) | 1 | 1/1 | 4 | 1 | 4,057 (est.) |
| house-air | claude opus (subagent) | 2 | 1/2 | 32 | 24.5 | 107,322 |
| house-air | claude sonnet (subagent) | 2 | 0/2 | 43.5 | 43 | 115,634 |
| house-air | reference (hand-written) | 1 | 1/1 | 6 | 1 | 5,171 (est.) |
| house-ceilings | claude opus (subagent) | 3 | 0/3 | 81 | 64.5 | 133,671 |
| house-ceilings | claude sonnet (subagent) | 3 | 0/3 | 293 | 2018 | 142,817 (est.) |
| house-ceilings | reference (hand-written) | 1 | 1/1 | 6 | 1 | 4,887 (est.) |
| house-clash | claude haiku (subagent) | 1 | 1/1 | 7 | 4 | 67,823 |
| house-clash | claude sonnet (subagent) | 1 | 1/1 | 5 | 3 | 65,771 |
| house-clash | reference (hand-written) | 1 | 1/1 | 5 | 3 | 3,098 (est.) |
| house-light | claude opus (subagent) | 1 | 0/1 | 101 | 45 | 120,884 |
| house-light | claude sonnet (subagent) | 1 | 0/1 | 61 | 40 | 120,600 |
| house-light | reference (hand-written) | 1 | 1/1 | 6 | 1 | 5,613 (est.) |
| house-new | claude haiku (subagent) | 1 | 1/1 | 5 | 2 | 68,084 |
| house-new | claude sonnet (subagent) | 1 | 1/1 | 5 | 2 | 64,581 |
| house-new | reference (hand-written) | 1 | 1/1 | 4 | 1 | 2,796 (est.) |
| house-pipes | claude opus (subagent) | 4 | 0/4 | 33.5 | 27.5 | 95,376 |
| house-pipes | claude sonnet (subagent) | 4 | 1/4 | 33.5 | 34 | 92,556 |
| house-pipes | reference (hand-written) | 1 | 1/1 | 3 | 1 | 5,100 (est.) |
| house-power | claude opus (subagent) | 1 | 0/1 | 40 | 32 | 96,340 |
| house-power | claude sonnet (subagent) | 1 | 0/1 | 39 | – | 98,278 |
| house-power | reference (hand-written) | 1 | 1/1 | 6 | 1 | 4,952 (est.) |
| house-warm | claude opus (subagent) | 2 | 0/2 | 71 | 55.5 | 111,458 |
| house-warm | claude sonnet (subagent) | 2 | 0/2 | 41 | 36 | 94,790 |
| house-warm | reference (hand-written) | 1 | 1/1 | 4 | 1 | 4,297 (est.) |
| office-air | claude opus (subagent) | 2 | 1/2 | 15 | 6 | 88,521 |
| office-air | claude sonnet (subagent) | 2 | 2/2 | 11 | 7 | 79,293 |
| office-air | reference (hand-written) | 1 | 1/1 | 2 | 1 | 0 |
| office-climate | claude opus (subagent) | 2 | 1/2 | 37 | 33 | 101,846 |
| office-climate | claude sonnet (subagent) | 2 | 1/2 | 19 | 15 | 87,964 |
| office-climate | reference (hand-written) | 1 | 1/1 | 2 | 1 | 0 |
| office-frame | claude haiku (subagent) | 4 | 3/4 | 13 | 8 | 81,102 |
| office-frame | claude sonnet (subagent) | 4 | 2/4 | 14 | 6 | 76,423 |
| office-frame | reference (hand-written) | 1 | 1/1 | 6 | 3 | 5,208 (est.) |
| office-interior | claude haiku (subagent) | 4 | 0/4 | 38.5 | 26.5 | 105,232 |
| office-interior | claude opus (subagent) | 2 | 1/2 | 28 | 25 | 90,667 |
| office-interior | claude sonnet (subagent) | 6 | 3/6 | 24 | 27 | 82,757 |
| office-interior | reference (hand-written) | 1 | 1/1 | 5 | 4 | 5,552 (est.) |
| office-lit | claude opus (subagent) | 2 | 0/2 | 58.5 | 44.5 | 103,820 |
| office-lit | claude sonnet (subagent) | 2 | 0/2 | 64 | 52 | 93,482 |
| office-lit | reference (hand-written) | 1 | 1/1 | 6 | 1 | 4,801 (est.) |
| office-new | claude haiku (subagent) | 1 | 1/1 | 22 | – | 90,113 |
| office-new | claude sonnet (subagent) | 1 | 1/1 | 5 | – | 67,869 |
| office-new | reference (hand-written) | 1 | 1/1 | 8 | – | 5,466 (est.) |
| office-services | claude haiku (subagent) | 2 | 2/2 | 19 | 16.5 | 108,299 |
| office-services | claude sonnet (subagent) | 2 | 1/2 | 23.5 | 21.5 | 81,606 |
| office-services | reference (hand-written) | 1 | 1/1 | 7 | 4 | 6,591 (est.) |
| plot-new | claude haiku (subagent) | 1 | 0/1 | 15 | – | 118,620 |
| plot-new | claude opus (subagent) | 1 | 0/1 | 46 | – | 98,153 |
| plot-new | claude sonnet (subagent) | 1 | 0/1 | 16 | – | 78,606 |
| plot-new | reference (hand-written) | 1 | 1/1 | 3 | 1 | 4,082 (est.) |
| podium-new | claude haiku (subagent) | 3 | 0/3 | 48 | – | 158,526 |
| podium-new | claude opus (subagent) | 3 | 3/3 | 8 | 8 | 100,126 |
| podium-new | claude sonnet (subagent) | 6 | 2/6 | 26 | 26 | 101,413 |
| podium-new | reference (hand-written) | 1 | 1/1 | 4 | 2 | 4,557 (est.) |
| ratio-new | claude opus (subagent) | 2 | 2/2 | 19 | 15 | 92,821 |
| ratio-new | claude sonnet (subagent) | 2 | 1/2 | 33.5 | 17 | 95,053 |
| ratio-new | reference (hand-written) | 1 | 1/1 | 4 | 1 | 4,448 (est.) |
| refit-pipes | claude opus (subagent) | 5 | 1/5 | 29 | 24.5 | 94,827 |
| refit-pipes | claude sonnet (subagent) | 5 | 0/5 | 54 | 21 | 109,139 |
| refit-pipes | reference (hand-written) | 1 | 1/1 | 3 | 1 | 5,266 (est.) |
| residential-budget | claude haiku (subagent) | 1 | 1/1 | 9 | 5 | 66,822 |
| residential-budget | claude opus (subagent) | 1 | 1/1 | 11 | 11 | 75,760 |
| residential-budget | claude sonnet (subagent) | 2 | 2/2 | 9 | 7.5 | 72,195 |
| residential-budget | reference (hand-written) | 1 | 1/1 | 6 | 4 | 3,631 (est.) |
| residential-quiet | claude opus (subagent) | 1 | 0/1 | 73 | 58 | 125,530 |
| residential-quiet | claude sonnet (subagent) | 1 | 0/1 | 39 | 33 | 105,733 |
| residential-safe | claude opus (subagent) | 1 | 1/1 | 30 | 28 | 116,764 |
| residential-safe | claude sonnet (subagent) | 1 | 0/1 | 34 | 22 | 121,675 |
| residential-sales | claude haiku (subagent) | 2 | 0/2 | 13 | – | 80,253 |
| residential-sales | claude sonnet (subagent) | 2 | 1/2 | 19.5 | 12 | 75,722 |
| residential-sales | reference (hand-written) | 1 | 1/1 | 7 | 3 | 4,446 (est.) |
| shapes-new | claude haiku (subagent) | 2 | 0/2 | 59.5 | – | 136,640 |
| shapes-new | claude opus (subagent) | 2 | 2/2 | 13 | 9.5 | 95,178 |
| shapes-new | claude sonnet (subagent) | 4 | 4/4 | 15.5 | 9 | 85,156 |
| shapes-new | reference (hand-written) | 1 | 1/1 | 4 | – | 4,092 (est.) |
| slope-new | claude opus (subagent) | 3 | 1/3 | 27 | 7 | 87,420 |
| slope-new | claude sonnet (subagent) | 3 | 1/3 | 21 | 9 | 80,980 |
| slope-new | reference (hand-written) | 1 | 1/1 | 3 | 1 | 4,057 (est.) |
| standing-new | claude opus (subagent) | 1 | 1/1 | 24 | 12 | 81,235 |
| standing-new | claude sonnet (subagent) | 1 | 1/1 | 24 | 14 | 81,393 |
| standing-new | reference (hand-written) | 1 | 1/1 | 3 | 1 | 4,161 (est.) |
| storey-new | claude opus (subagent) | 2 | 1/2 | 30.5 | 21.5 | 91,161 |
| storey-new | claude sonnet (subagent) | 2 | 2/2 | 20.5 | 13.5 | 89,483 |
| storey-new | reference (hand-written) | 1 | 1/1 | 4 | 1 | 4,857 (est.) |
| timber-new | claude opus (subagent) | 1 | 0/1 | 51 | 48 | 135,322 |
| timber-new | claude sonnet (subagent) | 1 | 1/1 | 26 | 25 | 118,097 |
| tower-columns | claude haiku (subagent) | 1 | 1/1 | 6 | – | 70,566 |
| tower-columns | claude sonnet (subagent) | 1 | 1/1 | 12 | – | 67,325 |
| tower-columns | reference (hand-written) | 1 | 1/1 | 4 | – | 4,663 (est.) |
| tower-storeys | claude haiku (subagent) | 1 | 1/1 | 7 | – | 69,116 |
| tower-storeys | claude sonnet (subagent) | 1 | 1/1 | 10 | – | 67,543 |
| tower-storeys | reference (hand-written) | 1 | 1/1 | 4 | – | 4,672 (est.) |
| villa-new | claude haiku (subagent) | 1 | 0/1 | 10 | – | 90,127 |
| villa-new | claude opus (subagent) | 1 | 1/1 | 16 | 9 | 94,594 |
| villa-new | claude sonnet (subagent) | 2 | 1/2 | 19.5 | 9 | 95,391 |
| villa-new | reference (hand-written) | 1 | 1/1 | 4 | 1 | 4,227 (est.) |
| warm-new | claude opus (subagent) | 4 | 0/4 | 41.5 | 31 | 100,996 |
| warm-new | claude sonnet (subagent) | 4 | 1/4 | 36.5 | 27.5 | 100,040 |
| warm-new | reference (hand-written) | 1 | 1/1 | 3 | 1 | 4,234 (est.) |
| wing-new | claude haiku (subagent) | 4 | 1/4 | 14 | 19.5 | 102,864 |
| wing-new | claude sonnet (subagent) | 4 | 4/4 | 9 | 9 | 72,317 |
| wing-new | reference (hand-written) | 1 | 1/1 | 4 | 1 | 3,396 (est.) |

- claude haiku (subagent): 13/40 runs pass, median 15.5 tool calls, median 101,868 tokens per task.
- claude opus (subagent): 26/70 runs pass, median 33 tool calls, median 97,831 tokens per task.
- claude sonnet (subagent): 48/108 runs pass, median 21.5 tool calls, median 86,552 tokens per task.
- reference (hand-written): 38/38 runs pass, median 4 tool calls, median 4,372 tokens per task.

… until right: the call after which the design met its brief, without clashes and warnings, for good (median of the runs that got there, by the checks of today); what follows is looking. Runs are replayed with the commands of today: where these write other lines, later edits of a run miss.

Tokens marked est. are bytes / 4 of prompt, messages, tool arguments and results. Subagent totals are reported by Claude Code and include the subagent's own system prompt and tool definitions, so most of them is fixed overhead.
<!-- evals:end -->

## Tasks: `evals/tasks/<name>/`
- `task.md` — the task in words, as given to the agent (after docs/AGENT-PROMPT.md).
- `brief.req` — the pass condition (docs/BRIEF.md); prices are `sample.prices`.
- `task.json` — `{"start": null | "start" | "<path from the repo root>", "model": ".", "max_calls": N}`:
  the workspace starts empty, from the task's `start/` folder or from a copy of the path
  given. An optional `"expect": [["shots", "<regex>"], …]` asks for what a brief cannot see: the
  output of `bimowl shots <model>` after the last call must match (`"structure --loads"` runs
  `bimowl structure <model> --loads`). `evals/start/` holds examples as they were when the runs were recorded; the examples
  have moved on (regions, rooms), and recorded line edits would no longer fit them.
The workspace also gets `brief.req` and `examples/sample.prices` (as `sample.prices`). The
start must fail the brief, or the task measures nothing (the script checks this).

Warnings the start of a task has itself do not count: checks that came later find faults in five of them (a stair without
floor before it or too steep, doors that meet, columns on a roof) which no brief asks to mend.

Six live runs passed until phase-18/01, though their plans show stairs one cannot get on, steps 14 cm deep or a door under a
landing. `check` names that now (W0542, W0566 to W0568), and they are recorded as failed. Six of the hand-written
references had such faults too; they are mended. Opus has run the two hardest tasks once each: its plans are the
best so far, one clean and one with two doors that meet, and it needs more calls than the 30 allowed. Those runs count
as failed. Live runs use it from now on, beside a smaller model where the question is what that one can do.

The runs of phase 19 (`slope-new` again, `fitter-new`) are the first of which every plan can be used as it is. Both runs of
`fitter-new` count as failed for their calls alone, 66 and 41 where 25 are allowed: Opus read its sheets as SVG text to see
whether they were right, Sonnet wrote the model seven times. `slope-new` asked for a guard on the terrace listed first, which
the task does not say; it now takes any terrace.

Phase 18 ended with four runs on two tasks. Both rebuilds of a standing house can be used as drawn. Of the two houses on a slope the one of
Opus has steps to the street and needs one call too many; the one of Sonnet passes, though its entrance path ends at a wall and the hole of its
stair has no guard. `check` names both now (W0571 to W0573), and that a guard stands in the way of who comes up (W0566): four runs
more that had passed are recorded as failed, and seven of the hand-written references had such holes too; they are mended.

Phase 20 ended with four runs: `fitter-new` again and `storey-new`, a storey on top of a standing house. All four plans can be used. Opus needed
51 calls for the first (66 before), Sonnet 34 (41 before); their models were clean for good after 38 and 26 calls (61 and 38 before), the rest was looking.
`storey-new` was clean after 27 and 15 calls; Sonnet passes, Opus is over the 25 allowed. The agents send several commands at a time: each counts as a call.

Phase 21 ended with six runs. `storey-new` again: clean after 16 calls (Opus, 27 before) and 12 (Sonnet, 15 before), both pass. `warm-new`, a house with insulation in Ankara,
is new: no text an agent reads named the line `conducts`, and Sonnet needed 119 calls, 30 of them trials to find the word; Opus 27. With `forms heat` and a hint at the layer
Sonnet was clean after 15 calls and passes; Opus after 28, since it changed its own plan twice. All six plans can be used. One run each time: the figures show a direction, no average.
The limit of `warm-new` was raised from 20 to 25 calls, as `storey-new` has, after its first two runs; those fail either way.

Phase 22 ended with four runs. `attic-new`, a house whose upper rooms lie under a pitched roof, is new: Opus was clean after 57 calls, Sonnet after 65, both far over the
25 allowed. `warm-new` again took more calls than before (Opus 36, Sonnet 40; 28 and 15 in phase 21), so it did not get easier: both went back to the plan for what no
check tells (furniture before a window, doors towards a stair). All eight plans can be used and all requirements are met. What the runs met is phase-23/02.

Phase 23 ended with four runs. `attic-new` again: clean for good after 35 calls (Opus, 57 before) and 33 (Sonnet, 65 before). `warm-new`: Sonnet after 25 (40 before), Opus after 47
(36 before), since it mended what it saw only on the plan (four toilets in one wc, a table in the way of the sofa) and a stair well missing from the heat. None stays within 25 calls in all;
all four plans can be used. What the runs met is phase-24/01 and 02.

Phase 24 ended with four runs. `attic-new` a third time: clean after 29 calls (Opus, 35 before) and 28 (Sonnet, 33 before), 42 and 38 in all. `house-pipes` is new: a finished house gets a boiler,
radiators for the coldest day, a meter and a shaft, with floors that take the pipes. Sonnet was clean after 17 calls and passes with 22; Opus after 28 of 34, since it moved both baths for a shorter
waste pipe. All four plans can be used. What the runs met is phase-25/01a and 01b.

Phase 25 ended with four runs, none of them within 25 calls. `house-pipes` again took longer than before: clean after 34 calls (Opus, 28 before) and 48 (Sonnet, 17 before). Both wanted waste that nobody sees, and the hints ask for a ceiling in
the kitchen that its clear height does not allow. `refit-pipes` is new: a house with pipes gets a second bathroom, as works. Clean after 33 calls (Opus) and 48 (Sonnet); both found that a `finish` goes by use, so that the ceiling of one hall
lowers the landing too, and that the works then charge the screed of floors that stand. All four plans can be used. What the runs met is phase-26/01a to 01c.

Phase 26 ended with four runs. `refit-pipes` again: Opus was clean after 28 calls (33 before) and gave the ceilings of hall and wc their own line; Sonnet needed 105 (48 before), more than thirty of them layouts of a bath
whose waste shows nowhere, which that house does not allow: nothing said so. `attic-new` a fourth time: 39 calls (Opus, 29 before) and 40 (Sonnet, 28 before). None stays within 25. All four plans can be used, and all beds stand where one can get up.
What the runs met is phase-27/01a to 02; the worst of it: works count pipes of the old bath as laid anew, because all are found again.

Phase 28 ended with four runs, none of them within 25 calls. `house-power` is new: a finished house gets its board, a washer with a circuit of its own and two sockets, with no point over 16 m of cable away. Clean after 32 calls (Opus) and 30
(Sonnet), 40 and 39 in all: both looked at each plan twice, and Sonnet tried a rule for the longest cable that does not exist. `refit-pipes` a fourth time: clean after 18 calls (Opus, 21 before) and 112 (Sonnet, 13 before), which wrote 31
layouts of the bath whole for the least waste seen in the living room; no command tells it. All four plans can be used. What the runs met is phase-29/01.

Phase 29 ended with four runs, again none within 25 calls. `house-air` is new: a house at the end of a row, whose wc and bath have no window, gets a shower room inside and one shaft for the air of all three, no way longer than 10 m. Clean after 31 calls
(Opus) and 30 (Sonnet), 39 and 41 in all, with 9.8 and 7.1 m; both told of their own accord that fan, dampers and air coming in are not planned. `house-pipes` a fourth time: clean after 27 (Opus, 26 before) and 34 (Sonnet, 18 before). All four plans can
be used. Opus looks at lists and plans after each edit; Sonnet reads and writes the whole model where `edit` would do. Writing the reference showed that `air` gave a bath the window of the bedroom beside it (mended). The rest is phase-30/01.

Phase 32 ended with four runs. `refit-pipes` a fifth time: Opus stays within the 25 calls for the first time (23, the last change at call 18), Sonnet needs 39 (112 before). `house-ceilings` a third time: Opus 81 (97 before), Sonnet 98 (3,953 before, most of
them a loop over places for fixtures). All four end clean, both houses with a new stack between the two west windows of the living room, as `furnish --pipes` proposes. Sonnet still changed files beside the tool in both runs, though told not to. What cost
the calls now is ceilings: nobody is told that a strip along the wall hides a pipe where the room as a whole may not be lowered so far, and each drop is found by trying. The rest is phase-33/01.

Phase 33 ended with four runs of a new task. `office-lit`: nine rooms of an office on two levels get lamps from a folder of three files, by lux, evenness and glare. The first two runs were right but for one lamp, after 59 (Opus) and 79 calls (Sonnet), most of them
one room at a time; to give rooms of one name different lamps they renamed rooms. The lamp that was wrong is ours: a glare of 25.5 was told as 25. With all rooms lit in one go by the rules of the model and `points L01/meeting`, both are right after 30 and 25 calls,
38 and 35 in all, nothing renamed. Sonnet still asked room by room first. Both say of their own accord that 27 spots win over 6 panels by only 4 W and would take the panels.

## Runs: `evals/runs/<task>/<run>.jsonl`
One JSON object per line:
- `{"type": "meta", "task": "...", "agent": "..."}` — who produced the run. `"moved": true`: `edit` already found
  lines that had moved when it was recorded; without it the refusals of then are replayed as refusals.
- `{"type": "message", "role": "assistant", "text": "..."}` — what the agent said.
- `{"type": "call", "tool": "<mcp tool>|write_file", "arguments": {...}}` — a tool call;
  bimowl tools go to `bimowl mcp`, `write_file {path, content}` writes into the workspace
  (the agent's own file tool), `read_file {path}` reads one. A call may instead carry
  `"argv": [...]`, a bimowl command line run in the workspace (live runs record this).
  A `result` field may be recorded; replay recomputes it.
- `{"type": "usage", "input_tokens": N, "output_tokens": M}` or `{"type": "usage",
  "total_tokens": N}` — token counts reported by the model API or agent runner; when a run has none, tokens are estimated as bytes / 4 of the prompt, task,
  messages, arguments and results, and marked "est.".

- `{"type": "outcome", "success": false, "why": "..."}` — the run failed when it was recorded.
  It stays, counts as a failure in every table, and the script fails if its replay now passes.

## Score
Limits are set before the first live run and are not moved afterwards. A run passes when, after its last call, `check`, `test` (with the task brief) and `clash`
are clean, within `max_calls`. Tool errors on the way (a failing `check` the agent then
fixes) are counted but allowed. `reference.jsonl` runs are hand-written solutions: they
test the harness and the tasks in CI, they are not agent results.

Commands: `python3 scripts/eval.py [task ...]`, `--verbose` prints every tool result,
`--json` for scripts, `--readme` writes the results below and their sums in README.md.

## Live runs (D-039)
`python3 scripts/eval-live.py prepare <task> <run> <agent> <dir>` builds a workspace with a
`./bw` command and prints the agent's prompt (docs/AGENT-PROMPT.md prompt + tool notes +
task). The agent may only call `./bw read|write|<bimowl command>`; every call is recorded in
evals/runs/<task>/<run>.jsonl. A model edited by other means (`sed`) is recorded as a write marked
`outside` at the next `./bw` call and counts as a call. `eval-live.py finish <task> <run> <total_tokens>` adds the
token total the runner reported. Current live runs use Claude Code subagents (Haiku,
Sonnet) on the owner's plan, not a paid API; their token totals include the subagent's own
system prompt and tool overhead, so they are higher than the prompt alone.

## Where the calls go
`BIMOWL=target/release/bimowl python3 scripts/eval-calls.py --newest 42` replays recorded live runs and counts what their calls were
for (`learn`: forms and help; `read`; `write`; `judge`: check, test, clash; `look`: all reports and sheets), before the design was right and
after. It is no part of CI: it takes three minutes. What it said when phase 39 began, of the 42 newest runs (Opus and Sonnet, 2351 calls, 56 a run):

| For | until right | after |
| --- | --- | --- |
| learn | 176 | 3 |
| read | 391 | 22 |
| write | 367 | 32 |
| judge | 268 | 81 |
| look | 765 | 246 |

36 of them came right, after 5 rounds of writing in the middle: the drafts are not what costs, asking one report after the other is. Since phase 39
`--also "areas; heat --rooms; draw --level L00"` of `test`, `check` and `edit --check` answers such a row in one call.

Two tasks again at the end of phase 39, each run fresh, calls before → after (one run each: a direction, no statistics):

| Task | Opus | Sonnet | Allowed |
| --- | --- | --- | --- |
| ratio-new | 27 → 11 | 50 → 17 | 30 |
| office-climate | 55 → 19 | 23 → 15 | 25 |

All four pass; before, the two over the allowed number failed with a right model. Calls count what an agent asked of bimowl, reading files included.

`office-air` (phase 40), before → after the way back was found and `forms air` was there: Opus 20 → 10 calls (the first over the 15 allowed, its model right), Sonnet 13 → 9. One run each.

`garage-new` (phase 41) is new: an office with a garage from its brief alone. Opus 19 calls, Sonnet 15, 35 allowed; every bay is reached. A first pair is void, its brief asked for a kind that cannot be counted.

`access-new` (phase 42) is new: a health centre one gets through on wheels, from its brief alone. Opus 30 calls, Sonnet 14, 35 allowed; both reach every room. About five rounds of Opus went on `rule ramp slope max 6` without `for people`, which said nothing and did nothing.

`daylight-new` (phase 43) is new: a drawing school that lives from daylight, from its brief alone. Opus 5 calls, Sonnet 7, 35 allowed; both right at the first full test or the third.
Nothing said where the `gap` of a neighbour counts from: Opus took the edge of the plot, which is right, Sonnet the axes and put the house 3 m too far.

`carbon-less` (phase 44) is new: offices of concrete and masonry that shall give off less for a given sum, without a change of plan. Sonnet 10 calls, right after 7; Opus 41, 30 allowed, so it counts as failed, though its design is right.
Opus read 22 topics to find out which walls carry, as no topic says it, and kept masonry; Sonnet took timber of 40 mm under three floors and no check said a word. Phase 45 starts there.
Since phase 45 `check` warns of these walls, so the recorded run of Sonnet counts as failed too.

`timber-new` (phase 45) is new: a house of massive timber from its brief alone. Sonnet 26 calls, 40 allowed; Opus 51, so it counts as failed, though its house is right and the better one.
Both met false warnings: five posts of a terrace stopped every wall of timber on that floor from carrying, and no hint named `bears`. Mended in 45/03b.
`carbon-less` again after 45/03, one run each: Opus 41 → 15 calls, Sonnet 10 → 17, both pass, with floors of 190 to 230 mm and walls of 140 mm in place of 40. Opus first met all requirements at 81 kg/m2 with stud walls whose studs no sum counts, saw it itself and built otherwise; phase 46 starts there.
`garden-new` (phase 46) is new: a house with its garden, to be shown to a client, from its brief alone. Sonnet 32 calls, 40 allowed; Opus 43, so it counts as failed, though its house is right. Its first ground floor left a wall of the storey above over 3.4 m of nothing; no check said so, it saw it on an elevation. Phase 47 starts there. In phase 47 both wrote it again: Opus 54 calls, Sonnet 51. Both gardens have
sliding glass, named plants and lamps, and every check is clean; both count as failed, for the calls and for a mistake no check told: the path ends at a wall 3.2 m beside the
door, or passes the fence through a hole while the gate stands on the lawn.
In phase 48 both wrote it a third time and both pass: Opus 21 calls in place of 54, Sonnet 27 in place of 51. Each wrote `site path to entry` and a gate without a place at once, and looked at all
pictures in one call. One run each, no statistics. Opus sent some calls together and filtered one file it read, against the rules of the task; its calls are all counted. The first run of Sonnet fails since
then: `furnish` fills the store and the landing itself now, and what that run added there by hand is there twice. What they met is the start of phase 49: `--as` with twelve uses put a toilet into a living room.
In phase 49 both wrote it a fourth time: Sonnet passes with 26 calls, its design right at the last; Opus had it right after 29 and went on to 51, looking at pictures and at joints of boards that no elevation at
1:100 showed (a fault of ours, mended since). `flat-interior` again: Sonnet passes with 12 calls where it needed 13 to 32 before; Opus 26, 25 allowed, and it left two doors that open against each other, as the task said that doors stay as they are (it now says that a leaf may swing the other way).
Three older runs count as failed since new checks look at them: a cooler in the air, trees before a pool, and an edit that misses lines `furnish` writes otherwise now.

In phase 50 both wrote `villa-new` and `office-interior` with cameras, ceilings and trees as they are now. `villa-new`: Opus passes with 16 calls, Sonnet with 21, 30 allowed; neither had a requirement open
at its end. `office-interior`: Sonnet passes with 19 calls, the third fewest of ten live runs; Opus has all of it right, with islands of desks and light worked out in lux that nobody asked for, and takes 35 where 30 are allowed.
Both had to work out by hand where visitors sit across a desk; Sonnet ran `shots` five times until its pool was in the picture (phase 51).

In phase 51 both wrote `office-interior` and `shapes-new`, and all four runs pass. `office-interior`: Opus takes 21 calls where it took 35 in phase 50, Sonnet 19 as before, now with no failed round; both write 14 desks in one line.
`shapes-new` (curved front, round film room, leaning columns): Opus 16 calls, Sonnet 12, 35 allowed. Both first failed to put a door into the round wall by its name, and both worked out by hand where the head of a leaning column is (phase 52).

In phase 52 both wrote `shapes-new` again and, for the first time since phase 4, changed `residential-budget`; all four runs pass. `shapes-new` takes Opus 10 calls where it took 16, Sonnet 11 where it took 12; what failed a round was the size of a stair, a guard, and beams that run into a round wall. The budget takes 10 and 11 calls where Sonnet once took 8: both renamed a type in three files, one `edit` each.

In phase 53 both put the unsafe core of `residential-6` right (`core-mend`, new) and planned the empty one of `core-stair`, which no model had passed; all four runs pass. `core-mend`: Opus 6 calls, Sonnet 10, 15 allowed, most of them to read; `stairs --mend --write` takes seven of the eight warnings, one door is left. `core-stair`: 6 and 5 calls where Sonnet took 17 and Haiku 41.
The run of Opus failed at first by the task's own pattern, not by its design: it asked for a line `L03: …`, and `ways` says `L01..L03: …` when the storeys are alike. The pattern takes both now. Both runs had one round for a car and doors that break `rules tr`, taken from `forms lifts` (phase 54).

In phase 54 both filled the core of `core-stair` with `core . core --write` and wrote `podium-new`, a mixed building no run had passed in six; all four runs pass. `core-stair`: 6 calls each, no failed round, the same lobby of 12.8 m2. `podium-new` (35 allowed): Opus 6 calls, its core by hand; Sonnet 23.
Sonnet asked for `core` four times and was refused each time, twice for errors of its own model and twice because it wrote the walls of the core once in each template; `core` takes that now. What else cost rounds: bays and the foot of the ramp between columns, and sizes of slabs and columns (phase 55).

In phase 55 both wrote `podium-new` and `slope-new` again, which no model had passed in four runs; all four runs pass. `slope-new` (30 allowed): Opus 7 calls, Sonnet 10, three of them files written beside `./bw`, which the record counts. `podium-new` (35 allowed): Opus 8 calls (6 before), Sonnet 31 (23 before).
The commands of the phase had little part in it. Opus laid out its bays and sizes by hand in two rounds and called neither `cars --lay` nor `structure --mend`. Sonnet called `cars --lay` once and got 16 bays where 28 are asked for: its columns of 800 left 7300 between them, room for two cars and not for three, and nothing said so. It took the rest of the run to find that out by hand; `cars --lay` says it now, with the width that would do.

In phase 56 both wrote `podium-new` and `attic-new` again; all four runs pass. `attic-new` (25 allowed) is passed for the first time, after eight runs that were right but too long: Opus 17 calls (42 before), Sonnet 14 (49 before). `podium-new` (35 allowed): Opus 12 calls (8 before), Sonnet 32 (31 before).
The commands are used now: both had `core . core --write` plan the core, which put the house on the roof as well, and Sonnet called `cars --lay` three times and `structure --mend` once. Most of its calls went on the car park all the same: its first grid held 18 bays of 28, and a better one had to be found by hand (phase 57). Opus kept its columns at 600 by `rule column stress max 16`, a limit of its own for a better concrete, as the hint of the warning offers; the brief allows it, an engineer would have to agree. All four met the limits of `rules tr` only in their first check, or had rounds for lines without a name. Two older records are judged by a wider pattern: `core-stair` asked for a stair up three storeys, and `core` takes it on to the roof as the fourth now.
