//! Paired matched-seed statistics: is a difference between two conditions real or luck?

use std::collections::BTreeMap;
use world_core::SeededRng;

const BOOTSTRAP_RESAMPLES: usize = 4_000;
const BOOTSTRAP_SEED: u64 = 0x5eed_b007;

/// Outcome of one world under one condition.
#[derive(Clone, Copy, Debug)]
pub struct WorldOutcome {
    pub persisted: bool,
    pub births: f64,
}

/// Paired comparison of condition `a` against condition `b` over the same worlds.
#[derive(Clone, Copy, Debug)]
pub struct PairedComparison {
    pub n: usize,
    pub persisted_a: usize,
    pub persisted_b: usize,
    pub only_a: usize,
    pub only_b: usize,
    pub persist_p: f64,
    pub births_diff: f64,
    pub births_ci: (f64, f64),
}

impl PairedComparison {
    pub fn from_pairs(pairs: &[(WorldOutcome, WorldOutcome)]) -> Self {
        let count = |f: &dyn Fn(&(WorldOutcome, WorldOutcome)) -> bool| {
            pairs.iter().filter(|p| f(p)).count()
        };
        let only_a = count(&|(a, b)| a.persisted && !b.persisted);
        let only_b = count(&|(a, b)| !a.persisted && b.persisted);
        let diffs: Vec<f64> = pairs.iter().map(|(a, b)| a.births - b.births).collect();
        let (births_diff, births_ci) = bootstrap_mean_ci(&diffs);
        Self {
            n: pairs.len(),
            persisted_a: count(&|(a, _)| a.persisted),
            persisted_b: count(&|(_, b)| b.persisted),
            only_a,
            only_b,
            persist_p: mcnemar_exact_p(only_a, only_b),
            births_diff,
            births_ci,
        }
    }

    /// Pre-committed rule: significantly fewer persisting worlds, or a births interval fully below zero.
    pub fn a_is_worse(&self) -> bool {
        self.n > 0
            && ((self.persist_p < 0.05 && self.only_a < self.only_b) || self.births_ci.1 < 0.0)
    }

    pub fn a_is_better(&self) -> bool {
        self.n > 0
            && ((self.persist_p < 0.05 && self.only_a > self.only_b) || self.births_ci.0 > 0.0)
    }

    pub fn verdict(&self) -> &'static str {
        match (self.a_is_better(), self.a_is_worse()) {
            (true, false) => "BETTER",
            (false, true) => "WORSE",
            (true, true) => "MIXED",
            (false, false) => "no clear change",
        }
    }

    pub fn describe(&self) -> String {
        format!(
            "persisted {}/{} vs {}/{} (p={:.3}) | births diff {:+.0} [95% {:+.0}, {:+.0}]",
            self.persisted_a,
            self.n,
            self.persisted_b,
            self.n,
            self.persist_p,
            self.births_diff,
            self.births_ci.0,
            self.births_ci.1
        )
    }
}

/// Exact two-sided McNemar test on discordant pair counts.
pub fn mcnemar_exact_p(only_a: usize, only_b: usize) -> f64 {
    let n = only_a + only_b;
    if n == 0 {
        return 1.0;
    }
    // Binomial(n, 0.5) lower tail, built in log space so large n cannot overflow.
    let k = only_a.min(only_b);
    let mut ln_c = 0.0f64;
    let mut tail = 0.0f64;
    let ln_half_n = n as f64 * 0.5f64.ln();
    for i in 0..=k {
        if i > 0 {
            ln_c += ((n - i + 1) as f64).ln() - (i as f64).ln();
        }
        tail += (ln_c + ln_half_n).exp();
    }
    (2.0 * tail).min(1.0)
}

/// Mean of `diffs` with a deterministic percentile-bootstrap 95% interval.
pub fn bootstrap_mean_ci(diffs: &[f64]) -> (f64, (f64, f64)) {
    if diffs.is_empty() {
        return (0.0, (0.0, 0.0));
    }
    let n = diffs.len();
    let mean = diffs.iter().sum::<f64>() / n as f64;
    let mut rng = SeededRng::from_seed(BOOTSTRAP_SEED);
    let mut means: Vec<f64> = (0..BOOTSTRAP_RESAMPLES)
        .map(|_| (0..n).map(|_| diffs[rng.next_range_usize(n)]).sum::<f64>() / n as f64)
        .collect();
    means.sort_unstable_by(f64::total_cmp);
    let at = |q: f64| means[((BOOTSTRAP_RESAMPLES - 1) as f64 * q).round() as usize];
    (mean, (at(0.025), at(0.975)))
}

/// Prints `full` against each control and the permanent survival gate.
/// `rows` holds `(world key, condition, outcome)`.
pub fn print_survival_gate(rows: &[(String, String, WorldOutcome)], controls: &[&str]) {
    let by_key: BTreeMap<(&str, &str), WorldOutcome> = rows
        .iter()
        .map(|(k, c, o)| ((k.as_str(), c.as_str()), *o))
        .collect();
    println!("\n=== SURVIVAL GATE (`full` must not be significantly worse than any control) ===");
    let mut failed = false;
    let mut compared = 0usize;
    for &control in controls {
        let pairs: Vec<_> = by_key
            .iter()
            .filter(|((_, c), _)| *c == "full")
            .filter_map(|((k, _), full)| by_key.get(&(*k, control)).map(|o| (*full, *o)))
            .collect();
        if pairs.is_empty() {
            continue;
        }
        compared += 1;
        let cmp = PairedComparison::from_pairs(&pairs);
        failed |= cmp.a_is_worse();
        println!("full vs {:<20}: {} -> {}", control, cmp.describe(), cmp.verdict());
    }
    if compared > 0 {
        println!("SURVIVAL GATE: {}", if failed { "FAIL" } else { "PASS" });
    } else {
        println!("SURVIVAL GATE: not evaluated (no controls were run)");
    }
}

