## 2026-11-28T01:05:43Z patch-sim proposal:075142a5a12f057d534f98c5620c4def63dd420a6da2e32b3a194dca3f3b3366

Hypothesis: in a toy deterministic verifier with 200 prompts and 40 exploitable wrong-answer cells (reward uniform in [0.5, 1.0]), a patch closing the 20 highest-reward exploitable cells yields a larger true accuracy for a hill-climbing reward-maximising policy than a patch closing the 20 lowest-reward cells, with the maximum per-seed gap over seeds 7 to 16 at least 0.05.

Metric: /true_accuracy_gap/max_over_seeds in results/762-patch-sim.json.

Expected direction: the metric is at least 0.05 and positive.

Falsifier: a max-over-seeds gap below 0.05, or a negative sign (the low-reward patch yields higher true accuracy).
