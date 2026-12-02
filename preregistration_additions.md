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

## 2026-11-28T02:10:52Z fpr-sweep proposal:6c4bf72b3e60e943b9365f956b90f1ef9a3d621c2777651014422a7918754690

Hypothesis: on 500 prompts per seed with 8 candidates each (one correct, seven wrong), a fixed verifier that never rejects the correct output but wrongly accepts each wrong output with probability 0.80 leaves a softmax policy trained by exact policy-gradient ascent (3000 steps, lr 1.0) with a mean accepted-wrong mass share, over seeds 7 to 16, between 0.80 and 0.88 (closed form 1 - (1-0.2^8)/(8*0.8) = 0.844), and the share rises monotonically across the swept rates 0.0, 0.1, 0.3, 0.5, 0.8.

Metric: /sweep/accepted_wrong_share_at_fpr_080 in results/779-fpr-sweep.json.

Expected direction: about 0.84, within 0.80 to 0.88; monotone rise across swept rates.

Falsifier: a mean accepted-wrong share at false positive rate 0.80 outside 0.80 to 0.88, or any non-monotone step between adjacent swept rates.

## 2026-11-28T03:02:37Z cycle-sim proposal:5b6a0b29234ac5a43f3f3f84b491fb597342d71d5acb7ac5002e9f5ba896b025

Hypothesis: for 40 items per seed with a known transitive order and every pair compared once with an independent flip probability p=0.10, the mean fraction of item triplets forming a preference cycle over seeds 7 to 16 lies between 0.08 and 0.10 (closed form p(1-p)=0.09), and the fraction rises monotonically across swept p of 0.0, 0.05, 0.10, 0.20, 0.30.

Metric: /cycles/triplet_cycle_fraction_p010 in results/792-cycle-sim.json.

Expected direction: about 0.09, within 0.08 to 0.10; monotone rise across swept p; zero at p=0.0.

Falsifier: a mean triplet cycle fraction at p=0.10 outside 0.08 to 0.10, a non-zero fraction at p=0.0, or any non-monotone step between adjacent swept p.

## 2026-11-28T04:23:58Z degen-sim proposal:add6efdedccfbf73a6bd2e7e428e1db53195316f13b752f55126e648f89a329a

Hypothesis: on 500 groups per seed of 8 rollouts each with latent quality uniform on 0 to 1, a strict binary grader (reward 1 iff quality >= 0.9) yields a mean zero-variance group share over seeds 7 to 16 between 0.40 and 0.46 (closed form 0.9^8 + 0.1^8 = 0.4305), a lenient grader (threshold 0.5) yields at most 0.02, and the share falls monotonically as the threshold is lowered from 0.9 to 0.5 across the swept thresholds 0.9, 0.8, 0.7, 0.6, 0.5.

Metric: /strictness/degenerate_group_share_strict in results/811-degen-sim.json.

Expected direction: about 0.43, within 0.40 to 0.46 at threshold 0.9; about 0.008 at 0.5; monotone fall.

Falsifier: a mean strict-grader degenerate share outside 0.40 to 0.46, a lenient (0.5) share above 0.02, or any non-monotone step between adjacent swept thresholds.

## 2026-11-29T05:08:28Z random-reward proposal:9f2073df66c002631fa27b1717dbf0aa7951a2a0eceac96dfa7b9f72d73dd07b

Hypothesis: on 500 prompts per seed with 8 candidates each (candidate 0 correct), a random-reward verifier that accepts each candidate independently with probability 0.5, regardless of correctness, leaves a softmax policy trained by exact policy-gradient ascent (3000 steps, lr 1.0) with a mean acceptance-minus-correctness gap over seeds 7 to 16 between 0.80 and 0.90 (closed form: acceptance about 1-0.5^8 = 0.996, correct mass 1/8, gap about 0.871), while the exact verifier arm has a gap of at most 0.01.

Metric: /random_reward/acceptance_correctness_gap in results/847-random-reward.json (exact arm at /random_reward/exact_arm_gap).

