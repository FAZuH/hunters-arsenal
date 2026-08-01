//! Drop-count distributions for a fixed per-kill probability.
//!
//! The number of drops from `kills` independent kills each with probability
//! `p` is a Binomial distribution, approximated by a Poisson distribution
//! with rate `λ = kills * p` when kills are many and p is small (the common
//! case for Wynncraft ingredient drops). Both are provided; the exact
//! binomial uses a log-space PMF so large kill counts do not overflow.

use std::ops::RangeInclusive;

use super::distribution_view::DistributionView;
use super::distribution_view::cumulative_series;

/// How many standard deviations either side of the mean the displayed row
/// range extends. Keeps the table focused on plausible drop counts while
/// still covering the observable tail.
const SIGMA_SPAN: f64 = 6.0;

/// Number of extra rows padded around the mean span.
const ROW_PADDING: u64 = 5;

/// Poisson distribution over drop counts, `P(k) = e^-λ λ^k / k!`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DropCountPoisson {
    probability: f64,
    trials: u64,
}

impl DropCountPoisson {
    /// Creates a Poisson distribution with rate `probability * trials`.
    pub fn new(probability: f64, trials: u64) -> Self {
        Self {
            probability,
            trials,
        }
    }

    /// Rate parameter `λ = probability * trials`, equal to the expected
    /// number of drops.
    pub fn lambda(&self) -> f64 {
        self.probability * self.trials as f64
    }

    /// Expected number of drops, identical to [`Self::lambda`].
    pub fn expected(&self) -> f64 {
        self.lambda()
    }

    /// Logarithm of `P(exactly k drops)`.
    fn log_pmf(&self, k: u64) -> f64 {
        let lambda = self.lambda();
        if lambda == 0.0 {
            return if k == 0 { 0.0 } else { f64::NEG_INFINITY };
        }
        let k = k as f64;
        -lambda + k * lambda.ln() - ln_gamma(k + 1.0)
    }

    /// `P(exactly k drops)`.
    pub fn pmf(&self, k: u64) -> f64 {
        self.log_pmf(k).exp()
    }

    /// `P(no drops at all)`, the dry-streak probability over the whole run.
    pub fn probability_of_none(&self) -> f64 {
        self.pmf(0)
    }

    /// `P(at least one drop)`.
    pub fn probability_of_at_least_one(&self) -> f64 {
        1.0 - self.probability_of_none()
    }

    /// The distribution sliced for display across `row_range`.
    pub fn series(&self, view: DistributionView) -> Vec<(u64, f64)> {
        let rows: Vec<(u64, f64)> = self.row_range().map(|k| (k, self.pmf(k))).collect();
        cumulative_series(&rows, view)
    }

    /// Range of drop counts worth displaying: the mean plus/minus six
    /// standard deviations, padded, clamped to non-negative.
    pub fn row_range(&self) -> RangeInclusive<u64> {
        let mean = self.lambda();
        let sigma = mean.max(0.0).sqrt();
        let lower = (mean - SIGMA_SPAN * sigma - ROW_PADDING as f64)
            .floor()
            .max(0.0) as u64;
        let upper = (mean + SIGMA_SPAN * sigma + ROW_PADDING as f64)
            .ceil()
            .max(0.0) as u64;
        let upper = upper.max(lower + 10);
        lower..=upper
    }
}

/// Exact binomial distribution over drop counts, `P(k) = C(N, k) p^k (1-p)^(N-k)`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DropCountBinomial {
    probability: f64,
    trials: u64,
}

impl DropCountBinomial {
    /// Creates a binomial distribution for `trials` kills.
    pub fn new(probability: f64, trials: u64) -> Self {
        Self {
            probability,
            trials,
        }
    }

    /// Logarithm of `P(exactly k drops)`, via the log-gamma function so that
    /// `C(N, k)` never overflows.
    fn log_pmf(&self, k: u64) -> f64 {
        let p = self.probability;
        let n = self.trials as f64;
        if k > self.trials {
            return f64::NEG_INFINITY;
        }
        if p <= 0.0 {
            return if k == 0 { 0.0 } else { f64::NEG_INFINITY };
        }
        if p >= 1.0 {
            return if k == self.trials {
                0.0
            } else {
                f64::NEG_INFINITY
            };
        }
        let k = k as f64;
        let nk = n - k;
        ln_gamma(n + 1.0) - ln_gamma(k + 1.0) - ln_gamma(nk + 1.0)
            + k * p.ln()
            + nk * (1.0 - p).ln()
    }

