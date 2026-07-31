//! Rarity-tier base drop probability theory.
//!
//! Wynncraft's API does not expose drop rates. These values are community
//! theory: a mob's ingredients are believed to drop according to a rarity
//! tier (0–6), each with a fixed base probability. Treat them as editable
//! estimates, not authoritative data.

/// One rarity tier and its theorised base drop probability.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RarityRate {
    /// Rarity tier, `0..=6`.
    pub tier: u8,
    /// Theorised unboosted drop probability per kill (e.g. `0.05` = 5%).
    pub base_probability: f64,
}

/// The rarity-tier theory table, ascending by tier.
pub const RARITY_BASE_RATES: [RarityRate; 7] = [
    RarityRate {
        tier: 0,
        base_probability: 1.0,
    },
    RarityRate {
        tier: 1,
        base_probability: 0.5,
    },
    RarityRate {
        tier: 2,
        base_probability: 0.15,
    },
    RarityRate {
        tier: 3,
        base_probability: 0.1,
    },
    RarityRate {
        tier: 4,
        base_probability: 0.05,
    },
    RarityRate {
        tier: 5,
        base_probability: 0.005,
    },
    RarityRate {
        tier: 6,
        base_probability: 0.001,
    },
];

/// Rarity tiers whose base probability lies within `[lower, upper]`.
pub fn tiers_within_interval(lower: f64, upper: f64) -> Vec<&'static RarityRate> {
    RARITY_BASE_RATES
        .iter()
        .filter(|rate| {
            rate.base_probability >= lower - f64::EPSILON
                && rate.base_probability <= upper + f64::EPSILON
        })
        .collect()
}

/// Rarity tier closest to the given base probability estimate.
pub fn closest_tier(probability: f64) -> &'static RarityRate {
    RARITY_BASE_RATES
        .iter()
        .min_by(|a, b| {
            let da = (a.base_probability - probability).abs();
            let db = (b.base_probability - probability).abs();
            da.partial_cmp(&db).expect("finite probabilities")
        })
        .expect("non-empty table")
}

#[cfg(test)]
mod tests {
    use super::*;

    const TOLERANCE: f64 = 1e-12;

    #[test]
    fn theory_table_matches_expected_values() {
        let expected = [1.0, 0.5, 0.15, 0.1, 0.05, 0.005, 0.001];

        assert_eq!(RARITY_BASE_RATES.len(), 7);
        for (index, rate) in RARITY_BASE_RATES.iter().enumerate() {
            assert_eq!(rate.tier as usize, index);
            assert!(
                (rate.base_probability - expected[index]).abs() < TOLERANCE,
                "tier {} expected {} got {}",
                index,
                expected[index],
                rate.base_probability
            );
        }
    }

    #[test]
    fn tiers_within_interval_matches_wide_band() {
        // A 1%–6% band covers tiers 2 (15%? no) — only 4 (5%) fits.
        let tiers = tiers_within_interval(0.01, 0.06);

        assert_eq!(tiers.len(), 1);
        assert_eq!(tiers[0].tier, 4);
    }

    #[test]
    fn tiers_within_interval_includes_edges() {
        // A band exactly on a tier boundary must include that tier.
        let tiers = tiers_within_interval(0.5, 1.0);

        assert_eq!(tiers.len(), 2);
        assert_eq!(tiers[0].tier, 0);
        assert_eq!(tiers[1].tier, 1);
    }

    #[test]
    fn tiers_within_interval_empty_when_band_is_gap() {
        // Between tiers: 6%–9% contains no tier.
        let tiers = tiers_within_interval(0.06, 0.09);

        assert!(tiers.is_empty());
    }

    #[test]
    fn closest_tier_finds_nearest() {
        assert_eq!(closest_tier(0.16).tier, 2);
        assert_eq!(closest_tier(0.49).tier, 1);
        assert_eq!(closest_tier(0.001).tier, 6);
    }
}
