//! Base drop rate estimation from observed kills and drops.
//!
//! Given the number of kills, the number of drops seen, the loot quality and
//! loot bonus used, and a confidence level, computes a Wilson score interval
//! for the boosted per-kill drop rate and backs out the corresponding
//! interval for the unboosted base drop rate.

use super::rarity_rates::closest_tier;
use super::rarity_rates::tiers_within_interval;

/// Requested confidence level, mapped to a standard-normal z-score.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfidenceLevel {
    Ninety,
    NinetyFive,
    NinetyNine,
}

impl ConfidenceLevel {
    /// All levels, ascending.
    pub const ALL: [ConfidenceLevel; 3] = [
        ConfidenceLevel::Ninety,
        ConfidenceLevel::NinetyFive,
        ConfidenceLevel::NinetyNine,
    ];

    /// Display label, e.g. `95%`.
    pub fn label(self) -> &'static str {
        match self {
            Self::Ninety => "90%",
            Self::NinetyFive => "95%",
            Self::NinetyNine => "99%",
        }
    }

    /// Standard-normal quantile for a two-sided interval at this level.
    pub fn z_score(self) -> f64 {
        match self {
            Self::Ninety => 1.644_853_626_951_472_2,
            Self::NinetyFive => 1.959_963_984_540_054,
            Self::NinetyNine => 2.575_829_303_548_900_4,
        }
    }
}

/// Error returned when the observed data cannot estimate a base rate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BaseDropConfidenceError {
    /// `kills` was zero; there is no sample to estimate from.
    NoKills,
    /// `drops` exceeded `kills`, which is impossible.
    DropsExceedKills,
    /// The combined loot boost (`lq + lb`) was at most -100%, so the boosted
    /// rate is zero or negative and cannot be backed out to a base rate.
    NonPositiveBoost,
}

impl std::fmt::Display for BaseDropConfidenceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NoKills => write!(f, "kills must be at least 1"),
            Self::DropsExceedKills => write!(f, "drops cannot exceed kills"),
            Self::NonPositiveBoost => write!(
                f,
                "combined loot boost (loot quality + loot bonus) must be greater than -100%"
            ),
        }
    }
}

impl std::error::Error for BaseDropConfidenceError {}

/// Observed kills/drops plus loot boost, producing a base-rate interval.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BaseDropConfidence {
    kills: u64,
    drops: u64,
    loot_quality: i64,
    loot_bonus: i64,
    level: ConfidenceLevel,
}

impl BaseDropConfidence {
    /// Creates an estimator.
    ///
    /// # Errors
    ///
    /// Returns [`BaseDropConfidenceError::NoKills`] when `kills` is zero,
    /// [`BaseDropConfidenceError::DropsExceedKills`] when `drops > kills`, and
    /// [`BaseDropConfidenceError::NonPositiveBoost`] when
    /// `loot_quality + loot_bonus <= -100`.
    pub fn new(
        kills: u64,
        drops: u64,
        loot_quality: i64,
        loot_bonus: i64,
        level: ConfidenceLevel,
    ) -> Result<Self, BaseDropConfidenceError> {
        if kills == 0 {
            return Err(BaseDropConfidenceError::NoKills);
        }
        if drops > kills {
            return Err(BaseDropConfidenceError::DropsExceedKills);
        }
        if loot_quality + loot_bonus <= -100 {
            return Err(BaseDropConfidenceError::NonPositiveBoost);
        }
        Ok(Self {
            kills,
            drops,
            loot_quality,
            loot_bonus,
            level,
        })
    }

    /// Number of kills in the sample.
    pub fn kills(&self) -> u64 {
        self.kills
    }

    /// Number of drops observed in the sample.
    pub fn drops(&self) -> u64 {
        self.drops
    }

    /// Loot quality value, in percent.
    pub fn loot_quality(&self) -> i64 {
        self.loot_quality
    }

    /// Loot bonus value, in percent.
    pub fn loot_bonus(&self) -> i64 {
        self.loot_bonus
    }

    /// Confidence level used for the interval.
    pub fn level(&self) -> ConfidenceLevel {
        self.level
    }

