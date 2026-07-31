use dioxus::prelude::*;

use crate::fmt;
use crate::input::parse_optional_i64;
use crate::input::parse_required_u64;
use crate::wynn::DropCountBinomial;
use crate::wynn::DropCountPoisson;
use crate::wynn::IngredientDropProbability;
use crate::wynn::parse_base_chance;

const MAX_TABLE_ROWS: usize = 500;

#[derive(PartialEq)]
enum DropCountOutcome {
    Empty,
    Invalid(String),
    Ready { probability: f64, kills: u64 },
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Method {
    Poisson,
    Binomial,
}

impl Method {
    fn label(self) -> &'static str {
        match self {
            Self::Poisson => "Poisson",
            Self::Binomial => "Exact binomial",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum View {
    Distribution,
    AtLeast,
    AtMost,
}

impl View {
    fn label(self) -> &'static str {
        match self {
            Self::Distribution => "Distribution",
            Self::AtLeast => "At least",
            Self::AtMost => "At most",
        }
    }

    fn chance_header(self) -> &'static str {
        match self {
            Self::Distribution => "P(exactly k)",
            Self::AtLeast => "P(≥ k)",
            Self::AtMost => "P(≤ k)",
        }
    }
}

#[component]
pub fn PoissonCalculator() -> Element {
    let mut base_chance = use_signal(String::new);
    let mut loot_bonus = use_signal(String::new);
    let mut loot_quality = use_signal(String::new);
    let mut kills = use_signal(String::new);
    let mut method = use_signal(|| Method::Poisson);
    let mut view = use_signal(|| View::Distribution);

    let outcome = use_memo(move || {
        if base_chance.read().trim().is_empty()
            && loot_bonus.read().trim().is_empty()
            && loot_quality.read().trim().is_empty()
            && kills.read().trim().is_empty()
        {
            return DropCountOutcome::Empty;
        }
        let base = match parse_base_chance(&base_chance.read()) {
            Ok(base) => base,
            Err(e) => return DropCountOutcome::Invalid(format!("base chance: {e}")),
        };
        let bonus = match parse_optional_i64(&loot_bonus.read(), "loot bonus") {
            Ok(bonus) => bonus,
            Err(e) => return DropCountOutcome::Invalid(e),
        };
        let quality = match parse_optional_i64(&loot_quality.read(), "loot quality") {
            Ok(quality) => quality,
            Err(e) => return DropCountOutcome::Invalid(e),
        };
        let parsed_kills = match parse_required_u64(&kills.read(), "kills") {
            Ok(kills) => kills,
            Err(e) => return DropCountOutcome::Invalid(e),
        };
        if parsed_kills == 0 {
            return DropCountOutcome::Invalid("kills must be at least 1".into());
        }
        let boosted = IngredientDropProbability::new(base, quality, bonus).boosted_probability();
        DropCountOutcome::Ready {
            probability: boosted.min(1.0),
            kills: parsed_kills,
        }
    });

    rsx! {
        section {
            id: "drop-distribution",
            class: "scroll-mt-20 mt-16",
            h2 {
                class: "text-xl font-bold tracking-tight text-ink",
                "Drop count distribution"
            }
            p {
                class: "mt-1 mb-5 text-sm text-body max-w-[65ch] text-pretty",
                "See how many drops to expect over a kill session. The tool treats \
                the boosted drop rate as a Poisson process. You can switch to the \
                exact binomial for small samples."
            }

            div {
                class: "border border-hairline bg-surface-card p-4 sm:p-6",
                div {
                    class: "grid gap-4 sm:grid-cols-2 lg:grid-cols-4",
                    FieldInput {
                        id: "poisson-base-chance",
                        label: "base chance",
                        placeholder: "1.2%",
                        value: base_chance(),
                        oninput: move |evt: FormEvent| base_chance.set(evt.value()),
                    }
                    FieldInput {
                        id: "poisson-loot-bonus",
                        label: "loot bonus %",
                        placeholder: "0",
                        value: loot_bonus(),
                        oninput: move |evt: FormEvent| loot_bonus.set(evt.value()),
                    }
                    FieldInput {
                        id: "poisson-loot-quality",
                        label: "loot quality %",
                        placeholder: "0",
                        value: loot_quality(),
                        oninput: move |evt: FormEvent| loot_quality.set(evt.value()),
                    }
                    FieldInput {
                        id: "poisson-kills",
                        label: "kills",
                        placeholder: "1000",
                        value: kills(),
                        oninput: move |evt: FormEvent| kills.set(evt.value()),
                    }
                }
            }

            {match &*outcome.read() {
                DropCountOutcome::Empty => rsx! {
                    div {
                        class: "mt-4 border border-dashed border-hairline py-10 text-center text-sm text-mute",
                        "Enter a base chance and kill count to see the drop distribution."
                    }
                },
                DropCountOutcome::Invalid(message) => rsx! {
                    div {
                        class: "mt-4 border border-danger/30 bg-danger/10 px-4 py-3 text-sm text-danger",
                        role: "alert",
                        "{message}"
                    }
                },
                DropCountOutcome::Ready { probability, kills } => {
                    let probability = *probability;
                    let kills = *kills;
                    let poisson = DropCountPoisson::new(probability, kills);
                    rsx! {
                        div {
                            class: "mt-6 flex flex-col gap-5",
                            div {
                                class: "grid grid-cols-2 sm:grid-cols-4 gap-3",
                                StatCard {
                                    label: "expected drops",
                                    value: fmt::format_count(poisson.expected()),
                                }
                                StatCard {
                                    label: "dry streak",
                                    value: fmt::format_chance(poisson.probability_of_none()),
                                }
                                StatCard {
                                    label: "at least one drop",
                                    value: fmt::format_chance(poisson.probability_of_at_least_one()),
                                }
                                StatCard {
                                    label: "chance as odds",
                                    value: fmt::format_one_in_n(poisson.probability_of_at_least_one()),
                                }
                            }

                            div {
                                class: "border border-hairline bg-surface-card overflow-hidden",
                                div {
                                    class: "flex flex-wrap items-center justify-between gap-x-6 gap-y-3 px-4 sm:px-6 py-4 border-b border-hairline",
                                    dl {
                                        class: "flex gap-6 text-sm",
                                        div {
                                            dt { class: "text-xs text-mute", "per-kill drop rate" }
                                            dd {
                                                class: "text-ink font-medium tabular-nums",
                                                "{fmt::format_chance(probability)}"
                                            }
                                        }
                                        div {
                                            dt { class: "text-xs text-mute", "kill count" }
                                            dd { class: "text-ink font-medium tabular-nums", "{kills}" }
                                        }
                                    }
                                    div {
                                        class: "flex flex-wrap gap-2",
                                        SegmentedControl {
                                            label: "Method",
                                            options: vec![Method::Poisson, Method::Binomial],
                                            selected: method(),
                                            onselect: move |value: Method| method.set(value),
                                        }
                                        SegmentedControl {
                                            label: "View",
                                            options: vec![
                                                View::Distribution,
                                                View::AtLeast,
                                                View::AtMost,
                                            ],
                                            selected: view(),
                                            onselect: move |value: View| view.set(value),
                                        }
                                    }
                                }

                                DistributionTable {
                                    probability: probability,
                                    kills: kills,
                                    method: method,
                                    view: view,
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
fn DistributionTable(
    probability: f64,
    kills: u64,
    method: Signal<Method>,
    view: Signal<View>,
) -> Element {
    let rows: Vec<(u64, f64)> = match method() {
        Method::Poisson => {
            let dist = DropCountPoisson::new(probability, kills);
            dist.row_range().map(|k| (k, dist.pmf(k))).collect()
        }
        Method::Binomial => {
            let dist = DropCountBinomial::new(probability, kills);
            dist.row_range().map(|k| (k, dist.pmf(k))).collect()
        }
    };

    let series: Vec<(u64, f64)> = match view() {
        View::Distribution => rows.clone(),
        View::AtLeast => {
            let mut cumulative = 1.0;
            rows.iter()
                .map(|&(k, p)| {
                    let entry = (k, cumulative);
                    cumulative -= p;
                    entry
                })
                .collect()
        }
        View::AtMost => {
            let mut cumulative = 0.0;
            rows.iter()
                .map(|&(k, p)| {
                    cumulative += p;
                    (k, cumulative)
                })
                .collect()
        }
    };

    let peak = series
        .iter()
        .map(|&(_, p)| p)
        .fold(0.0_f64, f64::max)
        .max(f64::MIN_POSITIVE);
    let total_rows = series.len();
    let truncated = total_rows > MAX_TABLE_ROWS;
    let visible = if truncated {
        &series[..MAX_TABLE_ROWS]
    } else {
        &series[..]
    };

    rsx! {
        div {
            class: "max-h-[26rem] overflow-y-auto",
            table {
                class: "w-full text-sm",
                thead {
                    class: "sticky top-0 bg-surface-card",
                    tr {
                        class: "text-left text-xs text-mute border-b border-hairline",
                        th { class: "font-medium px-4 sm:px-6 py-2.5 w-1/4", "drops" }
                        th { class: "font-medium px-4 py-2.5", "{view().chance_header()}" }
                        th { class: "font-medium px-4 sm:px-6 py-2.5 text-right w-1/4", "1 in N" }
                    }
                }
                tbody {
                    {visible.iter().map(|&(drops, probability)| {
                        let width = probability / peak * 100.0;
                        rsx! {
                            tr {
                                class: "border-b border-hairline last:border-0",
                                td {
                                    class: "px-4 sm:px-6 py-2 text-ink font-medium tabular-nums",
                                    "{drops}"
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
                "Showing first {MAX_TABLE_ROWS} of {total_rows} drop counts."
            }
        }
    }
}

#[component]
fn SegmentedControl<T>(
    label: String,
    options: Vec<T>,
    selected: T,
    onselect: EventHandler<T>,
) -> Element
where
    T: PartialEq + Copy + ToLabel + 'static,
{
    rsx! {
        div {
            class: "flex flex-col gap-1",
            span { class: "text-xs text-mute", "{label}" }
            div {
                class: "flex rounded-[10px] bg-surface-soft p-1",
                role: "group",
                aria_label: "{label}",
                {options.iter().map(|option| {
                    let option = *option;
                    let active = selected == option;
                    let label = option.to_label();
                    rsx! {
                        button {
                            r#type: "button",
                            aria_pressed: active,
                            onclick: move |_| onselect.call(option),
                            class: if active {
                                "px-3 h-8 rounded-md text-xs font-medium bg-accent text-canvas \
                                btn-press select-none"
                            } else {
                                "px-3 h-8 rounded-md text-xs font-medium text-mute hover:text-ink \
                                btn-press select-none"
                            },
                            "{label}"
                        }
                    }
                })}
            }
        }
    }
}

trait ToLabel {
    fn to_label(self) -> &'static str;
}

impl ToLabel for Method {
    fn to_label(self) -> &'static str {
        self.label()
    }
}

impl ToLabel for View {
    fn to_label(self) -> &'static str {
        self.label()
    }
}

#[component]
fn StatCard(label: String, value: String) -> Element {
    rsx! {
        div {
            class: "border border-hairline bg-surface-card px-4 py-3",
            div { class: "text-xs text-mute", "{label}" }
            div { class: "mt-1 text-lg font-semibold text-ink tabular-nums", "{value}" }
        }
    }
}

#[component]
fn FieldInput(
    id: String,
    label: String,
    placeholder: &'static str,
    value: String,
    oninput: EventHandler<FormEvent>,
) -> Element {
    rsx! {
        div {
            class: "flex flex-col gap-2",
            label {
                r#for: "{id}",
                class: "text-xs text-mute",
                "{label}"
            }
            input {
                id: "{id}",
                r#type: "text",
                placeholder: placeholder,
                value: value,
                oninput: oninput,
                class: "w-full h-10 px-3 rounded-lg bg-surface-soft border border-hairline text-ink \
                    placeholder:text-ash text-base sm:text-sm tabular-nums \
                    focus:outline-none focus:border-accent/60 transition-colors",
            }
        }
    }
}
