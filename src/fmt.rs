//! Display formatting for probabilities, matching the Discord bot's output.

/// Formats a probability as a percentage with two decimals, e.g. `12.34%`.
pub fn format_chance(probability: f64) -> String {
    format!("{:.2}%", probability * 100.0)
}

/// Formats a probability as `1 in N`, with `N` rounded to two decimals and
/// thousands-separated, mirroring the bot's `round(Decimal(1 / p), 2)`
/// rendered with `{:,}`. A zero probability renders as `∞`.
pub fn format_one_in_n(probability: f64) -> String {
    if probability <= 0.0 {
        return "∞".to_string();
    }
    let n = (1.0 / probability * 100.0).round() / 100.0;
    format_with_thousands(n)
}

/// Formats a probability interval as `lo – hi`, e.g. `0.80% – 1.20%`.
pub fn format_chance_range(lower: f64, upper: f64) -> String {
    format!("{} – {}", format_chance(lower), format_chance(upper))
}

/// Formats a count with two decimals and comma thousands separators, e.g.
/// `1,234.56`. Used for expected drop counts.
pub fn format_count(value: f64) -> String {
    format_with_thousands(value)
}

/// Renders a non-negative integer with comma thousands separators, e.g.
/// `12,345`. Used for kill counts.
pub fn format_integer(value: u64) -> String {
    let digits = value.to_string();
    let mut grouped = String::with_capacity(digits.len() + digits.len() / 3);
    for (index, ch) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            grouped.push(',');
        }
        grouped.push(ch);
    }
    grouped
}

/// Renders a non-negative f64 with two decimals and comma thousands
/// separators, e.g. `1,234,567.00`.
fn format_with_thousands(value: f64) -> String {
    let formatted = format!("{value:.2}");
    let (integer, fraction) = formatted
        .split_once('.')
        .expect("two-decimal formatting always contains a point");

    let mut grouped = String::with_capacity(integer.len() + integer.len() / 3);
    for (index, ch) in integer.chars().enumerate() {
        if index > 0 && (integer.len() - index) % 3 == 0 {
            grouped.push(',');
        }
        grouped.push(ch);
    }
    format!("{grouped}.{fraction}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chance_renders_two_decimals() {
        assert_eq!(format_chance(0.1234), "12.34%");
    }

    #[test]
    fn chance_renders_zero() {
        // Boundary: zero must not produce a sign or exponent.
        assert_eq!(format_chance(0.0), "0.00%");
    }

    #[test]
    fn chance_renders_full_probability() {
        assert_eq!(format_chance(1.0), "100.00%");
    }

    #[test]
    fn range_renders_both_bounds() {
        assert_eq!(format_chance_range(0.008, 0.012), "0.80% – 1.20%");
    }

    #[test]
    fn count_groups_thousands() {
        assert_eq!(format_count(1234.56), "1,234.56");
        assert_eq!(format_count(12.5), "12.50");
    }

    #[test]
    fn integer_groups_thousands() {
        assert_eq!(format_integer(0), "0");
        assert_eq!(format_integer(999), "999");
        assert_eq!(format_integer(1_000), "1,000");
        assert_eq!(format_integer(12_345_678), "12,345,678");
    }

    #[test]
    fn one_in_n_for_even_odds() {
        assert_eq!(format_one_in_n(0.5), "2.00");
    }

    #[test]
    fn one_in_n_rounds_to_two_decimals() {
        assert_eq!(format_one_in_n(0.3), "3.33");
    }

    #[test]
    fn one_in_n_groups_thousands() {
        assert_eq!(format_one_in_n(0.0001), "10,000.00");
    }

    #[test]
    fn one_in_n_groups_millions() {
        assert_eq!(format_one_in_n(0.0000001), "10,000,000.00");
    }

    #[test]
    fn one_in_n_for_certain_event() {
        assert_eq!(format_one_in_n(1.0), "1.00");
    }

    #[test]
    fn one_in_n_for_zero_probability() {
        // Boundary: zero must not panic on the thousands splitter.
        assert_eq!(format_one_in_n(0.0), "∞");
    }

    #[test]
    fn thousands_formatting_keeps_small_values_plain() {
        // Boundary: values below 1000 must not gain a leading comma.
        assert_eq!(format_with_thousands(999.995), "1,000.00");
        assert_eq!(format_with_thousands(12.5), "12.50");
    }
}