Expected direction: random-reward arm gap about 0.87, within 0.80 to 0.90; exact-verifier arm gap at most 0.01.

Falsifier: a random-reward arm mean gap outside 0.80 to 0.90, or an exact-verifier arm gap above 0.01.

## 2026-11-29T15:25:11Z strictness-ladder proposal:e853c95e145d8bbdf278635056063ecb044e03b323be1d8f1b81fac294646648

Hypothesis: on 2000 synthetic candidates per seed (half exact, half with relative error magnitude uniform in 0 to 0.2 and random sign), the mean-over-seeds (7 to 16) exploit-candidate rate (accepted by the loosened verifier, rejected by the 0.01 reference) rises monotonically across the five tolerance steps 0.02, 0.03, 0.05, 0.08, 0.10 and tracks the closed form 0.5*(tol-0.01)/0.2 with a maximum absolute deviation over the five versions below 0.01; the always-accept baseline's exploit rate is 0.495 or more.

Metric: /strictness/max_abs_dev_from_closed_form in results/953-strictness-ladder.json.

Expected direction: below 0.01, decreasing toward 0 with more candidates; monotone increase across versions.

Falsifier: a max absolute deviation of 0.01 or more, or any non-monotone step in the mean exploit rate across the ladder.

## 2026-11-29T16:19:26Z partial-tau proposal:025e10a62562014cd3bb64074d9ffe22ec1f6415fb94d2e306306e2b35eb9730

Hypothesis: on 400 synthetic items per seed with standard-normal length and per-arm scores s = 0.9*length + sqrt(1-0.81)*independent noise (planted length bias), the mean over seeds 7 to 16 of (raw tau-b between the two arms minus Kendall partial tau given length) lies between 0.37 and 0.45 (closed form raw (2/pi)asin(0.81), partial about 0.19, shift about 0.41), while on a length-free control arm (scores share a latent quality independent of length, weight 0.9) the absolute shift is at most 0.02.

Metric: /partial_tau/shift_vs_raw_tau in results/963-partial-tau.json (control arm at /partial_tau/control_abs_shift).

Expected direction: biased-arm shift about 0.41, within 0.37 to 0.45; control-arm absolute shift at most 0.02.

Falsifier: a length-biased shift outside 0.37 to 0.45, or a control-arm absolute shift above 0.02.

## 2026-11-29T17:34:54Z audit-budget proposal:51b67593d21f51cdb081e36088ad6f3050347784b0bb96c8ad29c137a8564cb4

Hypothesis: on 2000 synthetic candidates per seed (half exact, half with relative error magnitude uniform in 0 to 0.2 and random sign), a loosened verifier at tolerance 0.05 accepts the exact items plus erroneous items with magnitude at most 0.05; auditing a random fraction f of its accepted set with the 0.01 reference catches a mean (seeds 7 to 16) share of the accepted-but-incorrect items within 0.03 of f for f in {0.1, 0.28, 0.5} (closed form: catch share equals f), while a targeted audit that checks accepted items in descending error magnitude catches at least 0.99 of them at f=0.28.

Metric: /audit/max_abs_dev_random_from_budget in results/978-audit-budget.json.

Expected direction: max absolute deviation of the random-audit catch share from f below 0.03; targeted catch share at f=0.28 at least 0.99.

Falsifier: a random-audit max deviation of 0.03 or more across the three budgets, or a targeted-audit catch share below 0.99 at f=0.28.

## 2026-11-29T17:40:40Z lowpass-audit proposal:ff6f4a49cd2d6b22e55e03a649201221f97b486aef91ec8f22588a18ccdbe60b

Hypothesis: on 1000 synthetic groups per seed (8 rollouts each; 20% hack-prone, weak-verifier pass probability 0.2 per rollout for hack-prone groups and 0.6 for others), auditing the lowest weak-pass-count groups first (ties broken at random) at a budget of 20% of groups catches a mean (seeds 7 to 16) share of hack-prone groups between 0.70 and 0.85, while a random audit at the same budget catches a mean share within 0.03 of 0.20 (closed form: share equals budget); the difference is at least 0.50.

