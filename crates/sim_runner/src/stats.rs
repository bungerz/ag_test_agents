//! Paired matched-seed statistics: is a difference between two conditions real or luck?

use world_core::SeededRng;

const BOOTSTRAP_RESAMPLES: usize = 4_000;
const BOOTSTRAP_SEED: u64 = 0x5eed_b007;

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
}
