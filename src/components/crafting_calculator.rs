use dioxus::prelude::*;

use crate::components::NumberInput;
use crate::components::ResetButton;
use crate::components::SegmentedControl;
use crate::fmt;
use crate::input::CalcOutcome;
use crate::persist;
use crate::wynn::CraftedRollProbability;
use crate::wynn::DistributionView;
use crate::wynn::IngredientField;

const MAX_INGREDIENTS: usize = 6;
const MAX_TABLE_ROWS: usize = 500;

#[derive(Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
struct RowInput {
    min: String,
    max: String,
    boost: String,
}

/// Parses one ingredient row: fully empty rows are ignored, partially filled
/// rows must parse and validate.
fn parse_row(index: usize, row: &RowInput) -> Result<Option<IngredientField>, String> {
    if row.min.trim().is_empty() && row.max.trim().is_empty() && row.boost.trim().is_empty() {
        return Ok(None);
    }
    let parse_field = |value: &str, name: &str| -> Result<i64, String> {
        let value = value.trim();
        if value.is_empty() {
            return Ok(0);
        }
        value
            .parse::<i64>()
            .map_err(|_| format!("ingredient {}: {name} must be a whole number", index + 1))
    };
    let field = IngredientField::new(
        parse_field(&row.min, "min")?,
        parse_field(&row.max, "max")?,
        parse_field(&row.boost, "efficiency")?,
    )
    .map_err(|e| format!("ingredient {}: {e}", index + 1))?;
    Ok(Some(field))
}

