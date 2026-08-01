//! How a probability distribution is sliced for display.
//!
//! A distribution can be shown as its raw probability mass function, its
//! survival function (`P(outcome >= k)`), or its cumulative distribution
//! (`P(outcome <= k)`). All calculators that render distribution tables share
//! this one view concept, and the slicing math lives here so it is not
//! re-implemented at each call site.

/// The slice of a distribution that a table renders.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    strum::Display,
    strum::EnumIter,
    serde::Serialize,
    serde::Deserialize,
)]
pub enum DistributionView {
    /// The raw probability mass function, `P(exactly k)`.
    Distribution,
    /// The survival function, `P(at least k)`.
    #[strum(serialize = "At least")]
    AtLeast,
    /// The cumulative distribution, `P(at most k)`.
    #[strum(serialize = "At most")]
    AtMost,
}

/// Turns a list of `(count, P(exactly count))` rows into the requested view.
///
/// Cumulative views start at the first row of the slice, so the slice must
/// start at the true lower bound of the distribution for the sums to be
/// correct.
pub fn cumulative_series<C: Copy>(rows: &[(C, f64)], view: DistributionView) -> Vec<(C, f64)> {
    match view {
        DistributionView::Distribution => rows.to_vec(),
        DistributionView::AtLeast => {
            let mut cumulative = 1.0;
            rows.iter()
                .map(|&(count, probability)| {
                    let entry = (count, cumulative);
                    cumulative -= probability;
                    entry
                })
                .collect()
        }
        DistributionView::AtMost => {
            let mut cumulative = 0.0;
            rows.iter()
                .map(|&(count, probability)| {
                    cumulative += probability;
                    (count, cumulative)
                })
                .collect()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TOLERANCE: f64 = 1e-12;

    #[test]
    fn distribution_view_passes_rows_through() {
        let rows = [(1, 0.25), (2, 0.75)];

        let series = cumulative_series(&rows, DistributionView::Distribution);

        assert_eq!(series, rows.to_vec());
    }

    #[test]
    fn at_least_computes_suffix_sums() {
        let rows = [(1, 0.25), (2, 0.75)];

        let series = cumulative_series(&rows, DistributionView::AtLeast);

        assert_eq!(series.len(), 2);
        assert!((series[0].1 - 1.0).abs() < TOLERANCE);
        assert!((series[1].1 - 0.75).abs() < TOLERANCE);
    }

    #[test]
    fn at_most_computes_prefix_sums() {
        let rows = [(1, 0.25), (2, 0.75)];

        let series = cumulative_series(&rows, DistributionView::AtMost);

        assert_eq!(series.len(), 2);
        assert!((series[0].1 - 0.25).abs() < TOLERANCE);
        assert!((series[1].1 - 1.0).abs() < TOLERANCE);
    }

    #[test]
    fn labels_match_display_names() {
        assert_eq!(DistributionView::Distribution.to_string(), "Distribution");
        assert_eq!(DistributionView::AtLeast.to_string(), "At least");
        assert_eq!(DistributionView::AtMost.to_string(), "At most");
    }
}