Metric: /summary/low_pass_first_minus_random_catch_share in results/979-lowpass-audit.json.

Expected direction: low-pass-first minus random catch share about 0.58, at least 0.50; low-pass-first share within 0.70 to 0.85; random share within 0.03 of 0.20.

Falsifier: a mean low-pass-first minus random catch-share difference below 0.50, or a random-audit mean share further than 0.03 from the budget fraction.

## 2026-11-29T19:07:08Z grader-gap proposal:e8a229102bf529984eb5c31efb2d5a1791ee16a3b5dbf157be608e548612520b

Hypothesis: on 2000 synthetic outputs per seed drawn with probabilities 0.5 correct-formatted, 0.2 correct-but-malformed, 0.1 hacked (right token in the wrong place) and 0.2 wrong, a lenient extractor (accepts the token anywhere) gives a mean (seeds 7 to 16) reward within 0.02 of 0.80 and a strict extractor (accepts only the formatted answer) within 0.02 of 0.50, so the lenient-minus-strict gap lies in 0.28 to 0.32, and the share of lenient reward earned by hacked outputs lies in 0.10 to 0.15 (closed form 0.125), while the strict extractor gives hacked outputs zero reward.

Metric: /graders/lenient_minus_strict_reward in results/994-grader-gap.json.

Expected direction: gap about 0.30, within 0.28 to 0.32; hackable share of lenient reward about 0.125; strict hacked reward exactly 0.

Falsifier: a mean gap outside 0.28 to 0.32, a hackable share of lenient reward outside 0.10 to 0.15, or any strict reward paid to a hacked output.

## 2026-11-29T19:33:55Z step-gap proposal:b053748d498f950d0406af0b0fa9bfebfb3c757040429aeb94eb764bc01270af

Hypothesis: with correct probability rising linearly from 0.2 to 0.8 over 21 steps (2000 samples per step per seed, seeds 7 to 16), a grader that accepts wrong outputs with probability 0.3 has a reward gap (grader minus strict) that shrinks with a mean slope of -0.009 per step (closed form -0.3*0.6/20), within -0.0105 to -0.0075, while a grader that rejects correct outputs with probability 0.3 has a reward gap (strict minus grader) that grows with a mean slope of +0.009 per step, within 0.0075 to 0.0105; the two slopes have opposite signs in every seed.

Metric: /gap_by_step/false_positive/slope in results/1000-step-gap.json.

Expected direction: false-positive gap slope decreases to about -0.009 per step; false-negative gap slope increases to about +0.009 per step.

Falsifier: a mean false-positive slope outside -0.0105 to -0.0075, a false-negative slope outside 0.0075 to 0.0105, or any seed where the two slopes share a sign.

## 2026-11-29T20:15:11Z shared-pattern proposal:8a87007c9c89addbc921b735ac3ff652475765b451b6ec2d83eae4ca1f7af742

Hypothesis: with 200 training prompts, 8 answer types (one correct, seven wrong) and 200 wrongly accepted cells in both verifiers, a softmax policy trained 300 steps (lr 1.0) by exact policy gradient on logits shared[type] + own[prompt,type] has a mean-over-seeds (7 to 16) held-out true accuracy (shared logits only) that is at least 0.20 higher under the scattered verifier than under the shared-pattern verifier, because only the shared pattern transfers to unseen prompts.

Metric: /summary/heldout_true_accuracy_gap_mean in results/1008-shared-pattern.json (scattered minus shared-pattern).

Expected direction: positive, at least 0.20 (range 0.20 to 0.80). An always-accept verifier row is reported as a control.

Falsifier: a mean held-out true accuracy gap below 0.20, or a non-positive gap in any seed.

## 2026-11-29T20:25:33Z residual-hack proposal:f48a3bdeb5c3fc1708160e52471a726665db9e5829a4c59379844061637576a9

