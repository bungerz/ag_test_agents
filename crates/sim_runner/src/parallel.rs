//! Deterministic parallel job runner shared by every experiment suite.

use std::sync::atomic::{AtomicUsize, Ordering};

const MAX_WORKERS: usize = 4;

/// Runs every job on up to `MAX_WORKERS` threads and returns results in job order,
/// so output never depends on which worker finished first.
pub fn run_parallel<J: Sync, R: Send>(jobs: &[J], run: impl Fn(&J) -> R + Sync) -> Vec<R> {
    let workers = MAX_WORKERS.min(jobs.len().max(1));
    let next = AtomicUsize::new(0);
    let mut keyed: Vec<(usize, R)> = Vec::with_capacity(jobs.len());
    std::thread::scope(|scope| {
        let handles: Vec<_> = (0..workers)
            .map(|_| {
                scope.spawn(|| {
                    let mut local = Vec::new();
                    loop {
                        let i = next.fetch_add(1, Ordering::Relaxed);
                        let Some(job) = jobs.get(i) else {
                            return local;
                        };
                        local.push((i, run(job)));
                    }
                })
            })
            .collect();
        for h in handles {
            keyed.extend(h.join().expect("experiment worker panicked"));
        }
    });
    keyed.sort_unstable_by_key(|(i, _)| *i);
    keyed.into_iter().map(|(_, r)| r).collect()
}

/// Which worlds, seeds and conditions a suite should run.
#[derive(Clone, Debug)]
pub struct SuiteOpts {
    pub worlds: usize,
    pub seeds: usize,
    /// First seed index. Development uses 0..; final verdicts use indices never run before.
    pub seed_offset: usize,
    /// When set, only the condition (or mind) with this exact name is run.
    pub only: Option<String>,
}

impl SuiteOpts {
    pub fn seed_indices(&self) -> std::ops::Range<usize> {
        self.seed_offset..self.seed_offset + self.seeds.max(1)
    }

    pub fn wants(&self, name: &str) -> bool {
        self.only.as_deref().map(|o| o == name).unwrap_or(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn results_keep_job_order_and_run_each_job_once() {
        let jobs: Vec<u64> = (0..137).collect();
        let out = run_parallel(&jobs, |&j| {
            // Uneven work so workers finish out of order.
            (0..(j % 7) * 1000).fold(j, |a, b| a.wrapping_add(b ^ b));
            j * 3
        });
        assert_eq!(out, jobs.iter().map(|j| j * 3).collect::<Vec<_>>());
    }
}
