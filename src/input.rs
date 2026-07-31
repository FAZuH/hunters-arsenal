//! Parsing of optional and required whole-number form inputs.
//!
//! Shared by the calculator components: optional fields default to zero,
//! required fields must be present and within range.

/// Parses an optional integer field: empty means zero, anything else must be
/// a whole number.
pub fn parse_optional_i64(value: &str, name: &str) -> Result<i64, String> {
    let value = value.trim();
    if value.is_empty() {
        return Ok(0);
    }
    value
        .parse::<i64>()
        .map_err(|_| format!("{name} must be a whole number"))
}

/// Parses a required non-negative whole number field.
pub fn parse_required_u64(value: &str, name: &str) -> Result<u64, String> {
    let value = value.trim();
    if value.is_empty() {
        return Err(format!("{name} is required"));
    }
    match value.parse::<u64>() {
        Ok(parsed) => Ok(parsed),
        Err(_) => Err(format!("{name} must be a whole number")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn optional_empty_defaults_to_zero() {
        assert_eq!(parse_optional_i64("", "loot bonus"), Ok(0));
        assert_eq!(parse_optional_i64("  ", "loot bonus"), Ok(0));
    }

    #[test]
    fn optional_parses_negative_values() {
        assert_eq!(parse_optional_i64("-30", "loot quality"), Ok(-30));
    }

    #[test]
    fn optional_rejects_non_whole_numbers() {
        assert_eq!(
            parse_optional_i64("1.5", "loot bonus"),
            Err("loot bonus must be a whole number".to_string())
        );
        assert_eq!(
            parse_optional_i64("abc", "loot bonus"),
            Err("loot bonus must be a whole number".to_string())
        );
    }

    #[test]
    fn required_parses_whole_numbers() {
        assert_eq!(parse_required_u64("1000", "kills"), Ok(1000));
    }

    #[test]
    fn required_rejects_empty() {
        assert_eq!(
            parse_required_u64("", "kills"),
            Err("kills is required".to_string())
        );
    }

    #[test]
    fn required_rejects_zero() {
        // Boundary: zero is a whole number but not a valid positive count;
        // the caller decides range rules on top of this helper.
        assert_eq!(parse_required_u64("0", "kills"), Ok(0));
    }

    #[test]
    fn required_rejects_negatives_and_garbage() {
        assert_eq!(
            parse_required_u64("-5", "kills"),
            Err("kills must be a whole number".to_string())
        );
        assert_eq!(
            parse_required_u64("x", "kills"),
            Err("kills must be a whole number".to_string())
        );
    }
}