    /// `P(exactly k drops)`.
    pub fn pmf(&self, k: u64) -> f64 {
        self.log_pmf(k).exp()
    }

    /// Expected number of drops: `trials * probability`.
    fn expected(&self) -> f64 {
        self.probability * self.trials as f64
    }

    /// The distribution sliced for display across `row_range`.
    pub fn series(&self, view: DistributionView) -> Vec<(u64, f64)> {
        let rows: Vec<(u64, f64)> = self.row_range().map(|k| (k, self.pmf(k))).collect();
        cumulative_series(&rows, view)
    }

    /// Range of drop counts worth displaying: the mean plus/minus six
    /// standard deviations, padded, clamped to `0..=trials`.
    pub fn row_range(&self) -> RangeInclusive<u64> {
        let mean = self.expected();
        let sigma = (self.trials as f64 * self.probability * (1.0 - self.probability))
            .max(0.0)
            .sqrt();
        let lower = (mean - SIGMA_SPAN * sigma - ROW_PADDING as f64)
            .floor()
            .max(0.0) as u64;
        let upper = ((mean + SIGMA_SPAN * sigma + ROW_PADDING as f64)
            .ceil()
            .max(0.0) as u64)
            .min(self.trials);
        let upper = upper.max((lower + 10).min(self.trials));
        lower..=upper
    }
}

/// Natural log of the gamma function, via the Lanczos approximation (g = 7,
/// the classic 9-term coefficient set). Accurate to roughly 1e-11 for
/// `x >= 1`. Used instead of the unstable `f64::ln_gamma`.
fn ln_gamma(x: f64) -> f64 {
    const G: f64 = 7.0;
    const COEFFICIENTS: [f64; 9] = [
        0.9999999999998099,
        676.5203681218851,
        -1259.1392167224028,
        771.3234287776531,
        -176.6150291621406,
        12.507343278686905,
        -0.13857109526572012,
        9.984369578019572e-6,
        1.5056327351493116e-7,
    ];

    if x < 0.5 {
        let pi = std::f64::consts::PI;
        return (pi / (pi * x).sin()).ln() - ln_gamma(1.0 - x);
    }

    let z = x - 1.0;
    let mut a = COEFFICIENTS[0];
    for (index, &coefficient) in COEFFICIENTS.iter().enumerate().skip(1) {
        a += coefficient / (z + index as f64);
    }
    let t = z + G + 0.5;
    0.5 * (2.0 * std::f64::consts::PI).ln() + (z + 0.5) * t.ln() - t + a.ln()
}

#[cfg(test)]
mod tests {
    use super::*;

    const TOLERANCE: f64 = 1e-9;

    fn poisson_row(pmf: &DropCountPoisson, k: u64) -> f64 {
        pmf.pmf(k)
    }

    fn binomial_row(pmf: &DropCountBinomial, k: u64) -> f64 {
        pmf.pmf(k)
    }

    #[test]
    fn poisson_zero_rate_mass_at_zero() {
        // Boundary: p = 0 means no drops ever.
        let dist = DropCountPoisson::new(0.0, 1000);

        assert!((dist.pmf(0) - 1.0).abs() < TOLERANCE);
        assert_eq!(dist.pmf(1), 0.0);
        assert_eq!(dist.lambda(), 0.0);
        assert!((dist.probability_of_at_least_one() - 0.0).abs() < TOLERANCE);
    }

    #[test]
    fn poisson_pmf_matches_manual_formula() {
        // λ = 3: P(2) = e^-3 * 3^2 / 2! = 9 e^-3 / 2.
        let dist = DropCountPoisson::new(0.03, 100);

        assert!((dist.lambda() - 3.0).abs() < TOLERANCE);
        let expected = (-3.0_f64).exp() * 9.0 / 2.0;
        assert!((poisson_row(&dist, 2) - expected).abs() < 1e-9);
    }

    #[test]
    fn poisson_pmf_recurrence_holds() {
        // P(k+1) = P(k) * λ/(k+1) for small λ.
        let dist = DropCountPoisson::new(0.001, 200); // λ = 0.2
        let p0 = dist.pmf(0);

        assert!((dist.pmf(1) - p0 * 0.2).abs() < 1e-9);
    }

    #[test]
    fn poisson_survival_and_cdf_complement() {
        let dist = DropCountPoisson::new(0.05, 100); // λ = 5

        assert!((dist.probability_of_none() - (-5.0_f64).exp()).abs() < TOLERANCE);
        assert!(
            (dist.probability_of_at_least_one() + dist.probability_of_none() - 1.0).abs() < 1e-12
        );
    }