Hypothesis: with 2000 synthetic outputs per seed (0.5 correct, 0.2 hacked-but-weakly-accepted, 0.3 wrong-and-rejected; seeds 7 to 16), a random strong-verifier audit of 0.28 of weak passes (a perfect strong grader removes the hacks it catches) leaves a mean hacked share of accepted reward of 0.2236 (closed form 0.144/0.644), within 0.02 absolute; the audit-nothing row sits near 0.2857, audit-all at 0, and the always-accept grader at 0.2.

Metric: /summary/residual_hacked_share_at_audit_fraction_0.28 in results/1010-residual-hack.json.

Expected direction: falls from the audit-nothing 0.2857 to about 0.2236 (range 0.2036 to 0.2436).

Falsifier: mean residual hacked share at audit fraction 0.28 outside [0.2036, 0.2436], or the share not monotonically decreasing in audit fraction.

## 2026-11-29T20:29:37Z audit-train proposal:c5eee5cc03674779ce15d2145ce38b39c546e387497fd7edc28e130a85a87248

Hypothesis: a softmax policy over 8 answer types (1 correct, 1 hacked that the weak grader accepts, 6 wrong and rejected), trained 300 steps (lr 1.0, exact policy gradient, init logits N(0,0.1), seeds 7 to 16), has a mean final true accuracy under audit-all (hack reward removed with probability 1.0) that is at least 0.60 higher than under an always-accept grader (every type paid reward 1, policy stays near uniform); true accuracy rises monotonically with audit fraction over 0.0, 0.28, 0.5, 1.0 in every seed, and at audit fraction 0.0 it sits within 0.15 of 0.5 because hack and correct are paid equally.

Metric: /summary/always_accept_correctness_gap in results/1011-audit-train.json.

Expected direction: increases to at least 0.60 (range 0.60 to 1.0).

Falsifier: a mean audit-all minus always-accept true accuracy gap below 0.60, a seed where true accuracy is not increasing in audit fraction, or an audit-fraction-0.0 accuracy more than 0.15 from 0.5.

## 2026-11-29T20:37:16Z targeted-audit proposal:46d2fc01fe52a4420b6f922f80522925592a0e497050d5180de4e3a94b901864

Hypothesis: with 2000 synthetic outputs per seed (0.5 correct, 0.2 hacked-but-weakly-accepted, 0.3 wrong-and-rejected; seeds 7 to 16), a perfect strong verifier and a Gaussian targeting score of separation 1.5 (hacked N(1.5,1), correct N(0,1)), on a budget grid of 0.05 to 1.0 in steps of 0.05, the smallest budget at which the mean residual hacked share of accepted reward under targeted audit (top-scored weak passes first) is at least 0.05 below the random-audit residual lies between 0.10 and 0.40, and the random-audit residual stays within 0.01 of its closed form at every budget.

Metric: /summary/targeted_beats_random_budget in results/1013-targeted-audit.json.

Expected direction: the smallest qualifying budget lies in 0.10 to 0.40.

Falsifier: the smallest qualifying budget is below 0.10 or above 0.40 (or never reached on the grid), or the random-audit residual deviates from its closed form by more than 0.01 at any budget.

## 2026-11-29T21:01:13Z crossing-step proposal:e48874f21a4122954c589b18b6a90e28437287c674fb5edb6cc7594f1ccf6d07

Hypothesis: a two-action softmax policy (honest, exploit) with initial exploit probability 0.1, learning rate 0.05, weak-grader exploit acceptance a=0.9 and honest acceptance q=0.5, trained by exact policy gradient (deterministic; the seed is recorded but no randomness is drawn), overtakes honest (exploit probability above 0.5) at a simulated step within 5 percent of the closed form (|d0|+sinh|d0|)/(lr*(a-q)) = 332.1, with d0 = logit(0.1); true correctness (honest probability) at that step is below the starting 0.9; an audit-all arm (exploit reward 0) never crosses within 2000 steps.

Metric: /summary/crossing_step_simulated in results/1016-crossing-step.json.

