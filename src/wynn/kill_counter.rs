//! Kill counter / dry-streak calculator via the geometric distribution.
//!
//! For a fixed per-kill drop probability `p`, the number of kills until the
//! first drop is geometric. This module answers the farming questions: the
//! chance of having seen a drop by `kills` kills, the chance of still being
//! dry, the expected and median kills to a drop, and the kill count needed to
//! reach a target confidence.

/// Geometric-distribution farming statistics.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KillCounter {
    probability: f64,
}

impl KillCounter {
    /// Creates a counter for a per-kill drop probability.
    pub fn new(probability: f64) -> Self {
        Self { probability }
    }

    /// `P(at least one drop within `kills` kills)` = `1 - (1-p)^kills`.
    ///
    /// Returns 0 when `kills` is zero, and 1 when `p == 1`.
    pub fn probability_of_drop_by(&self, kills: u64) -> f64 {
        if kills == 0 {
            return 0.0;
        }
        1.0 - self.probability_of_dry_streak(kills)
    }

    /// `P(no drop in `kills` kills)` = `(1-p)^kills`.
    ///
    /// Returns 1 when `kills` is zero and 0 when `p == 1`.
    pub fn probability_of_dry_streak(&self, kills: u64) -> f64 {
        if kills == 0 {
            return 1.0;
        }
        (1.0 - self.probability).powi(kills as i32)
    }

    /// Expected kills until the first drop: `1/p`. Infinite when `p == 0`.
    pub fn expected_kills(&self) -> f64 {
        if self.probability == 0.0 {
            return f64::INFINITY;
        }
        1.0 / self.probability
    }

    /// Median kills until the first drop: `ln(0.5) / ln(1-p)`.
    pub fn median_kills(&self) -> f64 {
        self.kills_for_probability(0.5)
    }

    /// Smallest `kills` such that `P(drop by kills) >= level`.
    ///
    /// Infinite when `p == 0`.
    pub fn kills_for_confidence(&self, level: f64) -> f64 {
        self.kills_for_probability(level)
    }

    /// Smallest `kills` such that `P(drop by kills) >= target`.
    fn kills_for_probability(&self, target: f64) -> f64 {
        if self.probability == 0.0 {
            return f64::INFINITY;
        }
        let target = target.clamp(0.0, 1.0);
        if self.probability >= 1.0 || target <= 0.0 {
            return 0.0;
        }
        if target >= 1.0 {
            return f64::INFINITY;
        }
        (1.0 - target).ln() / (1.0 - self.probability).ln()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TOLERANCE: f64 = 1e-9;

    #[test]
    fn single_kill_matches_probability() {
        let counter = KillCounter::new(0.2);

        assert!((counter.probability_of_drop_by(1) - 0.2).abs() < TOLERANCE);
        assert!((counter.probability_of_dry_streak(1) - 0.8).abs() < TOLERANCE);
    }

    #[test]
    fn drop_by_and_dry_streak_are_complements() {
        let counter = KillCounter::new(0.05);

        for kills in [1, 10, 100, 500] {
            let by = counter.probability_of_drop_by(kills);
            let dry = counter.probability_of_dry_streak(kills);
            assert!((by + dry - 1.0).abs() < 1e-12, "kills {kills}");
        }
    }

    #[test]
    fn drop_by_matches_manual_formula() {
        // p = 0.01, 100 kills: 1 - 0.99^100.
        let counter = KillCounter::new(0.01);

        let expected = 1.0 - 0.99_f64.powi(100);
        assert!((counter.probability_of_drop_by(100) - expected).abs() < TOLERANCE);
    }

    #[test]
    fn expected_kills_is_one_over_probability() {
        let counter = KillCounter::new(0.02);

        assert!((counter.expected_kills() - 50.0).abs() < TOLERANCE);
    }

    #[test]
    fn median_kills_for_fair_odds_is_one() {
        // p = 0.5: ln(0.5)/ln(0.5) = 1.
        let counter = KillCounter::new(0.5);

        assert!((counter.median_kills() - 1.0).abs() < TOLERANCE);
    }

    #[test]
    fn median_kills_matches_manual_formula() {
        let counter = KillCounter::new(0.05);

        let expected = 0.5_f64.ln() / 0.95_f64.ln();
        assert!((counter.median_kills() - expected).abs() < TOLERANCE);
    }

    #[test]
    fn kills_for_confidence_rounds_up() {
        // 95% confidence at p = 0.01: ln(0.05)/ln(0.99) ≈ 298.07, so 299.
        let counter = KillCounter::new(0.01);

        let kills = counter.kills_for_confidence(0.95);
        assert!(kills > 298.0 && kills < 300.0, "was {kills}");
        assert!(counter.probability_of_drop_by(kills.ceil() as u64) >= 0.95);
    }

    #[test]
    fn half_confidence_is_median() {
        let counter = KillCounter::new(0.1);

        assert!((counter.kills_for_confidence(0.5) - counter.median_kills()).abs() < TOLERANCE);
    }

    #[test]
    fn zero_probability_is_never_confident() {
        let counter = KillCounter::new(0.0);

        assert_eq!(counter.probability_of_drop_by(1000), 0.0);
        assert_eq!(counter.probability_of_dry_streak(1000), 1.0);
        assert_eq!(counter.expected_kills(), f64::INFINITY);
        assert_eq!(counter.median_kills(), f64::INFINITY);
        assert_eq!(counter.kills_for_confidence(0.95), f64::INFINITY);
    }

    #[test]
    fn certain_probability_drops_immediately() {
        let counter = KillCounter::new(1.0);

        assert_eq!(counter.probability_of_drop_by(1), 1.0);
        assert_eq!(counter.probability_of_dry_streak(1), 0.0);
        assert_eq!(counter.kills_for_confidence(0.99), 0.0);
    }

    #[test]
    fn zero_kills_means_no_drops_and_full_streak() {
        let counter = KillCounter::new(0.1);

        assert_eq!(counter.probability_of_drop_by(0), 0.0);
        assert_eq!(counter.probability_of_dry_streak(0), 1.0);
    }
}