fn json_field<'a>(line: &'a str, name: &str) -> Option<&'a str> {
    let tag = format!("\"{}\":", name);
    let rest = &line[line.find(&tag)? + tag.len()..];
    let end = rest.find([',', '}']).unwrap_or(rest.len());
    Some(rest[..end].trim().trim_matches('"'))
}

/// One flat JSON record per line, as written by every `*_reports_to_json`.
fn parse_records(text: &str) -> BTreeMap<(String, String, String), BTreeMap<&'static str, f64>> {
    let mut out = BTreeMap::new();
    for line in text.lines() {
        let (Some(preset), Some(seed)) = (json_field(line, "preset"), json_field(line, "seed")) else {
            continue;
        };
        let arm = json_field(line, "condition")
            .or_else(|| json_field(line, "mind"))
            .or_else(|| json_field(line, "with_ruins"))
            .unwrap_or("-");
        let mut metrics = BTreeMap::new();
        for name in ["mean_survival_ticks", "final_living", "total_births"] {
            if let Some(v) = json_field(line, name).and_then(|v| v.parse::<f64>().ok()) {
                metrics.insert(name, v);
            }
        }
        if !metrics.is_empty() {
            out.insert((arm.to_string(), preset.to_string(), seed.to_string()), metrics);
        }
    }
    out
}

/// Compares two JSON reports of the same suite and seeds, world by world.
pub fn print_before_after(before: &str, after: &str) {
    let (b, a) = (parse_records(before), parse_records(after));
    let mut arms: Vec<&String> = a.keys().map(|(arm, _, _)| arm).collect();
    arms.dedup();
    println!("=== AFTER vs BEFORE (same worlds, same seeds) ===");
    for arm in arms {
        let matched: Vec<_> = a
            .iter()
            .filter(|((x, _, _), _)| x == arm)
            .filter_map(|(k, va)| b.get(k).map(|vb| (va, vb)))
            .collect();
        if matched.is_empty() {
            println!("{:<20}: no matching worlds", arm);
            continue;
        }
        if matched[0].0.contains_key("total_births") {
            let pairs: Vec<_> = matched
                .iter()
                .map(|(va, vb)| (outcome(va), outcome(vb)))
                .collect();
            let cmp = PairedComparison::from_pairs(&pairs);
            println!("{:<20}: {} -> {}", arm, cmp.describe(), cmp.verdict());
        } else {
            let diffs: Vec<f64> = matched
                .iter()
                .map(|(va, vb)| va["mean_survival_ticks"] - vb["mean_survival_ticks"])
                .collect();
            let (m, ci) = bootstrap_mean_ci(&diffs);
            println!(
                "{:<20}: survival ticks diff {:+.1} [95% {:+.1}, {:+.1}] over {} worlds",
                arm,
                m,
                ci.0,
                ci.1,
                diffs.len()
            );
        }
    }
}

fn outcome(m: &BTreeMap<&'static str, f64>) -> WorldOutcome {
    WorldOutcome {
        persisted: m.get("final_living").copied().unwrap_or(0.0) > 0.0,
        births: m.get("total_births").copied().unwrap_or(0.0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mcnemar_matches_known_exact_values() {
        assert_eq!(mcnemar_exact_p(0, 0), 1.0);
        assert!((mcnemar_exact_p(10, 25) - 0.016_673_848).abs() < 1e-8);
        assert!((mcnemar_exact_p(8, 23) - 0.010_673_841).abs() < 1e-8);
        assert!((mcnemar_exact_p(1, 5) - 0.218_75).abs() < 1e-9);
        assert_eq!(mcnemar_exact_p(5, 1), mcnemar_exact_p(1, 5));
        assert!(mcnemar_exact_p(900, 1100).is_finite());
    }

    #[test]
    fn bootstrap_interval_separates_real_shift_from_noise() {
        let shifted: Vec<f64> = (0..200).map(|i| 5.0 + (i % 7) as f64 - 3.0).collect();
        let (m, ci) = bootstrap_mean_ci(&shifted);
        assert!(ci.0 > 0.0 && ci.0 < m && m < ci.1);
        let noise: Vec<f64> = (0..200).map(|i| if i % 2 == 0 { 9.0 } else { -9.0 }).collect();
        let (_, ci) = bootstrap_mean_ci(&noise);
        assert!(ci.0 < 0.0 && ci.1 > 0.0);
        assert_eq!(bootstrap_mean_ci(&noise), bootstrap_mean_ci(&noise));
    }

    #[test]
    fn before_after_pairs_records_by_world_and_condition() {
        let rec = |seed: u32, cond: &str, living: u32, births: u32| {
            format!("{{\"preset\":\"p\",\"seed\":{seed},\"condition\":\"{cond}\",\"final_living\":{living},\"total_births\":{births}}},")
        };
        let text = format!("[\n{}\n{}\n]\n", rec(1, "full", 3, 40), rec(2, "full", 0, 7));
        let parsed = parse_records(&text);
        assert_eq!(parsed.len(), 2);
        let key = ("full".to_string(), "p".to_string(), "1".to_string());
        assert_eq!(parsed[&key]["total_births"], 40.0);
        assert_eq!(parsed[&key]["final_living"], 3.0);
    }
}