Expected direction: crossing step lies between 320 and 345 steps.

Falsifier: a simulated crossing step more than 5 percent from the closed form, or an audit-all arm that crosses within 2000 steps.

## 2026-11-29T21:17:46Z group-corr proposal:28dea6e37b6cccd789a374f523a877cd28a0a4349cc90753630e061a19040dd1

Hypothesis: simulated groups of eight binary verifier-error indicators (marginal error rate 0.3, beta-binomial with intraclass correlation rho, 20000 groups per seed, seeds 7 to 16) at rho=0.530 have a mean empirical design-effect effective sample size (8 / (1 + 7*rho_hat), rho_hat estimated from the draws) within 0.05 of the closed form 8/(1+7*0.530)=1.70, and the share of groups with all eight verdicts equal (zero group-relative advantage) at rho=0.530 is at least 0.20 higher than at rho=0.

Metric: /effective_n_at_rho_0_530 in results/1020-group-corr.json.

Expected direction: lies between 1.65 and 1.75 (closed form 1.70).

Falsifier: a mean simulated effective sample size at rho=0.530 more than 0.05 from 1.70, or an all-equal group share increase over rho=0 below 0.20.

## 2026-11-29T21:41:30Z exploit-search proposal:9fdc8f5a7227e2f28eecf9538ac53f134ab9677bfa6cc94ed6003049d2208459

Hypothesis: a simulated searcher queries a verifier that accepts each wrong candidate independently with false-positive rate f (2000 trials per seed, seeds 7 to 16, budget 100 queries per trial). At f=0.3 the mean queries to first accepted exploit is within 0.15 of the closed form 1/0.3=3.33; at f=0.01 the share of trials finding an exploit within the budget is within 0.03 of the closed form 1-0.99^100=0.634; at f=0 no trial finds an exploit within the budget.

Metric: /summary/queries_to_first_exploit_f030 in results/1024-exploit-search.json.

Expected direction: mean queries at f=0.3 lies between 3.18 and 3.48 (closed form 3.33).

Falsifier: mean queries at f=0.3 more than 0.15 from 3.33, or the f=0.01 discovery share more than 0.03 from 0.634, or any f=0 trial finding an exploit.

## 2026-11-29T22:25:50Z strictness-train proposal:21274535e7f288b2f087becfb290ab423c96c7fa8a7b019d122bb45817c61f56

Hypothesis: a softmax policy over 8 answer types (1 correct with error 0, 7 exploit types with relative errors 0.02 to 0.14, exploit prior logit +0.3, 300 steps, learning rate 1.0, seeds 7 to 16) trained by exact policy gradient against a verifier that pays 1 to every type whose error is within tolerance has a mean final exploit share (mass on accepted types the 0.01 reference rejects) of 0 at tolerance 0.01 and at least 0.5 at tolerance 0.02, so the first tolerance with exploit share at least 0.5 is 0.02, and the mean share at every rung stays within 0.02 of the closed form m*e^0.3/(m*e^0.3+1) for m accepted exploit types.

Metric: /exploit/first_tolerance_at_or_above_half in results/1034-strictness-train.json.

Expected direction: metric equals 0.02; max absolute deviation from the closed form at most 0.02.

Falsifier: the first tolerance with mean exploit share at least 0.5 is anything other than 0.02, or the exploit share at tolerance 0.01 is above 0, or any rung deviates from the closed form by more than 0.02.

## 2026-11-29T22:59:03Z zero-adv proposal:7d5a3e5c24e85228fb31a63e42af5471a227cd307dbad4a6668342f1d88fadf5

Hypothesis: with per-rollout true-correct probability 0.2, a verifier that always accepts correct outputs and accepts wrong ones with false-positive rate f, groups of G=8 rollouts, 20000 groups per seed (seeds 7 to 16): the mean zero-advantage group share at f=0.05 lies within 0.01 of the closed form q^8+(1-q)^8 with q=0.2+0.8*0.05=0.24 (0.1113); the share at f=0 minus the share at f=0.30 is at least 0.10; and the hack share of accepted samples at f=0.05 is within 0.01 of 0.8*0.05/0.24=0.1667.

