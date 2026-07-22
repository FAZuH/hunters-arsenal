//! Ingredient drop probability after loot bonus and loot quality.
//!
//! Port of `IngredientDropProbability` from `faz-bot-core`
//! (`src/faz/bot/wynn/util/ingredient_drop_probability.py`).

/// Ingredient drop chance boosted by loot quality and loot bonus.
#[derive(PartialEq)]
pub struct IngredientDropProbability {
    base_probability: f64,
    loot_quality: i64,
    loot_bonus: i64,
}

impl IngredientDropProbability {
    /// Creates a new calculator for a base drop probability (e.g. `0.012`
    /// for 1.2%).
    pub fn new(base_probability: f64, loot_quality: i64, loot_bonus: i64) -> Self {
        Self {
            base_probability,
            loot_quality,
            loot_bonus,
        }
    }

    /// Unboosted base drop probability.
    pub fn base_probability(&self) -> f64 {
        self.base_probability
    }

    /// Loot quality value, in percent.
    pub fn loot_quality(&self) -> i64 {
        self.loot_quality
    }

    /// Loot bonus value, in percent.
    pub fn loot_bonus(&self) -> i64 {
        self.loot_bonus
    }

    /// Combined loot boost (quality + bonus), in percent.
    pub fn loot_boost(&self) -> i64 {
        self.loot_quality + self.loot_bonus
    }

    /// Drop probability after applying the combined loot boost:
    /// `base * (loot_boost + 100) / 100`.
    pub fn boosted_probability(&self) -> f64 {
        self.base_probability * (self.loot_boost() as f64 + 100.0) / 100.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TOLERANCE: f64 = 1e-12;

    #[test]
    fn zero_boost_leaves_probability_unchanged() {
        let calc = IngredientDropProbability::new(0.012, 0, 0);

        assert!((calc.boosted_probability() - 0.012).abs() < TOLERANCE);
    }

    #[test]
    fn combines_quality_and_bonus_into_boost() {
        let calc = IngredientDropProbability::new(0.012, 10, 20);

        assert_eq!(calc.loot_boost(), 30);
    }

    #[test]
    fn boosts_probability_proportionally() {
        // 1.2% base with a combined 30% boost: 0.012 * 1.3.
        let calc = IngredientDropProbability::new(0.012, 10, 20);

        assert!((calc.boosted_probability() - 0.012 * 1.3).abs() < TOLERANCE);
    }

    #[test]
    fn full_boost_doubles_probability() {
        // Boundary: a +100% combined boost exactly doubles the chance.
        let calc = IngredientDropProbability::new(0.05, 60, 40);

        assert!((calc.boosted_probability() - 0.1).abs() < TOLERANCE);
    }

    #[test]
    fn zero_base_probability_stays_zero() {
        // Boundary: boosting a zero chance must remain zero.
        let calc = IngredientDropProbability::new(0.0, 80, 45);

        assert_eq!(calc.boosted_probability(), 0.0);
    }

    #[test]
    fn exposes_base_values() {
        let calc = IngredientDropProbability::new(0.5, 12, 34);

        assert!((calc.base_probability() - 0.5).abs() < TOLERANCE);
        assert_eq!(calc.loot_quality(), 12);
        assert_eq!(calc.loot_bonus(), 34);
    }
}
