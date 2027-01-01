//! One flat record per world run, and paired comparisons between matched worlds.

use crate::stats::{bootstrap_mean_ci, mcnemar_exact_p};
use std::collections::BTreeMap;

/// Everything measured in one world under one condition.
#[derive(Clone, Debug, PartialEq)]
pub struct Record {
    pub bench: String,
    pub condition: String,
    /// Names the matched world: the same key in another condition or build is the same world.
    pub world: String,
    pub metrics: BTreeMap<String, f64>,
}

impl Record {
    pub fn get(&self, metric: &str) -> f64 {
        self.metrics.get(metric).copied().unwrap_or(0.0)
    }
}

/// All records of a suite run, with the sums the summary needs.
pub struct Records(pub Vec<Record>);

impl Records {
    pub fn of<'a>(&'a self, bench: &'a str, condition: &'a str) -> impl Iterator<Item = &'a Record> {
        self.0.iter().filter(move |r| r.bench == bench && r.condition == condition)
    }

    /// Conditions of one experiment, in the order they were run.
    pub fn conditions<'a>(&'a self, bench: &str) -> Vec<&'a str> {
        let mut out: Vec<&str> = Vec::new();
        for r in self.0.iter().filter(|r| r.bench == bench) {
            if !out.contains(&r.condition.as_str()) {
                out.push(&r.condition);
            }
        }
        out
    }

    pub fn sum(&self, bench: &str, condition: &str, metric: &str) -> f64 {
        self.of(bench, condition).map(|r| r.get(metric)).sum()
    }

    pub fn max(&self, bench: &str, condition: &str, metric: &str) -> f64 {
        self.of(bench, condition).map(|r| r.get(metric)).fold(0.0, f64::max)
    }

    /// Ratio of two sums over all worlds (0 when there is nothing to divide by).
    pub fn ratio(&self, bench: &str, condition: &str, over: &str, under: &str) -> f64 {
        let d = self.sum(bench, condition, under);
        if d > 0.0 {
            self.sum(bench, condition, over) / d
        } else {
            0.0
        }
    }

    pub fn to_json(&self) -> String {
        let lines: Vec<String> = self
            .0
            .iter()
            .map(|r| {
                let metrics: String =
                    r.metrics.iter().map(|(k, v)| format!(",\"{k}\":{v}")).collect();
                format!(
                    "  {{\"bench\":\"{}\",\"condition\":\"{}\",\"world\":\"{}\"{}}}",
                    r.bench, r.condition, r.world, metrics
                )
            })
            .collect();
        format!("[\n{}\n]\n", lines.join(",\n"))
    }

    /// Reads back what `to_json` wrote: one flat object per line.
    pub fn from_json(text: &str) -> Self {
        let mut out = Vec::new();
        for line in text.lines() {
            let body = line.trim().trim_end_matches(',');
            let Some(body) = body.strip_prefix('{').and_then(|b| b.strip_suffix('}')) else {
                continue;
            };
            let mut names = BTreeMap::new();
            let mut metrics = BTreeMap::new();
            for field in body.split(',') {
                let Some((key, value)) = field.split_once(':') else {
                    continue;
                };
                let key = key.trim_matches('"').to_string();
                match value.parse::<f64>() {
                    Ok(v) => drop(metrics.insert(key, v)),
                    Err(_) => drop(names.insert(key, value.trim_matches('"').to_string())),
                }
            }
            let mut name = |k: &str| names.remove(k).unwrap_or_default();
            out.push(Record {
                bench: name("bench"),
                condition: name("condition"),
                world: name("world"),
                metrics,
            });
        }
        Self(out)
    }
}

/// Paired comparison of `a` against `b` over the same worlds.
#[derive(Clone, Copy, Debug)]
pub struct Comparison {
    pub worlds: usize,
    pub persisted: (f64, f64),
    pub persist_p: f64,
    /// Mean difference and 95% interval of survival per life, in ticks.
    pub survival: (f64, (f64, f64)),
    pub births: (f64, (f64, f64)),
}

/// Mean difference between the same worlds under two conditions, with its 95% interval.
pub fn paired_difference<'a>(
    a: impl Iterator<Item = &'a Record>,
    b: impl Iterator<Item = &'a Record>,
    f: &dyn Fn(&Record) -> f64,
) -> (f64, (f64, f64)) {
    let by_world: BTreeMap<&str, &Record> = b.map(|r| (r.world.as_str(), r)).collect();
    let pairs = a.filter_map(|r| by_world.get(r.world.as_str()).map(|o| f(r) - f(o)));
    bootstrap_mean_ci(&pairs.collect::<Vec<_>>())
}