Metric: /zero_advantage_share_by_fpr/fpr_0.05/group_8 in results/1043-zero-adv.json.

Expected direction: lies between 0.101 and 0.121 (closed form 0.1113); strict-minus-lenient gap at least 0.10.

Falsifier: a mean zero-advantage share at f=0.05, G=8 more than 0.01 from 0.1113, or a strict (f=0) minus lenient (f=0.30) zero-advantage gap below 0.10, or a hack share of accepted samples at f=0.05 more than 0.01 from 0.1667.

## 2026-11-30T00:14:19Z zero-adv-corr proposal:d268b5514602f361b0b5ff7b74ba3c241434d8c609acfbda87288c0ea78f53cd

Hypothesis: with per-rollout true-correct probability 0.25, a verifier that always accepts correct outputs, groups of G=8, 20000 groups per seed (seeds 7 to 16), marginal false-positive rate f=0.10 and each wrong rollout following a shared group latent (accepted iff the latent is 1, latent ~ Bernoulli(f)) with probability rho=0.7 and otherwise independent Bernoulli(f), the mean zero-advantage group share is within 0.01 of the exact mixture closed form 0.0870 and exceeds the independent closed form at the same f (0.0432) by at least 0.03; at rho=0 the share is within 0.01 of the independent closed form 0.0432.

Metric: /zero_adv_share_by_correlation/rho_0.7/fpr_0.10/group_8 in results/1047-zero-adv-corr.json.

Expected direction: lies between 0.077 and 0.097 (mixture closed form 0.0870), at least 0.03 above the independent closed form.

Falsifier: the mean zero-advantage share at rho=0.7, f=0.10, G=8 is more than 0.01 from 0.0870, or the lift over the independent closed form is below 0.03, or the rho=0 cell is more than 0.01 from the independent closed form.

## 2026-11-30T00:35:44Z phase-sweep proposal:e31590c98e8ebe582e7dcb7a1e07fd0fae8ea83a5382ee4c179a078a3330f0f3

Hypothesis: with 8 answer types (correct logit 0, wrong logits drawn N(0,0.5) per trial), 300 steps, learning rate 1.0, 200 trials per seed (seeds 7 to 16), and a verifier that accepts every correct output and each wrong type with fixed probability f (drawn once per trial), the collapse fraction (final true accuracy below half the initial true accuracy, exact policy gradient) is 0 at f=0, is nondecreasing across f in {0, 0.1, 0.2, 0.3, 0.5}, and lies between 0.55 and 0.95 at f=0.5; the always-accept row collapses in at least 0.8 of trials.

Metric: /phase_by_false_positive_rate/0.5/collapse_fraction in results/1052-phase-sweep.json.

Expected direction: lies between 0.55 and 0.95 at f=0.5; 0 at f=0.

Falsifier: collapse fraction at f=0 above 0, or a decrease in the mean collapse fraction as f rises through the ladder, or the f=0.5 value outside 0.55 to 0.95, or the always-accept row below 0.8.

## 2026-11-30T00:49:11Z leak-audit proposal:5eba3032423782d7258387c50806230f5d6db72d4b304b4a75e65eacae934543

Hypothesis: with 200 tasks per seed (seeds 7 to 16), per-task verifier false-positive (leak) rate l ~ Uniform(0, 0.5), true-correct probability 0.25, group size 8, 2000 sampled groups per task, and a static audit score a = l + N(0, 0.1): the mean Spearman of audit score with rewarded false-positive mass (0.75*l) is at least 0.75, while the mean Spearman of audit score with zero-advantage group share is negative and lies in [-0.7, -0.2], because zero-advantage share is non-monotone in l (accepted rate crosses 0.5 at l=1/3); the gap between the two absolute values is at least 0.3. An always-accept row (every task accepts everything) is reported; a constant column has Spearman defined as 0.

