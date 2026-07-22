//! A single ingredient's roll range and effectiveness, as entered by the user.
//!
//! Port of `IngredientField` from `faz-bot-core`
//! (`src/faz/bot/wynn/util/ingredient_field.py`).

/// Error returned when an ingredient's parameters are invalid.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IngredientFieldError {
    /// `min_value` was greater than `max_value`.
    MinGreaterThanMax,
}

impl std::fmt::Display for IngredientFieldError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::MinGreaterThanMax => {
                write!(f, "minimum value cannot be greater than maximum value")
            }
        }
    }
}

impl std::error::Error for IngredientFieldError {}

/// Ingredient roll bounds (`min_value..=max_value`) plus an effectiveness
/// boost in percent (e.g. `30` means the roll is multiplied by 1.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IngredientField {
    min_value: i64,
    max_value: i64,
    boost: i64,
}

impl IngredientField {
    /// Creates a new ingredient field.
    ///
    /// # Errors
    ///
    /// Returns [`IngredientFieldError::MinGreaterThanMax`] if
    /// `min_value > max_value`.
    pub fn new(min_value: i64, max_value: i64, boost: i64) -> Result<Self, IngredientFieldError> {
        if min_value > max_value {
            return Err(IngredientFieldError::MinGreaterThanMax);
        }
        Ok(Self {
            min_value,
            max_value,
            boost,
        })
    }

    /// Ingredient minimum value.
    pub fn min_value(&self) -> i64 {
        self.min_value
    }

    /// Ingredient maximum value.
    pub fn max_value(&self) -> i64 {
        self.max_value
    }

    /// Ingredient effectiveness boost, in percent.
    pub fn boost(&self) -> i64 {
        self.boost
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_field_when_min_is_less_than_max() {
        // Arrange / Act
        let field = IngredientField::new(5, 10, 30).expect("valid field");

        // Assert
        assert_eq!(field.min_value(), 5);
        assert_eq!(field.max_value(), 10);
        assert_eq!(field.boost(), 30);
    }

    #[test]
    fn creates_field_when_min_equals_max() {
        // Boundary: an empty range is still a valid single-valued ingredient.
        let field = IngredientField::new(7, 7, 0).expect("valid field");

        assert_eq!(field.min_value(), 7);
        assert_eq!(field.max_value(), 7);
    }

    #[test]
    fn rejects_min_greater_than_max() {
        let result = IngredientField::new(10, 5, 0);

        assert_eq!(result, Err(IngredientFieldError::MinGreaterThanMax));
    }

    #[test]
    fn accepts_negative_ranges_and_negative_boost() {
        // Wynncraft ingredients legitimately roll negative stats and can have
        // negative effectiveness; the Python implementation allows both.
        let field = IngredientField::new(-12, -5, -30).expect("valid field");

        assert_eq!(field.min_value(), -12);
        assert_eq!(field.max_value(), -5);
        assert_eq!(field.boost(), -30);
    }
}
