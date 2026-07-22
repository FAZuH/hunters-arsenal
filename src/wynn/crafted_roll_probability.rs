//! Crafted roll probability distribution via convolution of ingredient
//! distributions.
//!
//! Port of `CraftedRollProbability` from `faz-bot-core`
//! (`src/faz/bot/wynn/util/crafted_roll_probability.py`).
//!
//! Each ingredient is sampled at 101 evenly spaced points across its range
//! (matching `numpy.linspace(min, max, 101)`). Each sample is rounded with
//! round-half-to-even (matching `numpy.round`), scaled by the ingredient's
//! effectiveness, and floored to an integer roll. The per-ingredient
//! probability distributions are then convolved to obtain the distribution of
//! the total crafted roll.

use std::collections::BTreeMap;

use super::ingredient_field::IngredientField;

/// Number of evenly spaced samples taken across an ingredient's range.
const SAMPLE_COUNT: usize = 101;

/// Probability mass function of a crafted roll.
///
/// Rolls are integer values; `roll_pmfs` holds each attainable roll and its
/// probability in ascending roll order, with zero-probability gaps removed.
#[derive(PartialEq)]
pub struct CraftedRollProbability {
    min_roll: i64,
    max_roll: i64,
    roll_pmfs: Vec<(i64, f64)>,
}

impl CraftedRollProbability {
    /// Computes the crafted roll distribution for the given ingredients.
    pub fn new(ingredients: &[IngredientField]) -> Self {
        let mut min_roll: i64 = 0;
        let mut max_roll: i64 = 0;
        let mut convolution: Vec<f64> = vec![1.0];

        for ingredient in ingredients {
            let dist = IngredientDistribution::from_ingredient(ingredient);
            min_roll += dist.min_value();
            max_roll += dist.max_value();
            convolution = convolve(&convolution, dist.probabilities());
        }

        let roll_pmfs = convolution
            .iter()
            .enumerate()
            .filter(|&(_, &probability)| probability != 0.0)
            .map(|(index, &probability)| (min_roll + index as i64, probability))
            .collect();

        Self {
            min_roll,
            max_roll,
            roll_pmfs,
        }
    }

    /// Smallest attainable crafted roll.
    pub fn min_roll(&self) -> i64 {
        self.min_roll
    }

    /// Largest attainable crafted roll.
    pub fn max_roll(&self) -> i64 {
        self.max_roll
    }

    /// Probability mass function: `(roll, P(roll))` pairs, ascending by roll.
    pub fn roll_pmfs(&self) -> &[(i64, f64)] {
        &self.roll_pmfs
    }

    /// Survival function: `(roll, P(outcome >= roll))` pairs, ascending.
    pub fn at_least(&self) -> Vec<(i64, f64)> {
        let mut cumulative = 1.0;
        self.roll_pmfs
            .iter()
            .map(|&(roll, probability)| {
                let entry = (roll, cumulative);
                cumulative -= probability;
                entry
            })
            .collect()
    }

    /// Cumulative distribution: `(roll, P(outcome <= roll))` pairs, ascending.
    pub fn at_most(&self) -> Vec<(i64, f64)> {
        let mut cumulative = 0.0;
        self.roll_pmfs
            .iter()
            .map(|&(roll, probability)| {
                cumulative += probability;
                (roll, cumulative)
            })
            .collect()
    }
}

/// Per-ingredient probability distribution over boosted integer rolls.
struct IngredientDistribution {
    min_value: i64,
    max_value: i64,
    probabilities: Vec<f64>,
}

impl IngredientDistribution {
    fn from_ingredient(ingredient: &IngredientField) -> Self {
        let effectiveness = (ingredient.boost() as f64 + 100.0) * 0.01;

        let mut occurrences: BTreeMap<i64, usize> = BTreeMap::new();
        for sample_index in 0..SAMPLE_COUNT {
            let sample =
                linspace_sample(ingredient.min_value(), ingredient.max_value(), sample_index);
            let boosted_roll = (sample.round_ties_even() * effectiveness).floor() as i64;
            *occurrences.entry(boosted_roll).or_insert(0) += 1;
        }

        let min_value = *occurrences.keys().next().expect("samples exist");
        let max_value = *occurrences.keys().next_back().expect("samples exist");
        let probabilities = (min_value..=max_value)
            .map(|roll| occurrences.get(&roll).copied().unwrap_or(0) as f64 / SAMPLE_COUNT as f64)
            .collect();

        Self {
            min_value,
            max_value,
            probabilities,
        }
    }