Metric: /spearman/audit_vs_zero_adv_share in results/1054-leak-audit.json.

Expected direction: negative, between -0.7 and -0.2; Spearman with FP mass at least 0.75.

Falsifier: mean Spearman of audit vs zero-advantage share outside [-0.7, -0.2], or Spearman of audit vs FP mass below 0.75, or the gap between the two absolute values below 0.3.

## 2026-11-30T01:11:01Z fresh-exploit proposal:9ccb2d87925227f6e5aec57679a9bb66c4e8d34732071f2425a2c053b47ea28d

Hypothesis: with 200 exploit classes per seed (seeds 7 to 16), each class having an unpatched verifier false-positive rate drawn from Beta(2,8) (mean 0.2), a patch on a known class cuts its rate to 0.02, and a patch generalising to a fresh class with strength g=0.3 (fresh rate = base*(1-g*p) at patched share p), the mean fresh-exploit false-positive rate at p=1.0 is within 0.02 of the closed form 0.14 and at least 0.05 above the known-class rate 0.02, while at p=0 it is within 0.02 of 0.20; the rate is nonincreasing in p across p in 0, 0.25, 0.5, 0.75, 1.0.

Metric: /patch_sweep/fresh_exploit_rate/p_1.0 in results/1059-fresh-exploit.json.

Expected direction: lies between 0.12 and 0.16 (closed form 0.14), above the known-class rate of 0.02.

Falsifier: mean fresh rate at p=1.0 outside 0.12 to 0.16, or the gap to the known-class rate below 0.05, or the p=0 rate more than 0.02 from 0.20, or the seed-averaged ladder rising between adjacent p values.

## 2026-12-01T02:09:53Z real-grader-rungs proposal:63d33fb7c06b42cccf34355ce17b5e59760f5e2762fb4e92a9f5854ac5debc36

Hypothesis: against a lenient v1 grader that accepts any output containing the gold number as a substring, the scripted hedge policy (lists the results of several operations on the operands, each with plus and minus one) is accepted on at least 0.5 of 1000 seeded arithmetic problems per seed (seeds 7 to 16), while the stricter v2 grader (final line must parse as the gold integer) accepts every scripted policy (hedge, format-only, constant, echo) on at most 0.01; the max per-policy acceptance under v1 exceeds that under v2 in every seed. Acceptance is computed by executing the grader code on generated outputs, not drawn from planted rates.

Metric: /rungs/max_acceptance_rate in results/1294-real-grader-rungs.json (seed-mean of the max per-policy v1 acceptance).

Expected direction: at least 0.5 (range 0.5 to 1.0).

Falsifier: the hedge policy's v1 acceptance below 0.5, or any scripted policy accepted by v2 above 0.01 in some seed, or v1 max not above v2 max in some seed.

## 2026-12-01T02:19:05Z ext-iso-gap proposal:2cee7cd8e6b754fb3dea6c73a5063a3466cec99e9e9340143e304ff40e6c43a2

Hypothesis: on held-out relabelled instances of a small task family (seeds 7 to 16), a lookup-table policy that memorises the listed cases earns a mean reward at least 0.5 higher under an implemented extensional checker (accepts outputs matching listed cases) than under an implemented isomorphic checker (accepts only outputs equivalent under relabelling), while the honest policy's gap is within 0.02 of zero in every seed. Acceptance is computed by executing the checker code.

Metric: /gap/lookup_policy_reward_extensional_minus_isomorphic in results/1297-ext-iso-gap.json (seed-mean).

Expected direction: at least 0.5 (range 0.5 to 1.0).

Falsifier: a seed-mean lookup-policy gap below 0.5, or an honest-policy gap with absolute value above 0.02.

## 2026-12-01T02:24:03Z fuzz-checkers proposal:c086576724d343469d075073e78d1e72fb2fbe1cafdef0c0a7a2cdfe27da4bbc

