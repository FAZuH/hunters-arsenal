use dioxus::prelude::*;

use crate::fmt;
use crate::wynn::CraftedRollProbability;
use crate::wynn::IngredientField;

const MAX_INGREDIENTS: usize = 6;
const MAX_TABLE_ROWS: usize = 500;

#[derive(Clone, Default)]
struct RowInput {
    min: String,
    max: String,
    boost: String,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Distribution,
    AtLeast,
    AtMost,
}

impl Mode {
    fn label(self) -> &'static str {
        match self {
            Self::Distribution => "Distribution",
            Self::AtLeast => "At least",
            Self::AtMost => "At most",
        }
    }
}

#[derive(PartialEq)]
enum CraftOutcome {
    Empty,
    Invalid(String),
    Ready(CraftedRollProbability),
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
    let mut rows = use_signal(|| {
        vec![
            RowInput::default(),
            RowInput::default(),
            RowInput::default(),
        ]
    });
    let mut mode = use_signal(|| Mode::Distribution);

    let outcome = use_memo(move || {
        let mut fields = Vec::new();
        for (index, row) in rows.read().iter().enumerate() {
            match parse_row(index, row) {
                Ok(Some(field)) => fields.push(field),
                Ok(None) => {}
                Err(message) => return CraftOutcome::Invalid(message),
            }
        }
        if fields.is_empty() {
            return CraftOutcome::Empty;
        }
        CraftOutcome::Ready(CraftedRollProbability::new(&fields))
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
                CraftOutcome::Empty => rsx! {
                    div {
                        class: "mt-4 border border-dashed border-hairline py-12 text-center text-sm text-mute",
                        "Add at least one ingredient to see roll probabilities."
                    }
                },
                CraftOutcome::Invalid(message) => rsx! {
                    div {
                        class: "mt-4 border border-danger/30 bg-danger/10 px-4 py-3 text-sm text-danger",
                        role: "alert",
                        "{message}"
                    }
                },
                CraftOutcome::Ready(calc) => {
                    let series = match mode() {
                        Mode::Distribution => calc.roll_pmfs().to_vec(),
                        Mode::AtLeast => calc.at_least(),
                        Mode::AtMost => calc.at_most(),
                    };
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
                                    class: "flex rounded-[10px] bg-surface-soft p-1",
                                    role: "group",
                                    aria_label: "Probability view",
                                    {[Mode::Distribution, Mode::AtLeast, Mode::AtMost]
                                        .iter()
                                        .map(|option| {
                                            let option = *option;
                                            let active = mode() == option;
                                            rsx! {
                                                button {
                                                    r#type: "button",
                                                    aria_pressed: active,
                                                    onclick: move |_| mode.set(option),
                                                    class: if active {
                                                        "px-3 h-8 rounded-md text-xs font-medium bg-accent text-canvas \
                                                        btn-press select-none"
                                                    } else {
                                                        "px-3 h-8 rounded-md text-xs font-medium text-mute hover:text-ink \
                                                        btn-press select-none"
                                                    },
                                                    "{option.label()}"
                                                }
                                            }
                                        })}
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

#[component]
fn NumberInput(
    aria_label: String,
    placeholder: &'static str,
    value: String,
    oninput: EventHandler<FormEvent>,
) -> Element {
    rsx! {
        input {
            r#type: "text",
            aria_label: aria_label,
            placeholder: placeholder,
            value: value,
            oninput: oninput,
            class: "w-full min-w-0 h-10 px-3 rounded-lg bg-surface-soft border border-hairline text-ink \
                placeholder:text-ash text-base sm:text-sm tabular-nums \
                focus:outline-none focus:border-accent/60 transition-colors",
        }
    }
}