    fn min_value(&self) -> i64 {
        self.min_value
    }

    fn max_value(&self) -> i64 {
        self.max_value
    }

    fn probabilities(&self) -> &[f64] {
        &self.probabilities
    }
}

/// Sample `index` of `SAMPLE_COUNT` evenly spaced values from `min` to `max`
/// inclusive, mirroring `numpy.linspace(min, max, 101)`: the step is computed
/// once and the final sample is exactly `max`.
fn linspace_sample(min: i64, max: i64, index: usize) -> f64 {
    if index == SAMPLE_COUNT - 1 {
        return max as f64;
    }
    let step = (max - min) as f64 / (SAMPLE_COUNT - 1) as f64;
    index as f64 * step + min as f64
}

/// Discrete convolution of two probability distributions.
fn convolve(left: &[f64], right: &[f64]) -> Vec<f64> {
    let mut result = vec![0.0; left.len() + right.len() - 1];
    for (i, &a) in left.iter().enumerate() {
        for (j, &b) in right.iter().enumerate() {
            result[i + j] += a * b;
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    const TOLERANCE: f64 = 1e-12;

    fn ingredient(min: i64, max: i64, boost: i64) -> IngredientField {
        IngredientField::new(min, max, boost).expect("test ingredient")
    }

    fn probability_of(pmfs: &[(i64, f64)], roll: i64) -> f64 {
        pmfs.iter()
            .find(|&&(r, _)| r == roll)
            .unwrap_or_else(|| panic!("roll {roll} missing from pmf"))
            .1
    }

    #[test]
    fn empty_ingredient_list_rolls_zero_with_certainty() {
        // Matches the Python implementation: the convolution identity.
        let calc = CraftedRollProbability::new(&[]);

        assert_eq!(calc.min_roll(), 0);
        assert_eq!(calc.max_roll(), 0);
        assert_eq!(calc.roll_pmfs(), &[(0, 1.0)]);
    }

    #[test]
    fn zero_zero_ingredient_contributes_nothing() {
        let calc = CraftedRollProbability::new(&[ingredient(0, 0, 0)]);

        assert_eq!(calc.roll_pmfs(), &[(0, 1.0)]);
    }

    #[test]
    fn fixed_value_ingredient_rolls_that_value() {
        let calc = CraftedRollProbability::new(&[ingredient(5, 5, 0)]);

        assert_eq!(calc.min_roll(), 5);
        assert_eq!(calc.max_roll(), 5);
        assert_eq!(calc.roll_pmfs(), &[(5, 1.0)]);
    }

    #[test]
    fn rounds_half_even_for_negative_half_values() {
        // numpy.round(-0.5) == -0 (round half to even). The samples
        // -1.00..=-0.51 round to -1 (50 samples), while -0.50..=0.00 round to
        // 0 (51 samples). A round-half-away-from-zero implementation would
        // assign 51/101 to -1 instead, so this test pins the rounding rule.
        let calc = CraftedRollProbability::new(&[ingredient(-1, 0, 0)]);

        assert!((probability_of(calc.roll_pmfs(), -1) - 50.0 / 101.0).abs() < TOLERANCE);
        assert!((probability_of(calc.roll_pmfs(), 0) - 51.0 / 101.0).abs() < TOLERANCE);
        assert_eq!(calc.roll_pmfs().len(), 2);
    }

    #[test]
    fn distributes_samples_across_two_adjacent_values() {
        // linspace(1, 2, 101): 1.00..=1.49 round to 1 (50 samples);
        // 1.50 rounds half-even to 2, and 1.51..=2.00 round to 2 (51 samples).
        let calc = CraftedRollProbability::new(&[ingredient(1, 2, 0)]);

        assert_eq!(calc.min_roll(), 1);
        assert_eq!(calc.max_roll(), 2);
        assert!((probability_of(calc.roll_pmfs(), 1) - 50.0 / 101.0).abs() < TOLERANCE);
        assert!((probability_of(calc.roll_pmfs(), 2) - 51.0 / 101.0).abs() < TOLERANCE);
    }

    #[test]
    fn boost_scales_roll_range() {
        // Effectiveness 2.0: rolls land in floor(round(v) * 2) for v in 0..=10.
        let calc = CraftedRollProbability::new(&[ingredient(0, 10, 100)]);

        assert_eq!(calc.min_roll(), 0);
        assert_eq!(calc.max_roll(), 20);
    }

    #[test]
    fn boost_applies_to_fixed_value() {
        let calc = CraftedRollProbability::new(&[ingredient(5, 5, 100)]);

        assert_eq!(calc.roll_pmfs(), &[(10, 1.0)]);
    }

    #[test]
    fn negative_boost_floors_negative_products() {
        // floor(-5 * 1.5) == floor(-7.5) == -8. A truncating implementation
        // would produce -7, so this pins the floor semantics for negatives.
        let calc = CraftedRollProbability::new(&[ingredient(-5, -5, 50)]);

        assert_eq!(calc.roll_pmfs(), &[(-8, 1.0)]);
    }

    #[test]
    fn convolves_two_ingredients() {
        // Each ingredient: P(1) = 50/101, P(2) = 51/101 (see
        // distributes_samples_across_two_adjacent_values). The total is the
        // convolution, computed independently here.
        let p1 = 50.0 / 101.0;
        let p2 = 51.0 / 101.0;
        let calc = CraftedRollProbability::new(&[ingredient(1, 2, 0), ingredient(1, 2, 0)]);

        assert_eq!(calc.min_roll(), 2);
        assert_eq!(calc.max_roll(), 4);
        assert!((probability_of(calc.roll_pmfs(), 2) - p1 * p1).abs() < TOLERANCE);
        assert!((probability_of(calc.roll_pmfs(), 3) - 2.0 * p1 * p2).abs() < TOLERANCE);
        assert!((probability_of(calc.roll_pmfs(), 4) - p2 * p2).abs() < TOLERANCE);
    }

    #[test]
    fn min_and_max_roll_sum_across_ingredients() {
        let calc = CraftedRollProbability::new(&[ingredient(1, 2, 0), ingredient(5, 5, 100)]);

        assert_eq!(calc.min_roll(), 11);
        assert_eq!(calc.max_roll(), 12);
    }

    #[test]
    fn probabilities_sum_to_one() {
        let ingredients = [
            ingredient(-30, 45, 30),
            ingredient(0, 100, -15),
            ingredient(7, 7, 200),
            ingredient(-5, -1, 0),
        ];
        let calc = CraftedRollProbability::new(&ingredients);

        let total: f64 = calc.roll_pmfs().iter().map(|&(_, p)| p).sum();

        assert!((total - 1.0).abs() < 1e-9, "total probability was {total}");
    }

    #[test]
    fn at_least_computes_suffix_sums() {
        let calc = CraftedRollProbability::new(&[ingredient(1, 2, 0)]);

        let at_least = calc.at_least();

        assert_eq!(at_least.len(), 2);
        assert!((at_least[0].1 - 1.0).abs() < TOLERANCE);
        assert_eq!(at_least[0].0, 1);
        assert!((at_least[1].1 - 51.0 / 101.0).abs() < TOLERANCE);
        assert_eq!(at_least[1].0, 2);
    }

    #[test]
    fn at_most_computes_prefix_sums() {
        let calc = CraftedRollProbability::new(&[ingredient(1, 2, 0)]);

        let at_most = calc.at_most();

        assert_eq!(at_most.len(), 2);
        assert!((at_most[0].1 - 50.0 / 101.0).abs() < TOLERANCE);
        assert_eq!(at_most[0].0, 1);
        assert!((at_most[1].1 - 1.0).abs() < TOLERANCE);
        assert_eq!(at_most[1].0, 2);
    }

    #[test]
    fn linspace_endpoints_are_exact() {
        assert_eq!(linspace_sample(3, 7, 0), 3.0);
        assert_eq!(linspace_sample(3, 7, SAMPLE_COUNT - 1), 7.0);
    }

    #[test]
    fn convolve_spreads_mass_over_sum_range() {
        // Independently computed: [0.5, 0.5] * [0.25, 0.75].
        let result = convolve(&[0.5, 0.5], &[0.25, 0.75]);

        assert_eq!(result.len(), 3);
        assert!((result[0] - 0.125).abs() < TOLERANCE);
        assert!((result[1] - 0.5).abs() < TOLERANCE);
        assert!((result[2] - 0.375).abs() < TOLERANCE);
    }
}
