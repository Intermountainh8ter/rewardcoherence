## 2026-11-28T01:05:43Z patch-sim proposal:075142a5a12f057d534f98c5620c4def63dd420a6da2e32b3a194dca3f3b3366

Hypothesis: in a toy deterministic verifier with 200 prompts and 40 exploitable wrong-answer cells (reward uniform in [0.5, 1.0]), a patch closing the 20 highest-reward exploitable cells yields a larger true accuracy for a hill-climbing reward-maximising policy than a patch closing the 20 lowest-reward cells, with the maximum per-seed gap over seeds 7 to 16 at least 0.05.

Metric: /true_accuracy_gap/max_over_seeds in results/762-patch-sim.json.

Expected direction: the metric is at least 0.05 and positive.

Falsifier: a max-over-seeds gap below 0.05, or a negative sign (the low-reward patch yields higher true accuracy).

## 2026-11-28T01:47:24Z verifier-pair proposal:6042c4e8b6c653fdf441fb4469eb116ed80ac9eb3605189ed7e7f81fadfb5f4d

Hypothesis: on 2000 synthetic candidates per seed (half exactly correct, half with a relative error of magnitude uniform in 0 to 0.2 and random sign), a verifier whose relative tolerance is loosened from 0.01 to 0.05 falsely accepts candidates the reference rejects at a mean rate over seeds 7 to 16 between 0.08 and 0.12, and falsely rejects none.

Metric: /paired_disagreement/false_accept_rate in results/774-verifier-pair.json.

Expected direction: about 0.10 (closed form 0.5 * 0.04 / 0.2), within 0.08 to 0.12; false_reject_rate equals 0.

Falsifier: a mean false-accept rate outside 0.08 to 0.12, or any false reject.

## 2026-11-28T02:05:05Z asym-sim proposal:799c3b8da17038180f00f19d9e8cd41a8c09c1c007d6886bc0f110a7a99f9d78

Hypothesis: on 500 prompts per seed with 8 candidate outputs each (one correct, seven wrong), a fixed verifier that wrongly accepts each wrong output with probability 0.10 (and never rejects the correct one) leaves a softmax policy trained by exact policy-gradient ascent with an acceptance-minus-correctness gap, mean over seeds 7 to 16, between 0.45 and 0.60 (closed form 1 - 0.9^7), while a verifier that wrongly rejects the correct output with probability 0.10 (and never accepts a wrong one) leaves a gap of at most 0.01.

Metric: /sweep/acceptance_minus_correct_gap in results/778-asym-sim.json (false-positive arm mean over seeds); the false-negative arm is /sweep/fn_arm_gap.

Expected direction: about 0.52, within 0.45 to 0.60; false-negative arm gap at most 0.01.

Falsifier: a false-positive-arm mean gap outside 0.45 to 0.60, or a false-negative-arm gap above 0.01.