    /// Combined loot boost multiplier: `(100 + lq + lb) / 100`.
    pub fn boost_multiplier(&self) -> f64 {
        (self.loot_quality as f64 + self.loot_bonus as f64 + 100.0) / 100.0
    }

    /// Observed boosted drop rate: `drops / kills`.
    pub fn observed_boosted_rate(&self) -> f64 {
        self.drops as f64 / self.kills as f64
    }

    /// Wilson score interval for the boosted drop rate, inclusive `[lo, hi]`.
    pub fn boosted_interval(&self) -> (f64, f64) {
        wilson_interval(self.drops, self.kills, self.level.z_score())
            .expect("validated inputs cannot fail wilson_interval")
    }

    /// Point estimate of the unboosted base drop rate.
    pub fn base_estimate(&self) -> f64 {
        self.observed_boosted_rate() / self.boost_multiplier()
    }

    /// Confidence interval for the unboosted base drop rate.
    pub fn base_interval(&self) -> (f64, f64) {
        let (lower, upper) = self.boosted_interval();
        let multiplier = self.boost_multiplier();
        (lower / multiplier, upper / multiplier)
    }

    /// Rarity tiers whose base rate falls inside the base interval.
    pub fn compatible_tiers(&self) -> Vec<&'static crate::wynn::RarityRate> {
        let (lower, upper) = self.base_interval();
        tiers_within_interval(lower, upper)
    }

    /// Rarity tier closest to the base point estimate.
    pub fn closest_tier(&self) -> &'static crate::wynn::RarityRate {
        closest_tier(self.base_estimate())
    }
}