#[component]
pub fn CraftingCalculator() -> Element {
    let mut rows = persist::use_stored("ha-craft-rows", vec![RowInput::default(); 3]);
    let mut mode = persist::use_stored("ha-craft-mode", DistributionView::Distribution);

    use_effect(move || {
        let mut current = rows.write();
        if current.is_empty() {
            *current = vec![RowInput::default(); 3];
        } else if current.len() > MAX_INGREDIENTS {
            current.truncate(MAX_INGREDIENTS);
        }
    });

    let outcome = use_memo(move || {
        let mut fields = Vec::new();
        for (index, row) in rows.read().iter().enumerate() {
            match parse_row(index, row) {
                Ok(Some(field)) => fields.push(field),
                Ok(None) => {}
                Err(message) => return CalcOutcome::Invalid(message),
            }
        }
        if fields.is_empty() {
            return CalcOutcome::Empty;
        }
        CalcOutcome::Ready(CraftedRollProbability::new(&fields))
    });

    let snapshot = rows.read().clone();
    let can_add = snapshot.len() < MAX_INGREDIENTS;
    let can_remove = snapshot.len() > 1;

    rsx! {
        section {
            id: "crafting",
            class: "scroll-mt-20",
            h2 {
                class: "text-xl font-bold tracking-tight text-ink",
                "Crafted roll probability"
            }
            p {
                class: "mt-1 mb-5 text-sm text-body max-w-[65ch] text-pretty",
                "Enter up to {MAX_INGREDIENTS} ingredients. For each one, set the stat range \
                and effectiveness. The tool shows the chance for every possible roll."
            }

            div {
                class: "border border-hairline bg-surface-card p-4 sm:p-6",
                div {
                    class: "flex items-center justify-between gap-3 mb-4",
                    span {
                        class: "text-xs text-ash",
                        "values are saved in this browser"
                    }
                    ResetButton {
                        onclick: move |_| {
                            rows.set(vec![RowInput::default(); 3]);
                            mode.set(DistributionView::Distribution);
                        },
                    }
                }
                div {
                    class: "grid grid-cols-[1.25rem_minmax(0,1fr)_minmax(0,1fr)_minmax(0,1fr)_2.5rem] gap-x-2 gap-y-2 items-center",
                    span { class: "text-xs text-mute", "#" }
                    span { class: "text-xs text-mute", "min" }
                    span { class: "text-xs text-mute", "max" }
                    span { class: "text-xs text-mute", "eff %" }
                    span {}

                    {snapshot.iter().enumerate().map(|(index, row)| {
                        let remove_row = move |_| {
                            rows.write().remove(index);
                        };
                        rsx! {
                            Fragment {
                                span {
                                    class: "text-sm text-mute tabular-nums",
                                    "{index + 1}"
                                }
                                NumberInput {
                                    aria_label: format!("Ingredient {} minimum", index + 1),
                                    placeholder: "0",
                                    value: row.min.clone(),
                                    oninput: move |evt: FormEvent| rows.write()[index].min = evt.value(),
                                }
                                NumberInput {
                                    aria_label: format!("Ingredient {} maximum", index + 1),
                                    placeholder: "0",
                                    value: row.max.clone(),
                                    oninput: move |evt: FormEvent| rows.write()[index].max = evt.value(),
                                }
                                NumberInput {
                                    aria_label: format!("Ingredient {} effectiveness", index + 1),
                                    placeholder: "0",
                                    value: row.boost.clone(),
                                    oninput: move |evt: FormEvent| rows.write()[index].boost = evt.value(),
                                }
                                button {
                                    r#type: "button",
                                    aria_label: format!("Remove ingredient {}", index + 1),
                                    disabled: !can_remove,
                                    onclick: remove_row,
                                    class: "w-10 h-10 flex items-center justify-center rounded-lg text-mute \
                                        hover:text-danger hover:bg-danger/10 btn-press \
                                        disabled:opacity-30 disabled:hover:bg-transparent disabled:hover:text-mute \
                                        select-none",
                                    "×"
                                }
                            }
                        }
                    })}
                }

                div {
                    class: "mt-4 flex items-center justify-between gap-3",
                    button {
                        r#type: "button",
                        disabled: !can_add,
                        onclick: move |_| rows.write().push(RowInput::default()),
                        class: "px-3 h-10 rounded-lg border border-dashed border-hairline-strong text-sm \
                            text-body hover:text-accent hover:border-accent/50 btn-press \
                            disabled:opacity-40 disabled:hover:text-body disabled:hover:border-hairline-strong \
                            select-none",
                        "+ add ingredient"
                    }
                    span {
                        class: "text-xs text-ash tabular-nums",
                        "{snapshot.len()}/{MAX_INGREDIENTS}"
                    }
                }
            }

            {match &*outcome.read() {
                CalcOutcome::Empty => rsx! {
                    div {
                        class: "mt-4 border border-dashed border-hairline py-12 text-center text-sm text-mute",
                        "Add at least one ingredient to see roll probabilities."
                    }
                },
                CalcOutcome::Invalid(message) => rsx! {
                    div {
                        class: "mt-4 border border-danger/30 bg-danger/10 px-4 py-3 text-sm text-danger",
                        role: "alert",
                        "{message}"
                    }
                },
                CalcOutcome::Ready(calc) => {
                    let series = calc.series(mode());
                    let peak = series
                        .iter()
                        .map(|&(_, probability)| probability)
                        .fold(0.0_f64, f64::max)
                        .max(f64::MIN_POSITIVE);
                    let total_rows = series.len();
                    let truncated = total_rows > MAX_TABLE_ROWS;
                    let visible = if truncated { &series[..MAX_TABLE_ROWS] } else { &series[..] };
                    rsx! {
                        div {
                            class: "mt-4 border border-hairline bg-surface-card overflow-hidden",
                            div {
                                class: "flex flex-wrap items-center justify-between gap-x-6 gap-y-3 px-4 sm:px-6 py-4 border-b border-hairline",
                                dl {
                                    class: "flex gap-6 text-sm",
                                    div {
                                        dt { class: "text-xs text-mute", "roll range" }
                                        dd {
                                            class: "text-ink font-medium tabular-nums",
                                            "{calc.min_roll()} – {calc.max_roll()}"
                                        }
                                    }
                                    div {
                                        dt { class: "text-xs text-mute", "distinct rolls" }
                                        dd {
                                            class: "text-ink font-medium tabular-nums",
                                            "{calc.roll_pmfs().len()}"
                                        }
                                    }
                                }
                                div {
                                    class: "flex flex-wrap items-center justify-between gap-x-6 gap-y-3",
                                    SegmentedControl {
                                        label: "probability view",
                                        options: vec![
                                            DistributionView::Distribution,
                                            DistributionView::AtLeast,
                                            DistributionView::AtMost,
                                        ],
                                        selected: mode(),
                                        onselect: move |value: DistributionView| mode.set(value),
                                    }
                                }
                            }

                            div {
                                class: "max-h-[26rem] overflow-y-auto",
                                table {
                                    class: "w-full text-sm",
                                    thead {
                                        class: "sticky top-0 bg-surface-card",
                                        tr {
                                            class: "text-left text-xs text-mute border-b border-hairline",
                                            th { class: "font-medium px-4 sm:px-6 py-2.5 w-1/4", "roll" }
                                            th { class: "font-medium px-4 py-2.5", "chance" }
                                            th { class: "font-medium px-4 sm:px-6 py-2.5 text-right w-1/4", "1 in N" }
                                        }
                                    }
                                    tbody {
                                        {visible.iter().map(|&(roll, probability)| {
                                            let width = probability / peak * 100.0;
                                            rsx! {
                                                tr {
                                                    class: "border-b border-hairline last:border-0",
                                                    td {
                                                        class: "px-4 sm:px-6 py-2 text-ink font-medium tabular-nums",
                                                        "{roll}"
                                                    }
                                                    td {
                                                        class: "relative px-4 py-2 tabular-nums text-body",
                                                        div {
                                                            class: "absolute inset-y-1 left-0 rounded-sm bg-accent/15",
                                                            style: "width: {width:.2}%",
                                                        }
                                                        span {
                                                            class: "relative",
                                                            "{fmt::format_chance(probability)}"
                                                        }
                                                    }
                                                    td {
                                                        class: "px-4 sm:px-6 py-2 text-right tabular-nums text-body",
                                                        "{fmt::format_one_in_n(probability)}"
                                                    }
                                                }
                                            }
                                        })}
                                    }
                                }
                            }

                            if truncated {
                                div {
                                    class: "px-4 sm:px-6 py-3 border-t border-hairline text-xs text-mute",
                                    "Showing first {MAX_TABLE_ROWS} of {total_rows} rolls."
                                }
                            }
                        }
                    }
                }
            }}
        }
    }
}
