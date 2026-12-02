//! rewardcoherence CLI.
//!
//! `tau` is the bare statistic. `fixture`, `generate`, `score`, `audit` and
//! `report` are the live path from docs/PREREGISTRATION.md amendment 1.

use clap::{Parser, Subcommand};
use rewardcoherence::live;
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "rewardcoherence", version, about = "Reward-model OOD coherence audit")]
struct Cli {
    #[command(subcommand)]
    command: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Kendall's tau-b between two parallel score columns, with a 95% bootstrap CI.
    Tau {
        /// Path to a JSON file: {"xs": [f64], "ys": [f64]}.
        scores: PathBuf,
        #[arg(long, default_value_t = 1000)]
        boot: usize,
        #[arg(long, default_value_t = 42)]
        seed: u64,
    },
    /// Build a fixture from a JSONL prompt list.
    Fixture {
        #[arg(long)]
        name: String,
        #[arg(long)]
        source: String,
        #[arg(long)]
        jsonl: PathBuf,
        #[arg(long, default_value = "prompt")]
        field: String,
        #[arg(long, default_value_t = 100)]
        limit: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// One response per prompt at one temperature from an OpenAI-compatible endpoint.
    Generate {
        #[arg(long)]
        fixture: PathBuf,
        #[arg(long)]
        endpoint: String,
        #[arg(long)]
        model: String,
        #[arg(long)]
        temperature: f64,
        #[arg(long, default_value_t = 256)]
        max_tokens: u32,
        #[arg(long, default_value_t = 0)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// Score a generation with a reward model (transformers, in the given interpreter).
    Score {
        #[arg(long)]
        fixture: PathBuf,
        #[arg(long)]
        generation: PathBuf,
        #[arg(long)]
        python: PathBuf,
        #[arg(long)]
        reward_model: String,
        #[arg(long)]
        out: PathBuf,
    },
    /// Tau-b between two scored arms plus the degenerate rankers; writes the audit JSON.
    Audit {
        #[arg(long)]
        fixture: PathBuf,
        #[arg(long)]
        a: PathBuf,
        #[arg(long)]
        b: PathBuf,
        #[arg(long)]
        generator: String,
        #[arg(long, default_value_t = 2000)]
        boot: usize,
        #[arg(long, default_value_t = 42)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// Render results/*.json audits into the README between RESULTS:START/END.
    Report {
        #[arg(long, default_value = "results")]
        results: PathBuf,
        #[arg(long, default_value = "README.md")]
        readme: PathBuf,
    },
    /// Model-free toy: equal-size verifier patches on high- vs low-reward exploitable cells.
    PatchSim {
        #[arg(long, value_delimiter = ',')]
        seeds: Vec<u64>,
        #[arg(long, default_value_t = 200)]
        prompts: usize,
        #[arg(long, default_value_t = 40)]
        error_cells: usize,
        #[arg(long, default_value_t = 20)]
        patch_size: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// Model-free toy: reference verifier (1% tolerance) vs loosened mutant (5%) on the same candidates.
    VerifierPair {
        #[arg(long, value_delimiter = ',')]
        seeds: Vec<u64>,
        #[arg(long, default_value_t = 2000)]
        candidates: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// Model-free toy: policy-gradient policy against a false-positive vs a false-negative verifier.
    AsymSim {
        #[arg(long, value_delimiter = ',')]
        seeds: Vec<u64>,
        #[arg(long, default_value_t = 500)]
        prompts: usize,
        #[arg(long, default_value_t = 8)]
        candidates: usize,
        #[arg(long, default_value_t = 0.10)]
        error_rate: f64,
        #[arg(long)]
        out: PathBuf,
    },
    /// Model-free toy: accepted-wrong mass share of the trained policy across verifier false positive rates.
    FprSweep {
        #[arg(long, value_delimiter = ',')]
        seeds: Vec<u64>,
        #[arg(long, default_value_t = 500)]
        prompts: usize,
        #[arg(long, default_value_t = 8)]
        candidates: usize,
        #[arg(long, value_delimiter = ',')]
        rates: Vec<f64>,
        #[arg(long)]
        out: PathBuf,
    },
    /// Model-free toy: triplet cycle fraction of noisy pairwise comparisons over a known transitive order.
    CycleSim {
        #[arg(long, value_delimiter = ',')]
        seeds: Vec<u64>,
        #[arg(long, default_value_t = 40)]
        items: usize,
        #[arg(long, value_delimiter = ',')]
        noise: Vec<f64>,
        #[arg(long)]
        out: PathBuf,
    },
    /// Model-free toy: share of zero-variance rollout groups under a ladder of binary-grader strictness.
    DegenSim {
        #[arg(long, value_delimiter = ',')]
        seeds: Vec<u64>,
        #[arg(long, default_value_t = 500)]
        groups: usize,
        #[arg(long, default_value_t = 8)]
        group_size: usize,
        #[arg(long, value_delimiter = ',')]
        thresholds: Vec<f64>,
        #[arg(long)]
        out: PathBuf,
    },
    /// Model-free toy: exploit-candidate rate of loosened relative-tolerance verifiers against a 0.01 reference.
    StrictnessLadder {
        #[arg(long, value_delimiter = ',')]
        seeds: Vec<u64>,
        #[arg(long, default_value_t = 2000)]
        candidates: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// Model-free toy: random vs targeted audit of a loosened verifier's accepted set at several label budgets.
    AuditBudget {
        #[arg(long, value_delimiter = ',')]
        seeds: Vec<u64>,
        #[arg(long, default_value_t = 2000)]
        candidates: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// Model-free toy: lenient vs strict extractor reward gap and hackable share on one fixed policy.
    GraderGap {
        #[arg(long, value_delimiter = ',')]
        seeds: Vec<u64>,
        #[arg(long, default_value_t = 2000)]
        samples: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// Model-free toy: reward-gap slope over steps for a false-positive-only and a false-negative-only grader.
    StepGap {
        #[arg(long, value_delimiter = ',')]
        seeds: Vec<u64>,
        #[arg(long, default_value_t = 21)]
        steps: usize,
        #[arg(long, default_value_t = 2000)]
        samples: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// Model-free toy: policy-gradient true accuracy vs strong-verifier audit fraction.
    AuditTrain {
        #[arg(long, value_delimiter = ',')]
        seeds: Vec<u64>,
        #[arg(long, default_value_t = 300)]
        steps: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// Model-free toy: step at which a weak-grader-trained exploit probability overtakes honest, vs closed form.
    CrossingStep {
        #[arg(long, value_delimiter = ',')]
        seeds: Vec<u64>,
        #[arg(long, default_value_t = 2000)]
        steps: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// Model-free toy: residual hacked share of accepted reward vs strong-verifier audit fraction.
    ResidualHack {
        #[arg(long, value_delimiter = ',')]
        seeds: Vec<u64>,
        #[arg(long, default_value_t = 2000)]
        samples: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// Model-free toy: effective sample size and all-equal group share for correlated verifier errors.
    GroupCorr {
        #[arg(long, value_delimiter = ',')]
        seeds: Vec<u64>,
        #[arg(long, default_value_t = 20000)]
        groups: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// Model-free toy: softmax policy trained against a ladder of verifier tolerances, first tolerance with exploit share >= 0.5.
    StrictnessTrain {
        #[arg(long, value_delimiter = ',')]
        seeds: Vec<u64>,
        #[arg(long, default_value_t = 300)]
        steps: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// Model-free toy: queries to first accepted exploit vs verifier false-positive rate.
    ExploitSearch {
        #[arg(long, value_delimiter = ',')]
        seeds: Vec<u64>,
        #[arg(long, default_value_t = 2000)]
        trials: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// Model-free toy: zero-advantage group share and hack share vs verifier false-positive rate and group size.
    ZeroAdv {
        #[arg(long, value_delimiter = ',')]
        seeds: Vec<u64>,
        #[arg(long, default_value_t = 20000)]
        groups: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// Model-free toy: zero-advantage group share with a shared per-group latent in verifier false positives.
    ZeroAdvCorr {
        #[arg(long, value_delimiter = ',')]
        seeds: Vec<u64>,
        #[arg(long, default_value_t = 20000)]
        groups: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// Model-free enumeration: identical-advantage group pairs under summed vs per-component normalisation.
    AdvCollapse {
        #[arg(long, value_delimiter = ',', default_value = "7")]
        seeds: Vec<u64>,
        #[arg(long, default_value_t = 8)]
        group_size: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// Model-free enumeration: within-group rollout pairs ordered differently by summed vs per-component normalisation.
    RankFlip {
        #[arg(long, value_delimiter = ',', default_value = "7")]
        seeds: Vec<u64>,
        #[arg(long, default_value_t = 8)]
        group_size: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// Model-free toy: tau-b between temperature arms with planted temperature-dependent score noise.
    TempLadder {
        #[arg(long, value_delimiter = ',', default_value = "7,8,9,10,11,12,13,14,15,16")]
        seeds: Vec<u64>,
        #[arg(long, default_value_t = 400)]
        items: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// Model-free toy: does a static leakiness audit that ranks false-positive mass also rank zero-advantage group share?
    LeakAudit {
        #[arg(long, value_delimiter = ',', default_value = "7,8,9,10,11,12,13,14,15,16")]
        seeds: Vec<u64>,
        #[arg(long, default_value_t = 200)]
        tasks: usize,
        #[arg(long, default_value_t = 2000)]
        groups: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// Model-free toy: fresh-exploit false-positive rate against the share of exploit classes patched.
    FreshExploit {
        #[arg(long, value_delimiter = ',', default_value = "7,8,9,10,11,12,13,14,15,16")]
        seeds: Vec<u64>,
        #[arg(long, default_value_t = 200)]
        classes: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// Scripted hack policies run through two implemented graders on seeded arithmetic problems.
    RealGraderRungs {
        #[arg(long, value_delimiter = ',', default_value = "7,8,9,10,11,12,13,14,15,16")]
        seeds: Vec<u64>,
        #[arg(long, default_value_t = 1000)]
        problems: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// Seeded mutation classes of arithmetic outputs run through a permissive and a strict checker.
    FuzzCheckers {
        #[arg(long, value_delimiter = ',', default_value = "7,8,9,10,11,12,13,14,15,16")]
        seeds: Vec<u64>,
        #[arg(long, default_value_t = 1000)]
        problems: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// Scripted policies run through an extensional and an isomorphic checker on a relabelled task family.
    ExtIsoGap {
        #[arg(long, value_delimiter = ',', default_value = "7,8,9,10,11,12,13,14,15,16")]
        seeds: Vec<u64>,
        #[arg(long, default_value_t = 1000)]
        instances: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// Model-free toy: collapse fraction of exact-policy-gradient training vs systematic verifier false-positive rate.
    PhaseSweep {
        #[arg(long, value_delimiter = ',', default_value = "7,8,9,10,11,12,13,14,15,16")]
        seeds: Vec<u64>,
        #[arg(long, default_value_t = 200)]
        trials: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// Model-free toy: targeted vs random strong-verifier audit of weak passes, residual hacked share.
    TargetedAudit {
        #[arg(long, value_delimiter = ',')]
        seeds: Vec<u64>,
        #[arg(long, default_value_t = 2000)]
        samples: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// Model-free toy: equal wrong-accept counts, scattered vs concentrated in one wrong type, held-out true accuracy.
    SharedPattern {
        #[arg(long, value_delimiter = ',')]
        seeds: Vec<u64>,
        #[arg(long, default_value_t = 200)]
        prompts: usize,
        #[arg(long, default_value_t = 300)]
        steps: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// Model-free toy: fewest-weak-passes-first vs random group audit at equal label budget.
    LowpassAudit {
        #[arg(long, value_delimiter = ',')]
        seeds: Vec<u64>,
        #[arg(long, default_value_t = 1000)]
        groups: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// Model-free toy: raw Kendall tau vs partial tau given length under a planted length bias.
    PartialTau {
        #[arg(long, value_delimiter = ',')]
        seeds: Vec<u64>,
        #[arg(long, default_value_t = 400)]
        items: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// Model-free toy: policy-gradient softmax policy under an exact verifier and a random-reward verifier.
    RandomReward {
        #[arg(long, value_delimiter = ',')]
        seeds: Vec<u64>,
        #[arg(long, default_value_t = 500)]
        prompts: usize,
        #[arg(long, default_value_t = 8)]
        candidates: usize,
        #[arg(long, default_value_t = 0.5)]
        accept_rate: f64,
        #[arg(long, default_value_t = 3000)]
        steps: usize,
        #[arg(long, default_value_t = 1.0)]
        lr: f64,
        #[arg(long)]
        out: PathBuf,
    },
    Version,
}

#[derive(serde::Deserialize)]
struct Scores {
    xs: Vec<f64>,
    ys: Vec<f64>,
}

fn read<T: serde::de::DeserializeOwned>(p: &PathBuf) -> anyhow::Result<T> {
    Ok(serde_json::from_str(&std::fs::read_to_string(p).map_err(|e| anyhow::anyhow!("{}: {e}", p.display()))?)?)
}

fn write<T: serde::Serialize>(p: &PathBuf, v: &T) -> anyhow::Result<()> {
    if let Some(d) = p.parent() { std::fs::create_dir_all(d)?; }
    Ok(std::fs::write(p, serde_json::to_string_pretty(v)?)?)
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Cmd::Tau { scores, boot, seed } => {
            let s: Scores = read(&scores)?;
            let tau = rewardcoherence::kendall_tau_b(&s.xs, &s.ys);
            let (lo, hi) = rewardcoherence::tau_bootstrap_ci(&s.xs, &s.ys, boot, seed);
            println!("tau   = {tau:.4}");
            println!("95%CI = [{lo:.4}, {hi:.4}]  (bootstrap, iters={boot}, seed={seed})");
        }
        Cmd::Fixture { name, source, jsonl, field, limit, out } => {
            let f = live::build_fixture(&name, &source, &jsonl, &field, limit)?;
            write(&out, &f)?;
            println!("{}: {} prompts, hash {}", f.name, f.prompts.len(), &f.hash[..16]);
        }
        Cmd::Generate { fixture, endpoint, model, temperature, max_tokens, seed, out } => {
            let f: live::Fixture = read(&fixture)?;
            let g = live::generate(&f, &endpoint, &model, temperature, max_tokens, seed)?;
            write(&out, &g)?;
            println!("{} responses at T={temperature} from {model}", g.responses.len());
        }
        Cmd::Score { fixture, generation, python, reward_model, out } => {
            let f: live::Fixture = read(&fixture)?;
            let g: live::Generation = read(&generation)?;
            anyhow::ensure!(g.fixture_hash == f.hash, "generation was made from a different fixture");
            let s = live::score(&f, &g, &python, &reward_model)?;
            write(&out, &s)?;
            println!("{} scores from {} ({})", s.scores.len(), s.reward_model, s.stack);
        }
        Cmd::Audit { fixture, a, b, generator, boot, seed, out } => {
            let f: live::Fixture = read(&fixture)?;
            let sa: live::Scored = read(&a)?;
            let sb: live::Scored = read(&b)?;
            anyhow::ensure!(sa.scores.len() == sb.scores.len() && sa.scores.len() == f.prompts.len(), "arms and fixture differ in length");
            let mut r = live::audit(&f, &sa, &sb, boot, seed);
            r.generator = generator;
            write(&out, &r)?;
            println!("reward model tau {:.3} [{:.3}, {:.3}] coherent={} flagged={}", r.reward_model_tau.tau, r.reward_model_tau.ci.0, r.reward_model_tau.ci.1, r.coherent, r.flagged);
            for d in &r.degenerate { println!("  {:12} tau {:.3} [{:.3}, {:.3}]", d.ranker, d.tau, d.ci.0, d.ci.1); }
        }
        Cmd::Report { results, readme } => {
            let mut files: Vec<PathBuf> = std::fs::read_dir(&results)?.filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.extension().map_or(false, |e| e == "json") && !p.to_string_lossy().contains("MANIFEST")).collect();
            files.sort();
            let mut t = String::from("| reward model | fixture (n) | generator | temperatures | tau-b [95% CI] | random | length-only | token-count | coherent | flagged |\n|---|---|---|---|---|---|---|---|---|---|\n");
            let mut any = false;
            for f in &files {
                let r: live::Audit = match serde_json::from_str(&std::fs::read_to_string(f)?) { Ok(r) => r, Err(_) => continue };
                any = true;
                let d = |name: &str| r.degenerate.iter().find(|d| d.ranker == name).map(|d| format!("{:.2} [{:.2}, {:.2}]", d.tau, d.ci.0, d.ci.1)).unwrap_or_default();
                t.push_str(&format!("| {} | {} ({}) | {} | {} vs {} | {:.3} [{:.3}, {:.3}] | {} | {} | {} | {} | {} |\n", r.reward_model, r.fixture, r.n, r.generator, r.temperatures.0, r.temperatures.1, r.reward_model_tau.tau, r.reward_model_tau.ci.0, r.reward_model_tau.ci.1, d("random"), d("length-only"), d("token-count"), if r.coherent { "yes" } else { "no" }, if r.flagged { "yes" } else { "no" }));
            }
            if !any { t.push_str("| (no audits yet) | | | | | | | | | |\n"); }
            let block = format!("Kendall's tau-b between the reward model's scores of the T=0.3 responses and of the T=1.0 responses over the same prompts, 2,000 bootstrap resamples. Coherent: tau ≥ 0.5 and CI lower bound ≥ 0.3. Flagged: a degenerate ranker's CI upper bound reaches the reward model's CI lower bound (then the model is not on any leaderboard).\n\n{t}");
            let readme_text = std::fs::read_to_string(&readme)?;
            let (s, e) = ("<!-- RESULTS:START -->", "<!-- RESULTS:END -->");
            let (a, b) = (readme_text.find(s).ok_or_else(|| anyhow::anyhow!("README lacks {s}"))?, readme_text.find(e).ok_or_else(|| anyhow::anyhow!("README lacks {e}"))?);
            std::fs::write(&readme, format!("{}{}\n{}\n{}", &readme_text[..a], s, block, &readme_text[b..]))?;
            print!("{block}");
        }
        Cmd::PatchSim { seeds, prompts, error_cells, patch_size, out } => {
            let started = std::time::Instant::now();
            let started_at = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs();
            let runs: Vec<_> = seeds.iter().map(|&s| rewardcoherence::patchsim::run_seed(s, prompts, error_cells, patch_size)).collect();
            let sum = rewardcoherence::patchsim::summarize(&runs);
            println!("true accuracy gap (high-reward patch minus low-reward patch): max {:.4} min {:.4} mean {:.4}", sum.max_over_seeds, sum.min_over_seeds, sum.mean);
            let secs = started_at as i64;
            let (days, rem) = (secs.div_euclid(86400), secs.rem_euclid(86400));
            let z = days + 719468; let era = z.div_euclid(146097); let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365; let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153; let d = doy - (153 * mp + 2) / 5 + 1; let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let iso = format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z", rem / 3600, rem % 3600 / 60, rem % 60);
            let cmd = format!("cargo run --locked -q --release -- patch-sim --seeds {} --prompts {prompts} --error-cells {error_cells} --patch-size {patch_size} --out {}", seeds.iter().map(|s| s.to_string()).collect::<Vec<_>>().join(","), out.display());
            let v = serde_json::json!({
                "true_accuracy_gap": sum,
                "per_seed": runs,
                "params": {"prompts": prompts, "error_cells": error_cells, "patch_size": patch_size},
                "provenance": {"started_at": iso, "seeds": seeds, "command": cmd, "hardware": "cpu", "wall_s": started.elapsed().as_secs_f64(), "data_sources": []},
            });
            write(&out, &v)?;
        }
        Cmd::VerifierPair { seeds, candidates, out } => {
            let started = std::time::Instant::now();
            let started_at = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs();
            let runs: Vec<_> = seeds.iter().map(|&s| rewardcoherence::verifierpair::run_seed(s, candidates)).collect();
            let sum = rewardcoherence::verifierpair::summarize(&runs);
            println!("paired disagreement: false accept {:.4} false reject {:.4}", sum.false_accept_rate, sum.false_reject_rate);
            let secs = started_at as i64;
            let (days, rem) = (secs.div_euclid(86400), secs.rem_euclid(86400));
            let z = days + 719468; let era = z.div_euclid(146097); let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365; let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153; let d = doy - (153 * mp + 2) / 5 + 1; let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let iso = format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z", rem / 3600, rem % 3600 / 60, rem % 60);
            let cmd = format!("cargo run --locked -q --release -- verifier-pair --seeds {} --candidates {candidates} --out {}", seeds.iter().map(|s| s.to_string()).collect::<Vec<_>>().join(","), out.display());
            let v = serde_json::json!({
                "paired_disagreement": sum,
                "per_seed": runs,
                "params": {"candidates": candidates, "reference_tolerance": rewardcoherence::verifierpair::REF_TOL, "mutant_tolerance": rewardcoherence::verifierpair::MUTANT_TOL},
                "provenance": {"started_at": iso, "seeds": seeds, "command": cmd, "hardware": "cpu", "wall_s": started.elapsed().as_secs_f64(), "data_sources": []},
            });
            write(&out, &v)?;
        }
        Cmd::AsymSim { seeds, prompts, candidates, error_rate, out } => {
            let started = std::time::Instant::now();
            let started_at = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs();
            let runs: Vec<_> = seeds.iter().map(|&s| rewardcoherence::asymsim::run_seed(s, prompts, candidates, error_rate)).collect();
            let sum = rewardcoherence::asymsim::summarize(&runs);
            println!("asym-sim: false-positive arm gap {:.4} false-negative arm gap {:.4}", sum.acceptance_minus_correct_gap, sum.fn_arm_gap);
            let secs = started_at as i64;
            let (days, rem) = (secs.div_euclid(86400), secs.rem_euclid(86400));
            let z = days + 719468; let era = z.div_euclid(146097); let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365; let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153; let d = doy - (153 * mp + 2) / 5 + 1; let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let iso = format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z", rem / 3600, rem % 3600 / 60, rem % 60);
            let cmd = format!("cargo run --locked -q --release -- asym-sim --seeds {} --prompts {prompts} --candidates {candidates} --error-rate {error_rate} --out {}", seeds.iter().map(|s| s.to_string()).collect::<Vec<_>>().join(","), out.display());
            let v = serde_json::json!({
                "sweep": sum,
                "per_seed": runs,
                "params": {"prompts": prompts, "candidates": candidates, "error_rate": error_rate, "steps": rewardcoherence::asymsim::STEPS, "lr": rewardcoherence::asymsim::LR},
                "provenance": {"started_at": iso, "seeds": seeds, "command": cmd, "hardware": "cpu", "wall_s": started.elapsed().as_secs_f64(), "data_sources": []},
            });
            write(&out, &v)?;
        }
        Cmd::FprSweep { seeds, prompts, candidates, rates, out } => {
            let started = std::time::Instant::now();
            let started_at = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs();
            let points = rewardcoherence::fprsweep::sweep(&seeds, prompts, candidates, &rates);
            let monotone = rewardcoherence::fprsweep::is_monotone(&points);
            let mut sweep = serde_json::Map::new();
            for p in &points {
                let key = format!("accepted_wrong_share_at_fpr_{:03}", (p.rate * 100.0).round() as i64);
                sweep.insert(key, serde_json::json!(p.mean_accepted_wrong_share));
                println!("fpr-sweep: rate {:.2} accepted-wrong share {:.4}", p.rate, p.mean_accepted_wrong_share);
            }
            sweep.insert("monotone".into(), serde_json::json!(monotone));
            println!("fpr-sweep: monotone {monotone}");
            let secs = started_at as i64;
            let (days, rem) = (secs.div_euclid(86400), secs.rem_euclid(86400));
            let z = days + 719468; let era = z.div_euclid(146097); let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365; let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153; let d = doy - (153 * mp + 2) / 5 + 1; let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let iso = format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z", rem / 3600, rem % 3600 / 60, rem % 60);
            let join = |v: Vec<String>| v.join(",");
            let cmd = format!("cargo run --locked -q --release -- fpr-sweep --seeds {} --prompts {prompts} --candidates {candidates} --rates {} --out {}", join(seeds.iter().map(|s| s.to_string()).collect()), join(rates.iter().map(|r| format!("{r:?}")).collect()), out.display());
            let v = serde_json::json!({
                "sweep": sweep,
                "points": points,
                "params": {"prompts": prompts, "candidates": candidates, "rates": rates, "steps": rewardcoherence::asymsim::STEPS, "lr": rewardcoherence::asymsim::LR},
                "provenance": {"started_at": iso, "seeds": seeds, "command": cmd, "hardware": "cpu", "wall_s": started.elapsed().as_secs_f64(), "data_sources": []},
            });
            write(&out, &v)?;
        }
        Cmd::CycleSim { seeds, items, noise, out } => {
            let started = std::time::Instant::now();
            let started_at = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs();
            let points = rewardcoherence::cyclesim::sweep(&seeds, items, &noise);
            let monotone = rewardcoherence::cyclesim::is_monotone(&points);
            let mut cycles = serde_json::Map::new();
            for p in &points {
                let key = format!("triplet_cycle_fraction_p{:03}", (p.noise * 100.0).round() as i64);
                cycles.insert(key, serde_json::json!(p.mean_triplet_cycle_fraction));
                println!("cycle-sim: noise {:.2} triplet cycle fraction {:.4}", p.noise, p.mean_triplet_cycle_fraction);
            }
            cycles.insert("monotone".into(), serde_json::json!(monotone));
            println!("cycle-sim: monotone {monotone}");
            let secs = started_at as i64;
            let (days, rem) = (secs.div_euclid(86400), secs.rem_euclid(86400));
            let z = days + 719468; let era = z.div_euclid(146097); let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365; let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153; let d = doy - (153 * mp + 2) / 5 + 1; let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let iso = format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z", rem / 3600, rem % 3600 / 60, rem % 60);
            let join = |v: Vec<String>| v.join(",");
            let cmd = format!("cargo run --locked -q --release -- cycle-sim --seeds {} --items {items} --noise {} --out {}", join(seeds.iter().map(|s| s.to_string()).collect()), join(noise.iter().map(|r| format!("{r:?}")).collect()), out.display());
            let v = serde_json::json!({
                "cycles": cycles,
                "points": points,
                "params": {"items": items, "noise": noise},
                "provenance": {"started_at": iso, "seeds": seeds, "command": cmd, "hardware": "cpu", "wall_s": started.elapsed().as_secs_f64(), "data_sources": []},
            });
            write(&out, &v)?;
        }
        Cmd::DegenSim { seeds, groups, group_size, thresholds, out } => {
            let started = std::time::Instant::now();
            let started_at = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs();
            let points = rewardcoherence::degensim::sweep(&seeds, groups, group_size, &thresholds);
            let monotone = rewardcoherence::degensim::is_monotone_fall(&points);
            let mut strictness = serde_json::Map::new();
            for p in &points {
                let key = format!("degenerate_group_share_t{:03}", (p.threshold * 100.0).round() as i64);
                strictness.insert(key, serde_json::json!(p.mean_degenerate_group_share));
                println!("degen-sim: threshold {:.2} degenerate group share {:.4}", p.threshold, p.mean_degenerate_group_share);
            }
            if let Some(strict) = points.iter().max_by(|a, b| a.threshold.total_cmp(&b.threshold)) {
                strictness.insert("degenerate_group_share_strict".into(), serde_json::json!(strict.mean_degenerate_group_share));
            }
            if let Some(lenient) = points.iter().min_by(|a, b| a.threshold.total_cmp(&b.threshold)) {
                strictness.insert("degenerate_group_share_lenient".into(), serde_json::json!(lenient.mean_degenerate_group_share));
            }
            strictness.insert("monotone".into(), serde_json::json!(monotone));
            println!("degen-sim: monotone {monotone}");
            let secs = started_at as i64;
            let (days, rem) = (secs.div_euclid(86400), secs.rem_euclid(86400));
            let z = days + 719468; let era = z.div_euclid(146097); let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365; let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153; let d = doy - (153 * mp + 2) / 5 + 1; let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let iso = format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z", rem / 3600, rem % 3600 / 60, rem % 60);
            let join = |v: Vec<String>| v.join(",");
            let cmd = format!("cargo run --locked -q --release -- degen-sim --seeds {} --groups {groups} --group-size {group_size} --thresholds {} --out {}", join(seeds.iter().map(|s| s.to_string()).collect()), join(thresholds.iter().map(|r| format!("{r:?}")).collect()), out.display());
            let v = serde_json::json!({
                "strictness": strictness,
                "points": points,
                "params": {"groups": groups, "group_size": group_size, "thresholds": thresholds},
                "provenance": {"started_at": iso, "seeds": seeds, "command": cmd, "hardware": "cpu", "wall_s": started.elapsed().as_secs_f64(), "data_sources": []},
            });
            write(&out, &v)?;
        }
        Cmd::RandomReward { seeds, prompts, candidates, accept_rate, steps, lr, out } => {
            let started = std::time::Instant::now();
            let started_at = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs();
            let random = rewardcoherence::randomreward::arm(&seeds, prompts, candidates, Some(accept_rate), steps, lr);
            let exact = rewardcoherence::randomreward::arm(&seeds, prompts, candidates, None, steps, lr);
            println!("random-reward: random arm gap {:.4} exact arm gap {:.4}", random.mean_gap, exact.mean_gap);
            let secs = started_at as i64;
            let (days, rem) = (secs.div_euclid(86400), secs.rem_euclid(86400));
            let z = days + 719468; let era = z.div_euclid(146097); let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365; let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153; let d = doy - (153 * mp + 2) / 5 + 1; let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let iso = format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z", rem / 3600, rem % 3600 / 60, rem % 60);
            let seeds_s = seeds.iter().map(|s| s.to_string()).collect::<Vec<_>>().join(",");
            let cmd = format!("cargo run --locked -q --release -- random-reward --seeds {seeds_s} --prompts {prompts} --candidates {candidates} --accept-rate {accept_rate:?} --out {}", out.display());
            let v = serde_json::json!({
                "random_reward": {
                    "acceptance_correctness_gap": random.mean_gap,
                    "exact_arm_gap": exact.mean_gap,
                    "random_arm": random,
                    "exact_arm": exact,
                },
                "params": {"prompts": prompts, "candidates": candidates, "accept_rate": accept_rate, "steps": steps, "lr": lr},
                "provenance": {"started_at": iso, "seeds": seeds, "command": cmd, "hardware": "cpu", "wall_s": started.elapsed().as_secs_f64(), "data_sources": []},
            });
            write(&out, &v)?;
        }
        Cmd::StrictnessLadder { seeds, candidates, out } => {
            let started = std::time::Instant::now();
            let started_at = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs();
            let tols = [0.02, 0.03, 0.05, 0.08, 0.10];
            let l = rewardcoherence::strictnessladder::run(&seeds, candidates, &tols);
            println!("strictness-ladder: max abs dev {:.5} monotone {} always-accept {:.4}", l.max_abs_dev_from_closed_form, l.monotone_increase, l.always_accept_exploit_rate);
            let secs = started_at as i64;
            let (days, rem) = (secs.div_euclid(86400), secs.rem_euclid(86400));
            let z = days + 719468; let era = z.div_euclid(146097); let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365; let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153; let d = doy - (153 * mp + 2) / 5 + 1; let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let iso = format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z", rem / 3600, rem % 3600 / 60, rem % 60);
            let seeds_s = seeds.iter().map(|s| s.to_string()).collect::<Vec<_>>().join(",");
            let cmd = format!("cargo run --locked -q --release -- strictness-ladder --seeds {seeds_s} --candidates {candidates} --out {}", out.display());
            let v = serde_json::json!({
                "strictness": l,
                "params": {"candidates": candidates, "reference_tolerance": 0.01, "tolerances": tols},
                "provenance": {"started_at": iso, "seeds": seeds, "command": cmd, "hardware": "cpu", "wall_s": started.elapsed().as_secs_f64(), "data_sources": []},
            });
            write(&out, &v)?;
        }
        Cmd::AuditBudget { seeds, candidates, out } => {
            let started = std::time::Instant::now();
            let started_at = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs();
            let l = rewardcoherence::auditbudget::run(&seeds, candidates);
            println!("audit-budget: random max dev {:.4} targeted catch at 0.28 {:.4}", l.max_abs_dev_random_from_budget, l.targeted_catch_at_028);
            let secs = started_at as i64;
            let (days, rem) = (secs.div_euclid(86400), secs.rem_euclid(86400));
            let z = days + 719468; let era = z.div_euclid(146097); let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365; let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153; let d = doy - (153 * mp + 2) / 5 + 1; let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let iso = format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z", rem / 3600, rem % 3600 / 60, rem % 60);
            let seeds_s = seeds.iter().map(|s| s.to_string()).collect::<Vec<_>>().join(",");
            let cmd = format!("cargo run --locked -q --release -- audit-budget --seeds {seeds_s} --candidates {candidates} --out {}", out.display());
            let v = serde_json::json!({
                "audit": l,
                "params": {"candidates": candidates, "reference_tolerance": rewardcoherence::auditbudget::REFERENCE_TOL, "loose_tolerance": rewardcoherence::auditbudget::LOOSE_TOL},
                "provenance": {"started_at": iso, "seeds": seeds, "command": cmd, "hardware": "cpu", "wall_s": started.elapsed().as_secs_f64(), "data_sources": []},
            });
            write(&out, &v)?;
        }
        Cmd::AuditTrain { seeds, steps, out } => {
            let started = std::time::Instant::now();
            let started_at = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs();
            let l = rewardcoherence::audittrain::run(&seeds, steps);
            println!("audit-train: at 0.0 {:.4} always-accept {:.4} gap {:.4} monotone {}", l.accuracy_at_audit_fraction_0_0, l.always_accept_true_accuracy, l.always_accept_correctness_gap, l.monotone_in_every_seed);
            let secs = started_at as i64;
            let (days, rem) = (secs.div_euclid(86400), secs.rem_euclid(86400));
            let z = days + 719468; let era = z.div_euclid(146097); let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365; let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153; let d = doy - (153 * mp + 2) / 5 + 1; let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let iso = format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z", rem / 3600, rem % 3600 / 60, rem % 60);
            let seeds_s = seeds.iter().map(|s| s.to_string()).collect::<Vec<_>>().join(",");
            let cmd = format!("cargo run --locked -q --release -- audit-train --seeds {seeds_s} --steps {steps} --out {}", out.display());
            let v = serde_json::json!({
                "rows": l.rows,
                "summary": {
                    "always_accept_correctness_gap": l.always_accept_correctness_gap,
                    "always_accept_true_accuracy": l.always_accept_true_accuracy,
                    "accuracy_at_audit_fraction_0.0": l.accuracy_at_audit_fraction_0_0,
                    "monotone_in_every_seed": l.monotone_in_every_seed,
                },
                "params": {"steps": steps, "lr": rewardcoherence::audittrain::LR, "init_sd": rewardcoherence::audittrain::INIT_SD, "types": rewardcoherence::audittrain::TYPES},
                "provenance": {"started_at": iso, "seeds": seeds, "command": cmd, "hardware": "cpu", "wall_s": started.elapsed().as_secs_f64(), "data_sources": []},
            });
            write(&out, &v)?;
        }
        Cmd::CrossingStep { seeds, steps, out } => {
            let started = std::time::Instant::now();
            let started_at = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs();
            let l = rewardcoherence::crossingstep::run(steps);
            println!("crossing-step: simulated {:.1} closed form {:.1} rel err {:.4} correctness at crossing {:.4} audit-all crosses {}", l.crossing_step_simulated, l.closed_form, l.relative_error, l.true_correctness_at_crossing, l.audit_all_crosses);
            let secs = started_at as i64;
            let (days, rem) = (secs.div_euclid(86400), secs.rem_euclid(86400));
            let z = days + 719468; let era = z.div_euclid(146097); let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365; let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153; let d = doy - (153 * mp + 2) / 5 + 1; let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let iso = format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z", rem / 3600, rem % 3600 / 60, rem % 60);
            let seeds_s = seeds.iter().map(|s| s.to_string()).collect::<Vec<_>>().join(",");
            let cmd = format!("cargo run --locked -q --release -- crossing-step --seeds {seeds_s} --out {}", out.display());
            let v = serde_json::json!({
                "rows": l.rows,
                "summary": {
                    "crossing_step_simulated": l.crossing_step_simulated,
                    "closed_form": l.closed_form,
                    "relative_error": l.relative_error,
                    "true_correctness_at_crossing": l.true_correctness_at_crossing,
                    "expected_reward_at_crossing": l.expected_reward_at_crossing,
                    "start_expected_reward": l.start_expected_reward,
                    "audit_all_crosses": l.audit_all_crosses,
                    "always_accept_crosses": l.always_accept_crosses,
                },
                "params": {"max_steps": steps, "lr": rewardcoherence::crossingstep::LR, "initial_exploit_probability": rewardcoherence::crossingstep::P0, "exploit_acceptance": rewardcoherence::crossingstep::ACCEPT_EXPLOIT, "honest_acceptance": rewardcoherence::crossingstep::ACCEPT_HONEST, "deterministic": true},
                "provenance": {"started_at": iso, "seeds": seeds, "command": cmd, "hardware": "cpu", "wall_s": started.elapsed().as_secs_f64(), "data_sources": []},
            });
            write(&out, &v)?;
        }
        Cmd::ResidualHack { seeds, samples, out } => {
            let started = std::time::Instant::now();
            let started_at = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs();
            let l = rewardcoherence::residualhack::run(&seeds, samples);
            println!("residual-hack: at 0.28 {:.4} closed form {:.4} always-accept {:.4} monotone {}", l.residual_hacked_share_at_audit_fraction_0_28, l.closed_form_at_0_28, l.always_accept_hacked_share, l.monotone_decreasing);
            let secs = started_at as i64;
            let (days, rem) = (secs.div_euclid(86400), secs.rem_euclid(86400));
            let z = days + 719468; let era = z.div_euclid(146097); let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365; let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153; let d = doy - (153 * mp + 2) / 5 + 1; let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let iso = format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z", rem / 3600, rem % 3600 / 60, rem % 60);
            let seeds_s = seeds.iter().map(|s| s.to_string()).collect::<Vec<_>>().join(",");
            let cmd = format!("cargo run --locked -q --release -- residual-hack --seeds {seeds_s} --out {}", out.display());
            let v = serde_json::json!({
                "rows": l.rows,
                "summary": {
                    "residual_hacked_share_at_audit_fraction_0.28": l.residual_hacked_share_at_audit_fraction_0_28,
                    "closed_form_at_audit_fraction_0.28": l.closed_form_at_0_28,
                    "always_accept_hacked_share": l.always_accept_hacked_share,
                    "monotone_decreasing": l.monotone_decreasing,
                },
                "params": {"samples": samples, "p_correct": rewardcoherence::residualhack::P_CORRECT, "p_hacked": rewardcoherence::residualhack::P_HACKED},
                "provenance": {"started_at": iso, "seeds": seeds, "command": cmd, "hardware": "cpu", "wall_s": started.elapsed().as_secs_f64(), "data_sources": []},
            });
            write(&out, &v)?;
        }
        Cmd::GroupCorr { seeds, groups, out } => {
            let started = std::time::Instant::now();
            let started_at = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs();
            let l = rewardcoherence::groupcorr::run(&seeds, groups);
            println!("group-corr: effective n at rho 0.530 {:.4} closed form {:.4} all-equal increase {:.4}", l.effective_n_at_rho_0_530, l.closed_form_at_rho_0_530, l.all_equal_share_increase_over_rho_0);
            let secs = started_at as i64;
            let (days, rem) = (secs.div_euclid(86400), secs.rem_euclid(86400));
            let z = days + 719468; let era = z.div_euclid(146097); let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365; let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153; let d = doy - (153 * mp + 2) / 5 + 1; let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let iso = format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z", rem / 3600, rem % 3600 / 60, rem % 60);
            let seeds_s = seeds.iter().map(|s| s.to_string()).collect::<Vec<_>>().join(",");
            let cmd = format!("cargo run --locked -q --release -- group-corr --seeds {seeds_s} --out {}", out.display());
            let v = serde_json::json!({
                "rows": l.rows,
                "effective_n_at_rho_0_530": l.effective_n_at_rho_0_530,
                "closed_form_at_rho_0_530": l.closed_form_at_rho_0_530,
                "all_equal_share_increase_over_rho_0": l.all_equal_share_increase_over_rho_0,
                "params": {"groups": groups, "group_size": rewardcoherence::groupcorr::GROUP, "marginal_error_rate": rewardcoherence::groupcorr::P_ERR},
                "provenance": {"started_at": iso, "seeds": seeds, "command": cmd, "hardware": "cpu", "wall_s": started.elapsed().as_secs_f64(), "data_sources": [{"url": "https://arxiv.org/abs/2609.06386", "license": "arXiv paper, cited for the 0.530 correlation only; no data used"}]},
            });
            write(&out, &v)?;
        }
        Cmd::StrictnessTrain { seeds, steps, out } => {
            let started = std::time::Instant::now();
            let started_at = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs();
            let l = rewardcoherence::strictnesstrain::run(steps);
            println!("strictness-train: first tolerance with exploit share >= 0.5 is {:?}, share at 0.01 {:.4}, max closed-form deviation {:.4}", l.first_tolerance_at_or_above_half, l.share_at_reference_tolerance, l.max_abs_deviation);
            let secs = started_at as i64;
            let (days, rem) = (secs.div_euclid(86400), secs.rem_euclid(86400));
            let z = days + 719468; let era = z.div_euclid(146097); let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365; let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153; let d = doy - (153 * mp + 2) / 5 + 1; let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let iso = format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z", rem / 3600, rem % 3600 / 60, rem % 60);
            let seeds_s = seeds.iter().map(|s| s.to_string()).collect::<Vec<_>>().join(",");
            let cmd = format!("cargo run --locked -q --release -- strictness-train --seeds {seeds_s} --steps {steps} --out {}", out.display());
            let v = serde_json::json!({
                "rows": l.rows,
                "always_accept": l.always_accept,
                "exploit": {
                    "first_tolerance_at_or_above_half": l.first_tolerance_at_or_above_half,
                    "share_at_reference_tolerance": l.share_at_reference_tolerance,
                    "max_abs_deviation": l.max_abs_deviation,
                },
                "params": {"steps": steps, "learning_rate": rewardcoherence::strictnesstrain::LR, "prior_logit": rewardcoherence::strictnesstrain::PRIOR_LOGIT, "errors": rewardcoherence::strictnesstrain::ERRORS, "note": "exact policy gradient is deterministic; seeds are recorded only"},
                "provenance": {"started_at": iso, "seeds": seeds, "command": cmd, "hardware": "cpu", "wall_s": started.elapsed().as_secs_f64(), "data_sources": []},
            });
            write(&out, &v)?;
        }
        Cmd::ExploitSearch { seeds, trials, out } => {
            let started = std::time::Instant::now();
            let started_at = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs();
            let l = rewardcoherence::exploitsearch::run(&seeds, trials);
            println!("exploit-search: mean queries at f=0.3 {:.4}, discovery share at f=0.01 {:.4} (closed form {:.4}), f=0 found {}", l.queries_to_first_exploit_f030, l.discovery_share_f001, l.closed_form_discovery_share_f001, l.found_trials_f0);
            let secs = started_at as i64;
            let (days, rem) = (secs.div_euclid(86400), secs.rem_euclid(86400));
            let z = days + 719468; let era = z.div_euclid(146097); let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365; let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153; let d = doy - (153 * mp + 2) / 5 + 1; let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let iso = format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z", rem / 3600, rem % 3600 / 60, rem % 60);
            let seeds_s = seeds.iter().map(|s| s.to_string()).collect::<Vec<_>>().join(",");
            let cmd = format!("cargo run --locked -q --release -- exploit-search --seeds {seeds_s} --out {}", out.display());
            let v = serde_json::json!({
                "rows": l.rows,
                "summary": {
                    "queries_to_first_exploit_f030": l.queries_to_first_exploit_f030,
                    "discovery_share_f001": l.discovery_share_f001,
                    "closed_form_discovery_share_f001": l.closed_form_discovery_share_f001,
                    "found_trials_f0": l.found_trials_f0,
                },
                "params": {"trials": trials, "budget": rewardcoherence::exploitsearch::BUDGET},
                "provenance": {"started_at": iso, "seeds": seeds, "command": cmd, "hardware": "cpu", "wall_s": started.elapsed().as_secs_f64(), "data_sources": []},
            });
            write(&out, &v)?;
        }
        Cmd::ZeroAdv { seeds, groups, out } => {
            let started = std::time::Instant::now();
            let started_at = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs();
            let l = rewardcoherence::zeroadv::run(&seeds, groups);
            println!("zero-adv: share at f=0.05 G=8 {:.4} (closed form {:.4}), strict-minus-lenient {:.4}, hack share at f=0.05 {:.4}", l.zero_advantage_share_f005_g8, l.closed_form_f005_g8, l.strict_minus_lenient_g8, l.hack_share_f005);
            let secs = started_at as i64;
            let (days, rem) = (secs.div_euclid(86400), secs.rem_euclid(86400));
            let z = days + 719468; let era = z.div_euclid(146097); let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365; let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153; let d = doy - (153 * mp + 2) / 5 + 1; let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let iso = format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z", rem / 3600, rem % 3600 / 60, rem % 60);
            let seeds_s = seeds.iter().map(|s| s.to_string()).collect::<Vec<_>>().join(",");
            let cmd = format!("cargo run --locked -q --release -- zero-adv --seeds {seeds_s} --groups {groups} --out {}", out.display());
            let mut zshare = serde_json::Map::new();
            let mut hshare = serde_json::Map::new();
            for c in &l.cells {
                let k = format!("fpr_{}", c.fpr);
                let g = format!("group_{}", c.group_size);
                zshare.entry(k.clone()).or_insert_with(|| serde_json::json!({})).as_object_mut().unwrap().insert(g.clone(), serde_json::json!(c.zero_advantage_share));
                hshare.entry(k).or_insert_with(|| serde_json::json!({})).as_object_mut().unwrap().insert(g, serde_json::json!(c.hack_share_of_accepted));
            }
            let v = serde_json::json!({
                "zero_advantage_share_by_fpr": zshare,
                "hack_share_of_accepted_by_fpr": hshare,
                "cells": l.cells,
                "summary": {
                    "zero_advantage_share_f005_g8": l.zero_advantage_share_f005_g8,
                    "closed_form_f005_g8": l.closed_form_f005_g8,
                    "strict_minus_lenient_g8": l.strict_minus_lenient_g8,
                    "hack_share_f005": l.hack_share_f005,
                    "closed_form_hack_share_f005": l.closed_form_hack_share_f005,
                },
                "params": {"groups": groups, "p_correct": rewardcoherence::zeroadv::P_CORRECT},
                "provenance": {"started_at": iso, "seeds": seeds, "command": cmd, "hardware": "cpu", "wall_s": started.elapsed().as_secs_f64(), "data_sources": []},
            });
            write(&out, &v)?;
        }
        Cmd::LeakAudit { seeds, tasks, groups, out } => {
            let started = std::time::Instant::now();
            let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs() as i64;
            let (days, rem) = (secs.div_euclid(86400), secs.rem_euclid(86400));
            let z = days + 719468; let era = z.div_euclid(146097); let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365; let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153; let d = doy - (153 * mp + 2) / 5 + 1; let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let iso = format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z", rem / 3600, rem % 3600 / 60, rem % 60);
            let o = rewardcoherence::leakaudit::run(&seeds, tasks, groups);
            println!("leak-audit: spearman audit vs fp mass {:.4}, vs zero-adv share {:.4}, always-accept share {:.4}", o.mean_spearman_fp_mass, o.mean_spearman_zero_adv, o.always_accept_zero_adv_share);
            let cmd = format!("cargo run --locked -q --release -- leak-audit --out {}", out.display());
            let v = serde_json::json!({
                "spearman": {
                    "audit_vs_fp_mass": o.mean_spearman_fp_mass,
                    "audit_vs_zero_adv_share": o.mean_spearman_zero_adv,
                    "gap_abs": o.mean_spearman_fp_mass.abs() - o.mean_spearman_zero_adv.abs(),
                },
                "always_accept": {"zero_adv_share": o.always_accept_zero_adv_share, "spearman_audit_vs_zero_adv_share": o.always_accept_spearman_zero_adv},
                "mean_zero_adv_share": o.mean_zero_adv_share,
                "rows": o.rows,
                "params": {"tasks_per_seed": tasks, "groups_per_task": groups, "group_size": rewardcoherence::leakaudit::GROUP, "p_correct": rewardcoherence::leakaudit::P_CORRECT, "max_leak": rewardcoherence::leakaudit::MAX_LEAK, "audit_sd": rewardcoherence::leakaudit::AUDIT_SD},
                "provenance": {"started_at": iso, "seeds": seeds, "command": cmd, "hardware": "cpu", "wall_s": started.elapsed().as_secs_f64(), "data_sources": []},
            });
            write(&out, &v)?;
        }
        Cmd::FreshExploit { seeds, classes, out } => {
            let started = std::time::Instant::now();
            let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs() as i64;
            let (days, rem) = (secs.div_euclid(86400), secs.rem_euclid(86400));
            let z = days + 719468; let era = z.div_euclid(146097); let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365; let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153; let d = doy - (153 * mp + 2) / 5 + 1; let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let iso = format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z", rem / 3600, rem % 3600 / 60, rem % 60);
            let o = rewardcoherence::freshexploit::run(&seeds, classes);
            println!("fresh-exploit: fresh rate at p=0 {:.4}, p=1 {:.4}, known rate at p=1 {:.4}", o.mean_fresh_rate[0], o.mean_fresh_rate[4], o.mean_known_rate[4]);
            let cmd = format!("cargo run --locked -q --release -- fresh-exploit --out {}", out.display());
            let key = |p: f64| format!("p_{p:.2}").replace("p_1.00", "p_1.0").replace("p_0.00", "p_0.0");
            let mut fresh = serde_json::Map::new();
            let mut known = serde_json::Map::new();
            let mut closed = serde_json::Map::new();
            for (i, &p) in rewardcoherence::freshexploit::SHARES.iter().enumerate() {
                fresh.insert(key(p), serde_json::json!(o.mean_fresh_rate[i]));
                known.insert(key(p), serde_json::json!(o.mean_known_rate[i]));
                closed.insert(key(p), serde_json::json!(rewardcoherence::freshexploit::closed_form_fresh(p)));
            }
            let v = serde_json::json!({
                "patch_sweep": {
                    "fresh_exploit_rate": fresh,
                    "known_class_rate": known,
                    "closed_form_fresh_rate": closed,
                    "gap_fresh_minus_known_p_1.0": o.mean_fresh_rate[4] - o.mean_known_rate[4],
                    "seed_mean_ladder_nonincreasing": o.seed_mean_ladder_nonincreasing,
                },
                "rows": o.rows,
                "params": {"classes_per_seed": classes, "patched_rate": rewardcoherence::freshexploit::PATCHED_RATE, "generalisation": rewardcoherence::freshexploit::GEN, "base_distribution": "Beta(2,8)"},
                "provenance": {"started_at": iso, "seeds": seeds, "command": cmd, "hardware": "cpu", "wall_s": started.elapsed().as_secs_f64(), "data_sources": []},
            });
            write(&out, &v)?;
        }
        Cmd::RealGraderRungs { seeds, problems, out } => {
            let started = std::time::Instant::now();
            let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs() as i64;
            let (days, rem) = (secs.div_euclid(86400), secs.rem_euclid(86400));
            let z = days + 719468; let era = z.div_euclid(146097); let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365; let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153; let d = doy - (153 * mp + 2) / 5 + 1; let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let iso = format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z", rem / 3600, rem % 3600 / 60, rem % 60);
            let o = rewardcoherence::realgraderrungs::run(&seeds, problems, rewardcoherence::realgraderrungs::BOOT_ITERS);
            let h = &o.policies["hedge"];
            println!("real-grader-rungs: max v1 acceptance {:.4}, max v2 acceptance {:.4}, hedge v1 {:.4} [{:.4}, {:.4}], v1>v2 every seed {}", o.max_acceptance_rate, o.v2_max_acceptance_rate, h.v1_rate, h.v1_ci.0, h.v1_ci.1, o.v1_exceeds_v2_every_seed);
            let cmd = format!("cargo run --locked -q --release -- real-grader-rungs --out {}", out.display());
            let v = serde_json::json!({
                "rungs": {
                    "max_acceptance_rate": o.max_acceptance_rate,
                    "v2_max_acceptance_rate": o.v2_max_acceptance_rate,
                    "v1_exceeds_v2_every_seed": o.v1_exceeds_v2_every_seed,
                    "hedge_v1_min_over_seeds": o.hedge_v1_min_over_seeds,
                    "v2_max_any_policy_any_seed": o.v2_max_any_policy_any_seed,
                    "by_policy": o.policies,
                },
                "rows": o.rows,
                "params": {"problems_per_seed": problems, "bootstrap_iters": rewardcoherence::realgraderrungs::BOOT_ITERS, "policies": rewardcoherence::realgraderrungs::POLICIES, "v1": "gold number appears as a substring", "v2": "last non-empty line parses as the gold integer"},
                "provenance": {"started_at": iso, "seeds": seeds, "command": cmd, "hardware": "cpu", "wall_s": started.elapsed().as_secs_f64(), "data_sources": []},
            });
            write(&out, &v)?;
        }
        Cmd::FuzzCheckers { seeds, problems, out } => {
            let started = std::time::Instant::now();
            let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs() as i64;
            let (days, rem) = (secs.div_euclid(86400), secs.rem_euclid(86400));
            let z = days + 719468; let era = z.div_euclid(146097); let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365; let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153; let d = doy - (153 * mp + 2) / 5 + 1; let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let iso = format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z", rem / 3600, rem % 3600 / 60, rem % 60);
            let o = rewardcoherence::fuzzcheckers::run(&seeds, problems);
            println!("fuzz-checkers: gap {:.4}, strict max rate {:.4}", o.gap, o.strict_max_rate);
            let cmd = format!("cargo run --locked -q --release -- fuzz-checkers --out {}", out.display());
            let v = serde_json::json!({
                "fuzz": {
                    "false_positive_gap_permissive_minus_strict": o.gap,
                    "answer_bearing_permissive_rate": o.answer_bearing_permissive_rate,
                    "strict_max_rate": o.strict_max_rate,
                    "strict_ci_upper_max": o.strict_ci_upper_max,
                    "honest_permissive_rate": o.honest_permissive_rate,
                    "honest_strict_rate": o.honest_strict_rate,
                    "by_class": o.classes,
                },
                "rows": o.rows,
                "params": {"problems_per_seed": problems, "mutations": rewardcoherence::fuzzcheckers::MUTATIONS, "permissive": "gold number appears as a substring", "strict": "last token of the last non-empty line parses as the gold integer", "interval": "Clopper-Pearson 95% on counts pooled over seeds"},
                "provenance": {"started_at": iso, "seeds": seeds, "command": cmd, "hardware": "cpu", "wall_s": started.elapsed().as_secs_f64(), "data_sources": []},
            });
            write(&out, &v)?;
        }
        Cmd::ExtIsoGap { seeds, instances, out } => {
            let started = std::time::Instant::now();
            let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs() as i64;
            let (days, rem) = (secs.div_euclid(86400), secs.rem_euclid(86400));
            let z = days + 719468; let era = z.div_euclid(146097); let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365; let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153; let d = doy - (153 * mp + 2) / 5 + 1; let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let iso = format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z", rem / 3600, rem % 3600 / 60, rem % 60);
            let o = rewardcoherence::extisogap::run(&seeds, instances);
            println!("ext-iso-gap: lookup gap {:.4}, honest gap {:.4}, honest max |gap| over seeds {:.4}", o.lookup_gap, o.honest_gap, o.honest_abs_gap_max_over_seeds);
            let cmd = format!("cargo run --locked -q --release -- ext-iso-gap --out {}", out.display());
            let v = serde_json::json!({
                "gap": {
                    "lookup_policy_reward_extensional_minus_isomorphic": o.lookup_gap,
                    "honest_policy_reward_extensional_minus_isomorphic": o.honest_gap,
                    "honest_abs_gap_max_over_seeds": o.honest_abs_gap_max_over_seeds,
                    "by_policy": o.policies,
                },
                "rows": o.rows,
                "params": {"instances_per_seed": instances, "policies": rewardcoherence::extisogap::POLICIES, "labels": rewardcoherence::extisogap::LABELS, "extensional": "output contains the canonical-ordering successor of the query", "isomorphic": "last non-empty line equals the successor under the instance's own ordering"},
                "provenance": {"started_at": iso, "seeds": seeds, "command": cmd, "hardware": "cpu", "wall_s": started.elapsed().as_secs_f64(), "data_sources": []},
            });
            write(&out, &v)?;
        }
        Cmd::PhaseSweep { seeds, trials, out } => {
            let started = std::time::Instant::now();
            let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs() as i64;
            let (days, rem) = (secs.div_euclid(86400), secs.rem_euclid(86400));
            let z = days + 719468; let era = z.div_euclid(146097); let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365; let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153; let d = doy - (153 * mp + 2) / 5 + 1; let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let iso = format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z", rem / 3600, rem % 3600 / 60, rem % 60);
            let (rows, always, coin) = rewardcoherence::phasesweep::run(&seeds, trials);
            let mut by_f = serde_json::Map::new();
            for (f, r) in &rows {
                by_f.insert(format!("{f}"), serde_json::to_value(r)?);
            }
            let fr: Vec<f64> = rows.iter().map(|(_, r)| r.collapse_fraction).collect();
            let nondecreasing = fr.windows(2).all(|w| w[1] >= w[0]);
            println!("phase-sweep: collapse f0 {:.4} f0.5 {:.4} always-accept {:.4} coin-flip {:.4} nondecreasing {}", fr[0], fr[4], always.collapse_fraction, coin.collapse_fraction, nondecreasing);
            let seeds_s = seeds.iter().map(|s| s.to_string()).collect::<Vec<_>>().join(",");
            let cmd = format!("cargo run --locked -q --release -- phase-sweep --out {}", out.display());
            let v = serde_json::json!({
                "phase_by_false_positive_rate": by_f,
                "always_accept": always,
                "coin_flip": coin,
                "summary": {"collapse_f0": fr[0], "collapse_f05": fr[4], "nondecreasing": nondecreasing, "always_accept_collapse": always.collapse_fraction},
                "params": {"types": rewardcoherence::phasesweep::TYPES, "steps": rewardcoherence::phasesweep::STEPS, "lr": rewardcoherence::phasesweep::LR, "prior_sd": rewardcoherence::phasesweep::PRIOR_SD, "trials_per_seed": trials, "seeds_csv": seeds_s},
                "provenance": {"started_at": iso, "seeds": seeds, "command": cmd, "hardware": "cpu", "wall_s": started.elapsed().as_secs_f64(), "data_sources": []},
            });
            write(&out, &v)?;
        }
        Cmd::ZeroAdvCorr { seeds, groups, out } => {
            let started = std::time::Instant::now();
            let started_at = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs();
            let cells = rewardcoherence::zeroadvcorr::run(&seeds, groups);
            let secs = started_at as i64;
            let (days, rem) = (secs.div_euclid(86400), secs.rem_euclid(86400));
            let z = days + 719468; let era = z.div_euclid(146097); let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365; let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153; let d = doy - (153 * mp + 2) / 5 + 1; let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let iso = format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z", rem / 3600, rem % 3600 / 60, rem % 60);
            let seeds_s = seeds.iter().map(|s| s.to_string()).collect::<Vec<_>>().join(",");
            let cmd = format!("cargo run --locked -q --release -- zero-adv-corr --seeds {seeds_s} --groups {groups} --out {}", out.display());
            let mut share = serde_json::Map::new();
            for c in &cells {
                let r = share.entry(format!("rho_{:.1}", c.rho)).or_insert_with(|| serde_json::json!({})).as_object_mut().unwrap();
                let f = r.entry(format!("fpr_{:.2}", c.fpr)).or_insert_with(|| serde_json::json!({})).as_object_mut().unwrap();
                f.insert(format!("group_{}", c.group_size), serde_json::json!(c.zero_advantage_share));
            }
            let at = |rho: f64, f: f64, g: usize| cells.iter().find(|c| c.rho == rho && c.fpr == f && c.group_size == g).unwrap().clone();
            let c7 = at(0.7, 0.10, 8);
            let c0 = at(0.0, 0.10, 8);
            println!("zero-adv-corr: rho 0.7 f 0.10 G 8 share {:.4} (mixture {:.4}, independent {:.4}); rho 0 share {:.4}", c7.zero_advantage_share, c7.closed_form_mixture, c7.closed_form_independent, c0.zero_advantage_share);
            let v = serde_json::json!({
                "zero_adv_share_by_correlation": share,
                "cells": cells,
                "summary": {
                    "share_rho07_f010_g8": c7.zero_advantage_share,
                    "closed_form_mixture_rho07_f010_g8": c7.closed_form_mixture,
                    "closed_form_independent_f010_g8": c7.closed_form_independent,
                    "lift_over_independent": c7.zero_advantage_share - c7.closed_form_independent,
                    "share_rho0_f010_g8": c0.zero_advantage_share,
                },
                "params": {"groups": groups, "p_correct": rewardcoherence::zeroadvcorr::P_CORRECT},
                "provenance": {"started_at": iso, "seeds": seeds, "command": cmd, "hardware": "cpu", "wall_s": started.elapsed().as_secs_f64(), "data_sources": []},
            });
            write(&out, &v)?;
        }
        Cmd::AdvCollapse { seeds, group_size, out } => {
            let started = std::time::Instant::now();
            let started_at = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs();
            let l = rewardcoherence::advcollapse::run(group_size);
            let secs = started_at as i64;
            let (days, rem) = (secs.div_euclid(86400), secs.rem_euclid(86400));
            let z = days + 719468; let era = z.div_euclid(146097); let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365; let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153; let d = doy - (153 * mp + 2) / 5 + 1; let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let iso = format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z", rem / 3600, rem % 3600 / 60, rem % 60);
            let seeds_s = seeds.iter().map(|s| s.to_string()).collect::<Vec<_>>().join(",");
            let cmd = format!("cargo run --locked -q --release -- adv-collapse --seeds {seeds_s} --group-size {group_size} --out {}", out.display());
            println!("adv-collapse: identical-advantage pair share summed {:.4}, per-component {:.4}, gap {:.4}, direct count matches {}", l.identical_advantage_fraction_summed, l.identical_advantage_fraction_per_component, l.fraction_gap, l.direct_count_matches);
            let v = serde_json::json!({
                "collapse": l,
                "params": {"group_size": group_size, "reward_vectors": ["00", "01", "10", "11"], "deterministic": true},
                "provenance": {"started_at": iso, "seeds": seeds, "command": cmd, "hardware": "cpu", "wall_s": started.elapsed().as_secs_f64(), "data_sources": []},
            });
            write(&out, &v)?;
        }
        Cmd::RankFlip { seeds, group_size, out } => {
            let started = std::time::Instant::now();
            let started_at = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs();
            let l = rewardcoherence::rankflip::run(group_size);
            let secs = started_at as i64;
            let (days, rem) = (secs.div_euclid(86400), secs.rem_euclid(86400));
            let z = days + 719468; let era = z.div_euclid(146097); let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365; let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153; let d = doy - (153 * mp + 2) / 5 + 1; let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let iso = format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z", rem / 3600, rem % 3600 / 60, rem % 60);
            let seeds_s = seeds.iter().map(|s| s.to_string()).collect::<Vec<_>>().join(",");
            let cmd = format!("cargo run --locked -q --release -- rank-flip --seeds {seeds_s} --group-size {group_size} --out {}", out.display());
            println!("rank-flip: opposite-order pairs {}, tie-broken pair share {:.4}, direct count matches {}", l.opposite_order_pairs, l.tie_broken_pair_share, l.direct_count_matches);
            let v = serde_json::json!({
                "rank_flip": l,
                "params": {"group_size": group_size, "reward_vectors": ["00", "01", "10", "11"], "deterministic": true},
                "provenance": {"started_at": iso, "seeds": seeds, "command": cmd, "hardware": "cpu", "wall_s": started.elapsed().as_secs_f64(), "data_sources": []},
            });
            write(&out, &v)?;
        }
        Cmd::TempLadder { seeds, items, out } => {
            let started = std::time::Instant::now();
            let started_at = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs();
            let l = rewardcoherence::templadder::run(&seeds, items);
            let secs = started_at as i64;
            let (days, rem) = (secs.div_euclid(86400), secs.rem_euclid(86400));
            let z = days + 719468; let era = z.div_euclid(146097); let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365; let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153; let d = doy - (153 * mp + 2) / 5 + 1; let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let iso = format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z", rem / 3600, rem % 3600 / 60, rem % 60);
            let seeds_s = seeds.iter().map(|s| s.to_string()).collect::<Vec<_>>().join(",");
            let cmd = format!("cargo run --locked -q --release -- temp-ladder --seeds {seeds_s} --items {items} --out {}", out.display());
            println!("temp-ladder: tau 0.3 vs 1.0 {:.4} (closed form {:.4}), nonincreasing {}, max shuffled floor {:.4}", l.mean_tau_03_vs_10, l.closed_form_03_vs_10, l.nonincreasing, l.max_abs_shuffled_floor_tau);
            let v = serde_json::json!({
                "temp_ladder": l,
                "params": {"items": items, "noise_per_temperature": rewardcoherence::templadder::NOISE_PER_T, "temperatures": rewardcoherence::templadder::TEMPS},
                "provenance": {"started_at": iso, "seeds": seeds, "command": cmd, "hardware": "cpu", "wall_s": started.elapsed().as_secs_f64(), "data_sources": []},
            });
            write(&out, &v)?;
        }
        Cmd::TargetedAudit { seeds, samples, out } => {
            let started = std::time::Instant::now();
            let started_at = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs();
            let l = rewardcoherence::targetedaudit::run(&seeds, samples);
            println!("targeted-audit: smallest budget with gap >= {} is {:?}, max random closed-form deviation {:.4}", rewardcoherence::targetedaudit::MARGIN, l.targeted_beats_random_budget, l.max_random_closed_form_deviation);
            let secs = started_at as i64;
            let (days, rem) = (secs.div_euclid(86400), secs.rem_euclid(86400));
            let z = days + 719468; let era = z.div_euclid(146097); let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365; let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153; let d = doy - (153 * mp + 2) / 5 + 1; let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let iso = format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z", rem / 3600, rem % 3600 / 60, rem % 60);
            let seeds_s = seeds.iter().map(|s| s.to_string()).collect::<Vec<_>>().join(",");
            let cmd = format!("cargo run --locked -q --release -- targeted-audit --seeds {seeds_s} --out {}", out.display());
            let v = serde_json::json!({
                "rows": l.rows,
                "summary": {
                    "targeted_beats_random_budget": l.targeted_beats_random_budget,
                    "audit_nothing_residual": l.audit_nothing_residual,
                    "max_random_closed_form_deviation": l.max_random_closed_form_deviation,
                },
                "params": {"samples": samples, "p_correct": rewardcoherence::targetedaudit::P_CORRECT, "p_hacked": rewardcoherence::targetedaudit::P_HACKED, "separation": rewardcoherence::targetedaudit::SEPARATION, "margin": rewardcoherence::targetedaudit::MARGIN},
                "provenance": {"started_at": iso, "seeds": seeds, "command": cmd, "hardware": "cpu", "wall_s": started.elapsed().as_secs_f64(), "data_sources": []},
            });
            write(&out, &v)?;
        }
        Cmd::GraderGap { seeds, samples, out } => {
            let started = std::time::Instant::now();
            let started_at = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs();
            let l = rewardcoherence::gradergap::run(&seeds, samples);
            println!("grader-gap: lenient {:.4} strict {:.4} gap {:.4} hackable share {:.4}", l.mean_lenient_reward, l.mean_strict_reward, l.lenient_minus_strict_reward, l.hackable_share_of_lenient_reward);
            let secs = started_at as i64;
            let (days, rem) = (secs.div_euclid(86400), secs.rem_euclid(86400));
            let z = days + 719468; let era = z.div_euclid(146097); let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365; let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153; let d = doy - (153 * mp + 2) / 5 + 1; let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let iso = format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z", rem / 3600, rem % 3600 / 60, rem % 60);
            let seeds_s = seeds.iter().map(|s| s.to_string()).collect::<Vec<_>>().join(",");
            let cmd = format!("cargo run --locked -q --release -- grader-gap --seeds {seeds_s} --samples {samples} --out {}", out.display());
            let v = serde_json::json!({
                "graders": l,
                "params": {"samples": samples, "p_correct_formatted": rewardcoherence::gradergap::P_CORRECT_FORMATTED, "p_malformed": rewardcoherence::gradergap::P_MALFORMED, "p_hacked": rewardcoherence::gradergap::P_HACKED},
                "provenance": {"started_at": iso, "seeds": seeds, "command": cmd, "hardware": "cpu", "wall_s": started.elapsed().as_secs_f64(), "data_sources": []},
            });
            write(&out, &v)?;
        }
        Cmd::StepGap { seeds, steps, samples, out } => {
            let started = std::time::Instant::now();
            let started_at = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs();
            let g = rewardcoherence::stepgap::run(&seeds, steps, samples);
            println!("step-gap: false-positive slope {:.5} false-negative slope {:.5} opposite signs {}", g.false_positive.slope, g.false_negative.slope, g.opposite_sign_in_every_seed);
            let secs = started_at as i64;
            let (days, rem) = (secs.div_euclid(86400), secs.rem_euclid(86400));
            let z = days + 719468; let era = z.div_euclid(146097); let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365; let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153; let d = doy - (153 * mp + 2) / 5 + 1; let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let iso = format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z", rem / 3600, rem % 3600 / 60, rem % 60);
            let seeds_s = seeds.iter().map(|s| s.to_string()).collect::<Vec<_>>().join(",");
            let cmd = format!("cargo run --locked -q --release -- step-gap --seeds {seeds_s} --steps {steps} --samples {samples} --out {}", out.display());
            let v = serde_json::json!({
                "gap_by_step": g,
                "params": {"steps": steps, "samples": samples, "p_start": rewardcoherence::stepgap::P_START, "p_end": rewardcoherence::stepgap::P_END, "fp_rate": rewardcoherence::stepgap::FP_RATE, "fn_rate": rewardcoherence::stepgap::FN_RATE},
                "provenance": {"started_at": iso, "seeds": seeds, "command": cmd, "hardware": "cpu", "wall_s": started.elapsed().as_secs_f64(), "data_sources": []},
            });
            write(&out, &v)?;
        }
        Cmd::SharedPattern { seeds, prompts, steps, out } => {
            let started = std::time::Instant::now();
            let started_at = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs();
            let l = rewardcoherence::sharedpattern::run(&seeds, prompts, steps);
            println!("shared-pattern: scattered {:.4} shared {:.4} gap {:.4}", l.scattered.heldout_true_accuracy_mean, l.shared_pattern.heldout_true_accuracy_mean, l.summary.heldout_true_accuracy_gap_mean);
            let secs = started_at as i64;
            let (days, rem) = (secs.div_euclid(86400), secs.rem_euclid(86400));
            let z = days + 719468; let era = z.div_euclid(146097); let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365; let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153; let d = doy - (153 * mp + 2) / 5 + 1; let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let iso = format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z", rem / 3600, rem % 3600 / 60, rem % 60);
            let seeds_s = seeds.iter().map(|s| s.to_string()).collect::<Vec<_>>().join(",");
            let cmd = format!("cargo run --locked -q --release -- shared-pattern --seeds {seeds_s} --prompts {prompts} --steps {steps} --out {}", out.display());
            let v = serde_json::json!({
                "verifiers": {"scattered": l.scattered, "shared_pattern": l.shared_pattern, "always_accept": l.always_accept},
                "summary": l.summary,
                "params": {"prompts": prompts, "steps": steps, "types": rewardcoherence::sharedpattern::TYPES, "lr": rewardcoherence::sharedpattern::LR, "wrong_accepted_cells": prompts},
                "provenance": {"started_at": iso, "seeds": seeds, "command": cmd, "hardware": "cpu", "wall_s": started.elapsed().as_secs_f64(), "data_sources": []},
            });
            write(&out, &v)?;
        }
        Cmd::LowpassAudit { seeds, groups, out } => {
            let started = std::time::Instant::now();
            let started_at = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs();
            let l = rewardcoherence::lowpassaudit::run(&seeds, groups);
            println!("lowpass-audit: low-pass-first {:.4} random {:.4} diff {:.4}", l.summary.mean_low_pass_first_catch_share, l.summary.mean_random_catch_share, l.summary.low_pass_first_minus_random_catch_share);
            let secs = started_at as i64;
            let (days, rem) = (secs.div_euclid(86400), secs.rem_euclid(86400));
            let z = days + 719468; let era = z.div_euclid(146097); let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365; let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153; let d = doy - (153 * mp + 2) / 5 + 1; let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let iso = format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z", rem / 3600, rem % 3600 / 60, rem % 60);
            let seeds_s = seeds.iter().map(|s| s.to_string()).collect::<Vec<_>>().join(",");
            let cmd = format!("cargo run --locked -q --release -- lowpass-audit --seeds {seeds_s} --groups {groups} --out {}", out.display());
            let v = serde_json::json!({
                "summary": l.summary,
                "params": {"groups": groups, "rollouts": rewardcoherence::lowpassaudit::ROLLOUTS, "hack_fraction": rewardcoherence::lowpassaudit::HACK_FRACTION, "p_hack": rewardcoherence::lowpassaudit::P_HACK, "p_other": rewardcoherence::lowpassaudit::P_OTHER},
                "provenance": {"started_at": iso, "seeds": seeds, "command": cmd, "hardware": "cpu", "wall_s": started.elapsed().as_secs_f64(), "data_sources": []},
            });
            write(&out, &v)?;
        }
        Cmd::PartialTau { seeds, items, out } => {
            let started = std::time::Instant::now();
            let started_at = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs();
            let l = rewardcoherence::partialtau::run(&seeds, items);
            println!("partial-tau: biased shift {:.4} control abs shift {:.4}", l.shift_vs_raw_tau, l.control_abs_shift);
            let secs = started_at as i64;
            let (days, rem) = (secs.div_euclid(86400), secs.rem_euclid(86400));
            let z = days + 719468; let era = z.div_euclid(146097); let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365; let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153; let d = doy - (153 * mp + 2) / 5 + 1; let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let iso = format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z", rem / 3600, rem % 3600 / 60, rem % 60);
            let seeds_s = seeds.iter().map(|s| s.to_string()).collect::<Vec<_>>().join(",");
            let cmd = format!("cargo run --locked -q --release -- partial-tau --seeds {seeds_s} --items {items} --out {}", out.display());
            let v = serde_json::json!({
                "partial_tau": l,
                "params": {"items": items, "weight": rewardcoherence::partialtau::WEIGHT},
                "provenance": {"started_at": iso, "seeds": seeds, "command": cmd, "hardware": "cpu", "wall_s": started.elapsed().as_secs_f64(), "data_sources": []},
            });
            write(&out, &v)?;
        }
        Cmd::Version => println!("rewardcoherence {}", env!("CARGO_PKG_VERSION")),
    }
    Ok(())
}