/// Wilson score interval for a binomial proportion.
///
/// Returns `None` when `trials` is zero or `successes > trials`. Unlike the
/// normal approximation, the interval never collapses to a point at
/// `successes == 0` or `successes == trials`.
pub fn wilson_interval(successes: u64, trials: u64, z: f64) -> Option<(f64, f64)> {
    if trials == 0 || successes > trials {
        return None;
    }
    let p = successes as f64 / trials as f64;
    let n = trials as f64;
    let z2 = z * z;
    let denominator = 1.0 + z2 / n;
    let center = (p + z2 / (2.0 * n)) / denominator;
    let half_width = z * (p * (1.0 - p) / n + z2 / (4.0 * n * n)).sqrt() / denominator;
    Some((
        (center - half_width).max(0.0),
        (center + half_width).min(1.0),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    const TOLERANCE: f64 = 1e-9;

    fn interval(successes: u64, trials: u64, level: ConfidenceLevel) -> (f64, f64) {
        BaseDropConfidence::new(trials, successes, 0, 0, level)
            .expect("valid sample")
            .base_interval()
    }

    #[test]
    fn zero_boost_means_base_interval_equals_boosted_interval() {
        let calc = BaseDropConfidence::new(100, 50, 0, 0, ConfidenceLevel::NinetyFive)
            .expect("valid sample");

        assert_eq!(calc.boost_multiplier(), 1.0);
        let (base_lo, base_hi) = calc.base_interval();
        let (boosted_lo, boosted_hi) = calc.boosted_interval();
        assert!((base_lo - boosted_lo).abs() < TOLERANCE);
        assert!((base_hi - boosted_hi).abs() < TOLERANCE);
    }

    #[test]
    fn wilson_matches_independently_computed_reference() {
        // 50 successes out of 100 at 95%: known Wilson result.
        let (lower, upper) = interval(50, 100, ConfidenceLevel::NinetyFive);

        assert!((lower - 0.403_831_529_6).abs() < 1e-9, "lower was {lower}");
        assert!((upper - 0.596_168_470_4).abs() < 1e-9, "upper was {upper}");
    }

    #[test]
    fn zero_drops_still_yields_finite_interval() {
        // Boundary: observing no drops must not collapse the interval to 0.
        let (lower, upper) = interval(0, 100, ConfidenceLevel::NinetyFive);

        assert!(lower > 0.0);
        assert!(upper < 1.0);
        assert!(lower < upper);
    }

    #[test]
    fn all_drops_still_yields_finite_interval() {
        // Boundary: observing a drop every kill must not collapse to a point;
        // the Wilson upper bound clamps to exactly 1.0.
        let (lower, upper) = interval(100, 100, ConfidenceLevel::NinetyFive);

        assert!(lower > 0.0);
        assert!(lower < 1.0);
        assert_eq!(upper, 1.0);
    }

    #[test]
    fn wider_levels_widen_the_interval() {
        let (lo90, hi90) = interval(10, 1000, ConfidenceLevel::Ninety);
        let (lo99, hi99) = interval(10, 1000, ConfidenceLevel::NinetyNine);

        assert!(
            lo99 < lo90,
            "99% lower {lo99} must be below 90% lower {lo90}"
        );
        assert!(
            hi99 > hi90,
            "99% upper {hi99} must be above 90% upper {hi90}"
        );
    }

    #[test]
    fn boost_backs_out_base_rate() {
        // Observed 1% boosted with a +100% boost implies a 0.5% base rate.
        let calc = BaseDropConfidence::new(1000, 10, 60, 40, ConfidenceLevel::NinetyFive)
            .expect("valid sample");

        assert!((calc.boost_multiplier() - 2.0).abs() < TOLERANCE);
        assert!((calc.base_estimate() - 0.005).abs() < TOLERANCE);
        let (lower, upper) = calc.base_interval();
        let (boosted_lo, boosted_hi) = calc.boosted_interval();
        assert!((lower - boosted_lo / 2.0).abs() < TOLERANCE);
        assert!((upper - boosted_hi / 2.0).abs() < TOLERANCE);
    }

    #[test]
    fn rejects_zero_kills() {
        let result = BaseDropConfidence::new(0, 0, 0, 0, ConfidenceLevel::NinetyFive);

        assert_eq!(result, Err(BaseDropConfidenceError::NoKills));
    }

    #[test]
    fn rejects_drops_exceeding_kills() {
        let result = BaseDropConfidence::new(10, 11, 0, 0, ConfidenceLevel::NinetyFive);

        assert_eq!(result, Err(BaseDropConfidenceError::DropsExceedKills));
    }

    #[test]
    fn rejects_boost_of_exactly_minus_hundred() {
        // Boundary: a -100% boost makes the boosted rate zero.
        let result = BaseDropConfidence::new(10, 1, -100, 0, ConfidenceLevel::NinetyFive);

        assert_eq!(result, Err(BaseDropConfidenceError::NonPositiveBoost));
    }

    #[test]
    fn accepts_boost_just_above_minus_hundred() {
        let result = BaseDropConfidence::new(10, 1, -99, 0, ConfidenceLevel::NinetyFive);

        assert!(result.is_ok());
    }

    #[test]
    fn compatible_tiers_from_observed_data() {
        // 100 kills, 5 drops, no boost: base ~5%, so tier 4 should fit.
        let calc = BaseDropConfidence::new(100, 5, 0, 0, ConfidenceLevel::NinetyFive)
            .expect("valid sample");

        let tiers = calc.compatible_tiers();
        assert!(tiers.iter().any(|rate| rate.tier == 4), "expected tier 4");
    }

    #[test]
    fn closest_tier_identifies_theory_match() {
        let calc = BaseDropConfidence::new(1000, 50, 0, 0, ConfidenceLevel::NinetyFive)
            .expect("valid sample");

        assert_eq!(calc.closest_tier().tier, 4);
    }

    #[test]
    fn wilson_rejects_invalid_inputs() {
        assert_eq!(wilson_interval(0, 0, 1.96), None);
        assert_eq!(wilson_interval(2, 1, 1.96), None);
    }

    #[test]
    fn z_scores_are_standard() {
        assert!((ConfidenceLevel::Ninety.z_score() - 1.644_853_6).abs() < 1e-6);
        assert!((ConfidenceLevel::NinetyFive.z_score() - 1.959_964).abs() < 1e-6);
        assert!((ConfidenceLevel::NinetyNine.z_score() - 2.575_829_3).abs() < 1e-6);
    }
}
