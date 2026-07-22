//! Parsing of user-provided chance strings.
//!
//! Port of `WynnUtilsCog._parse_base_chance` from `faz-bot-app-discord`
//! (`src/faz/bot/app/discord/cog/wynn_utils_cog.py`).
//!
//! Supported formats:
//! - `"1.2%"` — a percentage
//! - `"1.2/100"` — a fraction
//! - `"0.012"` — a plain decimal probability

/// Error returned when a base chance string cannot be parsed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseBaseChanceError {
    /// The input did not match any supported format.
    InvalidFormat,
    /// A fractional input had a zero denominator.
    DivisionByZero,
}

impl std::fmt::Display for ParseBaseChanceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidFormat => {
                write!(
                    f,
                    "invalid format: use e.g. \"1.2%\", \"1.2/100\", or \"0.012\""
                )
            }
            Self::DivisionByZero => write!(f, "denominator cannot be zero"),
        }
    }
}

impl std::error::Error for ParseBaseChanceError {}

/// Parses a base chance string into a probability.
///
/// # Errors
///
/// Returns [`ParseBaseChanceError::InvalidFormat`] when the input matches no
/// supported format, and [`ParseBaseChanceError::DivisionByZero`] when a
/// fractional input has a zero denominator.
pub fn parse_base_chance(input: &str) -> Result<f64, ParseBaseChanceError> {
    let input = input.trim();

    if let Some(percent) = input.strip_suffix('%') {
        return percent
            .trim()
            .parse::<f64>()
            .map(|value| value / 100.0)
            .map_err(|_| ParseBaseChanceError::InvalidFormat);
    }

    if input.contains('/') {
        let mut parts = input.split('/');
        let (Some(numerator), Some(denominator), None) = (parts.next(), parts.next(), parts.next())
        else {
            return Err(ParseBaseChanceError::InvalidFormat);
        };
        let numerator = numerator
            .trim()
            .parse::<f64>()
            .map_err(|_| ParseBaseChanceError::InvalidFormat)?;
        let denominator = denominator
            .trim()
            .parse::<f64>()
            .map_err(|_| ParseBaseChanceError::InvalidFormat)?;
        if denominator == 0.0 {
            return Err(ParseBaseChanceError::DivisionByZero);
        }
        return Ok(numerator / denominator);
    }

    input
        .parse::<f64>()
        .map_err(|_| ParseBaseChanceError::InvalidFormat)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TOLERANCE: f64 = 1e-12;

    #[test]
    fn parses_percent_format() {
        let result = parse_base_chance("1.2%").expect("valid percent");

        assert!((result - 0.012).abs() < TOLERANCE);
    }

    #[test]
    fn parses_fraction_format() {
        let result = parse_base_chance("1.2/100").expect("valid fraction");

        assert!((result - 0.012).abs() < TOLERANCE);
    }

    #[test]
    fn parses_plain_decimal() {
        let result = parse_base_chance("0.012").expect("valid decimal");

        assert!((result - 0.012).abs() < TOLERANCE);
    }

    #[test]
    fn all_formats_agree_on_the_same_value() {
        // Table-driven equivalence: every supported spelling of 1.2%.
        let cases = ["1.2%", "1.2/100", "0.012", " 0.012 "];

        for case in cases {
            let parsed = parse_base_chance(case).unwrap_or_else(|e| panic!("{case:?}: {e}"));
            assert!(
                (parsed - 0.012).abs() < TOLERANCE,
                "{case:?} parsed to {parsed}"
            );
        }
    }

    #[test]
    fn parses_full_probability() {
        // Boundary: 100% == 1.0.
        let result = parse_base_chance("100%").expect("valid percent");

        assert!((result - 1.0).abs() < TOLERANCE);
    }

    #[test]
    fn parses_zero() {
        // Boundary: zero is a valid chance.
        let result = parse_base_chance("0%").expect("valid percent");

        assert_eq!(result, 0.0);
    }

    #[test]
    fn rejects_garbage_input() {
        let result = parse_base_chance("abc");

        assert_eq!(result, Err(ParseBaseChanceError::InvalidFormat));
    }

    #[test]
    fn rejects_empty_input() {
        let result = parse_base_chance("");

        assert_eq!(result, Err(ParseBaseChanceError::InvalidFormat));
    }

    #[test]
    fn rejects_multiple_slashes() {
        let result = parse_base_chance("1/2/3");

        assert_eq!(result, Err(ParseBaseChanceError::InvalidFormat));
    }

    #[test]
    fn rejects_bare_percent_sign() {
        let result = parse_base_chance("%");

        assert_eq!(result, Err(ParseBaseChanceError::InvalidFormat));
    }

    #[test]
    fn rejects_division_by_zero() {
        let result = parse_base_chance("1/0");

        assert_eq!(result, Err(ParseBaseChanceError::DivisionByZero));
    }
}