    #[test]
    fn poisson_row_range_contains_mean() {
        let dist = DropCountPoisson::new(0.05, 100); // mean 5

        let range = dist.row_range();
        assert!(
            *range.start() <= 5 && *range.end() >= 5,
            "range {range:?} misses mean"
        );
        assert_eq!(*range.start(), 0);
    }

    #[test]
    fn poisson_large_lambda_range_skips_zero_prefix() {
        // λ = 240: rows should sit near the mean, not start at zero.
        let dist = DropCountPoisson::new(0.024, 10_000);

        let range = dist.row_range();
        assert!(*range.start() > 100, "started at {}", range.start());
        assert!(*range.end() > 300, "ended at {}", range.end());
    }

    #[test]
    fn binomial_pmf_matches_manual_formula() {
        // N = 10, p = 0.2: P(2) = C(10,2) 0.2^2 0.8^8 = 45 * 0.04 * 0.16777216.
        let dist = DropCountBinomial::new(0.2, 10);

        let expected = 45.0 * 0.04 * 0.8_f64.powi(8);
        assert!((binomial_row(&dist, 2) - expected).abs() < 1e-9);
    }

    #[test]
    fn binomial_probabilities_sum_to_one() {
        // N = 50, p = 0.1: full sum must be 1 across 0..=N.
        let dist = DropCountBinomial::new(0.1, 50);

        let total: f64 = (0..=50).map(|k| dist.pmf(k)).sum();
        assert!((total - 1.0).abs() < 1e-9, "total was {total}");
    }

    #[test]
    fn binomial_zero_rate_mass_at_zero() {
        let dist = DropCountBinomial::new(0.0, 500);

        assert!((dist.pmf(0) - 1.0).abs() < TOLERANCE);
        assert_eq!(dist.pmf(3), 0.0);
    }

    #[test]
    fn binomial_certain_rate_mass_at_trials() {
        // Boundary: p = 1 means exactly `trials` drops.
        let dist = DropCountBinomial::new(1.0, 7);

        assert_eq!(dist.pmf(6), 0.0);
        assert!((dist.pmf(7) - 1.0).abs() < TOLERANCE);
        assert_eq!(dist.pmf(0), 0.0);
        assert!((1.0 - dist.pmf(0) - 1.0).abs() < TOLERANCE);
    }

    #[test]
    fn binomial_large_n_does_not_overflow() {
        // N = 1,000,000: an overflow-prone C(N,k) would break this.
        let dist = DropCountBinomial::new(0.001, 1_000_000);

        let p_mean = dist.pmf(1000);
        assert!(p_mean.is_finite() && p_mean > 0.0);
    }

    #[test]
    fn binomial_row_range_stays_within_trials() {
        let dist = DropCountBinomial::new(0.9, 10);

        let range = dist.row_range();
        assert!(*range.end() <= 10, "end {}", range.end());
        assert!(
            *range.start() <= 9 && *range.end() >= 9,
            "range {range:?} misses mean"
        );
    }

    #[test]
    fn poisson_approximates_binomial_for_large_n_small_p() {
        // The classic approximation regime: N = 1000, p = 0.01 (λ = 10).
        let poisson = DropCountPoisson::new(0.01, 1000);
        let binomial = DropCountBinomial::new(0.01, 1000);

        for k in [5, 8, 10, 12, 15] {
            let diff = (poisson.pmf(k) - binomial.pmf(k)).abs();
            assert!(diff < 1e-3, "k={k} diff {diff}");
        }
    }

    #[test]
    fn ln_gamma_matches_known_values() {
        // Γ(1) = Γ(2) = 1; Γ(3) = 2!; Γ(5) = 4!; Γ(1/2) = √π.
        assert!(ln_gamma(1.0).abs() < 1e-9);
        assert!(ln_gamma(2.0).abs() < 1e-9);
        assert!((ln_gamma(3.0) - 2.0_f64.ln()).abs() < 1e-9);
        assert!((ln_gamma(5.0) - 24.0_f64.ln()).abs() < 1e-9);
        let half = 0.5 * std::f64::consts::PI.ln();
        assert!((ln_gamma(0.5) - half).abs() < 1e-9);
    }

    #[test]
    fn ln_gamma_is_stable_for_large_arguments() {
        // Γ(1,000,001) must not overflow or lose precision catastrophically;
        // ln Γ(1e6) ≈ 1.28e7 (N ln N − N).
        let value = ln_gamma(1_000_001.0);

        assert!(value.is_finite());
        assert!(value > 1.0e7 && value < 1.0e8, "was {value}");
    }
}