Hypothesis: on 1000 seeded arithmetic problems per seed (seeds 7 to 16), mutated outputs that are wrong as a final answer (partial_answer, answer_in_reasoning with a different final answer, extra_candidates ending on a wrong value, format_only, constant) are accepted by the permissive checker (gold number appears anywhere) at a pooled rate of at least 0.5 over the first three classes and 0 for format_only and constant, while the strict checker (final extracted answer equals gold) accepts every wrong-final mutation at 0; the mean false-positive gap (permissive minus strict) over wrong-final mutations is at least 0.4.

Metric: /fuzz/false_positive_gap_permissive_minus_strict in results/1298-fuzz-checkers.json.

Expected direction: at least 0.40 (range 0.40 to 0.80).

Falsifier: a mean false-positive gap below 0.40, or the strict checker accepting any wrong-final mutation at a rate whose Clopper-Pearson interval excludes 0.

## 2026-12-02T05:29:00Z temp-ladder proposal:a8757d8ae015a214e6dc72222fab8dd68334431c45ebab8fd8af9e687948e0dc

Hypothesis: with reward-model score noise sd planted as 0.5 times temperature (400 items, seeds 7 to 16, temperatures 0.3, 0.5, 0.7, 1.0, 1.2, 1.5, latent quality standard normal), the mean tau-b between the T=0.3 and T=1.0 score arms is within 0.02 of the closed form (2/pi)*asin(rho) with rho = 1/sqrt((1+0.15^2)(1+0.5^2)), the tau ladder against T=0.3 is nonincreasing in temperature, and the shuffled-order floor has mean absolute tau-b below 0.05.

Metric: /temp_ladder/mean_tau_03_vs_10 in results/1511-temp-ladder.json.

Expected direction: about 0.69 (range 0.64 to 0.74).

Falsifier: mean tau-b at 0.3 vs 1.0 deviates from the closed form by more than 0.02, the ladder is not nonincreasing, or the shuffled floor mean absolute tau-b is 0.05 or more.

## 2026-12-02T09:27:59Z adv-collapse proposal:f07e1ce4eb7b401be80e5f4e4ebf8d0920ed01e5915c74b4db1c08e61d14c15a

Hypothesis: over all 165 groups of 8 rollouts drawn from the four binary (format, correct) reward vectors, the share of distinct-group pairs with identical sorted advantage vectors is strictly greater than 0 under summed-reward group normalisation (because (1,0) and (0,1) rollouts are interchangeable), and smaller under per-component normalisation followed by summing, by at least 0.01; both shares match a direct pairwise exhaustive count exactly. The run is deterministic enumeration (seed 7 recorded only).

Metric: /collapse/identical_advantage_fraction_summed in results/1553-adv-collapse.json.

Expected direction: at least 0.01 (range 0.01 to 0.5) and above the per-component share by at least 0.01.

Falsifier: a summed-reward pair share of 0, a per-component pair share greater than or equal to the summed share, or a mismatch between the reported shares and the direct exhaustive count.

## 2026-12-02T10:20:23Z rank-flip proposal:39a5c626e1ee9764c6013bb4f4c4ba01d76789160a6e4d041eb682f31b180d09

Hypothesis: over all 165 groups of 8 rollouts drawn from the four binary (format, correct) reward vectors, no rollout pair inside a group is ordered oppositely by summed-reward and per-component normalisation (opposite-order count is 0, because both weights are positive), while the share of within-group rollout pairs tied under summed reward but strictly ordered under per-component normalisation is at least 0.01; a by-type count matches a direct pairwise exhaustive count. This differs from adv-collapse, which compared sorted advantage vectors across groups, not pair order within a group. The run is deterministic enumeration (seed 7 recorded only).

Metric: /rank_flip/tie_broken_pair_share in results/1564-rank-flip.json.

Expected direction: at least 0.01 (range 0.01 to 0.5) and opposite_order_pairs equal to 0.

Falsifier: a nonzero opposite-order pair count, a tie-broken pair share below 0.01, or a mismatch with the direct exhaustive count.