impl Comparison {
    pub fn paired<'a>(
        a: impl Iterator<Item = &'a Record>,
        b: impl Iterator<Item = &'a Record>,
    ) -> Option<Self> {
        let by_world: BTreeMap<&str, &Record> = b.map(|r| (r.world.as_str(), r)).collect();
        let pairs: Vec<(&Record, &Record)> = a
            .filter_map(|r| by_world.get(r.world.as_str()).map(|o| (r, *o)))
            .collect();
        if pairs.is_empty() {
            return None;
        }
        let lives_on = |r: &Record| r.get("end_living") > 0.0;
        let only_a = pairs.iter().filter(|(a, b)| lives_on(a) && !lives_on(b)).count();
        let only_b = pairs.iter().filter(|(a, b)| !lives_on(a) && lives_on(b)).count();
        let survival = |r: &Record| r.get("ticks_lived") / r.get("lives").max(1.0);
        let diff = |f: &dyn Fn(&Record) -> f64| {
            bootstrap_mean_ci(&pairs.iter().map(|(a, b)| f(a) - f(b)).collect::<Vec<_>>())
        };
        Some(Self {
            worlds: pairs.len(),
            persisted: (
                pairs.iter().filter(|(a, _)| lives_on(a)).count() as f64,
                pairs.iter().filter(|(_, b)| lives_on(b)).count() as f64,
            ),
            persist_p: mcnemar_exact_p(only_a, only_b),
            survival: diff(&survival),
            births: diff(&|r| r.get("births")),
        })
    }

    fn persists_more(&self) -> bool {
        self.persist_p < 0.05 && self.persisted.0 > self.persisted.1
    }

    fn persists_less(&self) -> bool {
        self.persist_p < 0.05 && self.persisted.0 < self.persisted.1
    }

    /// Worlds that last, or children born: what counts where people can have children.
    pub fn better_at_lasting(&self) -> bool {
        self.persists_more() || self.births.1 .0 > 0.0
    }

    /// Fewer worlds that last, or fewer children born.
    pub fn worse_at_lasting(&self) -> bool {
        self.persists_less() || self.births.1 .1 < 0.0
    }

    /// Significantly worse on anything measured.
    pub fn worse(&self) -> bool {
        self.worse_at_lasting() || self.survival.1 .1 < 0.0
    }

    pub fn better(&self) -> bool {
        self.better_at_lasting() || self.survival.1 .0 > 0.0
    }

    pub fn verdict(&self) -> &'static str {
        match (self.better(), self.worse()) {
            (true, false) => "BETTER",
            (false, true) => "WORSE",
            (true, true) => "MIXED",
            (false, false) => "no clear change",
        }
    }

    pub fn describe(&self) -> String {
        let (s, sc) = self.survival;
        let (b, bc) = self.births;
        format!(
            "life {s:+.1}t [{:+.1}, {:+.1}] | births {b:+.1} [{:+.1}, {:+.1}] | lasting {:.0} vs {:.0} of {} (p={:.3}) -> {}",
            sc.0, sc.1, bc.0, bc.1, self.persisted.0, self.persisted.1, self.worlds, self.persist_p,
            self.verdict()
        )
    }
}

/// Compares two builds on the same worlds, experiment by experiment.
pub fn print_before_after(before: &str, after: &str) {
    let (before, after) = (Records::from_json(before), Records::from_json(after));
    println!("=== AFTER vs BEFORE (same worlds, mean difference with 95% range) ===");
    let mut benches: Vec<&str> = after.0.iter().map(|r| r.bench.as_str()).collect();
    benches.dedup();
    for bench in benches {
        for condition in after.conditions(bench) {
            let cmp = Comparison::paired(after.of(bench, condition), before.of(bench, condition));
            if let Some(cmp) = cmp {
                println!("{bench:<20} {condition:<15}: {}", cmp.describe());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(condition: &str, world: u32, lived: f64, births: f64, living: f64) -> Record {
        Record {
            bench: "b".into(),
            condition: condition.into(),
            world: format!("w{world}"),
            metrics: [("lives", 10.0), ("ticks_lived", lived), ("births", births), ("end_living", living)]
                .map(|(k, v)| (k.to_string(), v))
                .into(),
        }
    }

    #[test]
    fn json_round_trip_keeps_every_record() {
        let all = vec![record("full", 1, 512.25, 3.0, 0.0), record("random", 2, 0.5, 0.0, 7.0)];
        assert_eq!(Records::from_json(&Records(all.clone()).to_json()).0, all);
    }

    #[test]
    fn comparison_pairs_worlds_and_ignores_unmatched_ones() {
        let a: Vec<_> = (0..40).map(|w| record("a", w, 1000.0 + w as f64, 5.0, 1.0)).collect();
        let b: Vec<_> = (0..30).map(|w| record("b", w, 900.0 + w as f64, 5.0, 0.0)).collect();
        let cmp = Comparison::paired(a.iter(), b.iter()).unwrap();
        assert_eq!(cmp.worlds, 30);
        assert!((cmp.survival.0 - 10.0).abs() < 1e-9);
        assert!(cmp.better_at_lasting() && !cmp.worse());
        let back = Comparison::paired(b.iter(), a.iter()).unwrap();
        assert!(back.worse() && !back.better());
        assert!(Comparison::paired(a.iter(), [].iter()).is_none());
    }
}
