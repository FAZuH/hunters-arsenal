use dioxus::prelude::*;

use crate::fmt;
use crate::input::parse_optional_i64;
use crate::input::parse_required_u64;
use crate::wynn::IngredientDropProbability;
use crate::wynn::KillCounter;
use crate::wynn::parse_base_chance;

const CONFIDENCE_TARGETS: [(f64, &str); 5] = [
    (0.5, "50%"),
    (0.75, "75%"),
    (0.9, "90%"),
    (0.95, "95%"),
    (0.99, "99%"),
];

#[derive(PartialEq)]
enum KillCounterOutcome {
    Empty,
    Invalid(String),
    Ready { probability: f64, kills: u64 },
}

#[component]
pub fn KillCounterCalculator() -> Element {
    let mut base_chance = use_signal(String::new);
    let mut loot_bonus = use_signal(String::new);
    let mut loot_quality = use_signal(String::new);
    let mut kills = use_signal(String::new);

    let outcome = use_memo(move || {
        if base_chance.read().trim().is_empty()
            && loot_bonus.read().trim().is_empty()
            && loot_quality.read().trim().is_empty()
            && kills.read().trim().is_empty()
        {
            return KillCounterOutcome::Empty;
        }
        let base = match parse_base_chance(&base_chance.read()) {
            Ok(base) => base,
            Err(e) => return KillCounterOutcome::Invalid(format!("base chance: {e}")),
        };
        let bonus = match parse_optional_i64(&loot_bonus.read(), "loot bonus") {
            Ok(bonus) => bonus,
            Err(e) => return KillCounterOutcome::Invalid(e),
        };
        let quality = match parse_optional_i64(&loot_quality.read(), "loot quality") {
            Ok(quality) => quality,
            Err(e) => return KillCounterOutcome::Invalid(e),
        };
        let parsed_kills = match parse_required_u64(&kills.read(), "kills") {
            Ok(kills) => kills,
            Err(e) => return KillCounterOutcome::Invalid(e),
        };
        if parsed_kills == 0 {
            return KillCounterOutcome::Invalid("kills must be at least 1".into());
        }
        let boosted = IngredientDropProbability::new(base, quality, bonus).boosted_probability();
        KillCounterOutcome::Ready {
            probability: boosted.min(1.0),
            kills: parsed_kills,
        }
    });

    rsx! {
        section {
            id: "kill-counter",
            class: "scroll-mt-20 mt-16",
            h2 {
                class: "text-xl font-bold tracking-tight text-ink",
                "Kill counter & dry streak"
            }
            p {
                class: "mt-1 mb-5 text-sm text-body max-w-[65ch] text-pretty",
                "Enter the base chance, loot bonus, loot quality, and kill count. \
                The tool shows the chance of a drop by that kill count. It also \
                shows the average dry streak and the kills needed for a chosen \
                level of confidence."
            }

            div {
                class: "border border-hairline bg-surface-card p-4 sm:p-6",
                div {
                    class: "grid gap-4 sm:grid-cols-2 lg:grid-cols-4",
                    FieldInput {
                        id: "kc-base-chance",
                        label: "base chance",
                        placeholder: "1.2%",
                        value: base_chance(),
                        oninput: move |evt: FormEvent| base_chance.set(evt.value()),
                    }
                    FieldInput {
                        id: "kc-loot-bonus",
                        label: "loot bonus %",
                        placeholder: "0",
                        value: loot_bonus(),
                        oninput: move |evt: FormEvent| loot_bonus.set(evt.value()),
                    }
                    FieldInput {
                        id: "kc-loot-quality",
                        label: "loot quality %",
                        placeholder: "0",
                        value: loot_quality(),
                        oninput: move |evt: FormEvent| loot_quality.set(evt.value()),
                    }
                    FieldInput {
                        id: "kc-kills",
                        label: "kills",
                        placeholder: "1000",
                        value: kills(),
                        oninput: move |evt: FormEvent| kills.set(evt.value()),
                    }
                }
            }

            {match &*outcome.read() {
                KillCounterOutcome::Empty => rsx! {
                    div {
                        class: "mt-4 border border-dashed border-hairline py-10 text-center text-sm text-mute",
                        "Enter a base chance and kill count to see the drop chance and dry streak."
                    }
                },
                KillCounterOutcome::Invalid(message) => rsx! {
                    div {
                        class: "mt-4 border border-danger/30 bg-danger/10 px-4 py-3 text-sm text-danger",
                        role: "alert",
                        "{message}"
                    }
                },
                KillCounterOutcome::Ready { probability, kills } => {
                    let probability = *probability;
                    let kills = *kills;
                    let counter = KillCounter::new(probability);
                    let drop_by = counter.probability_of_drop_by(kills);
                    let dry = counter.probability_of_dry_streak(kills);
                    let expected = counter.expected_kills();
                    let median = counter.median_kills();
                    rsx! {
                        div {
                            class: "mt-6 flex flex-col gap-5",
                            div {
                                class: "flex flex-wrap items-end gap-x-8 gap-y-2",
                                div {
                                    class: "text-3xl sm:text-4xl font-bold tracking-tight text-accent tabular-nums",
                                    "{fmt::format_chance(drop_by)}"
                                }
                                div {
                                    class: "text-sm text-body tabular-nums pb-1",
                                    "chance of at least one drop in {fmt::format_integer(kills)} kills"
                                }
                            }

                            dl {
                                class: "grid grid-cols-2 sm:grid-cols-4 gap-x-6 gap-y-3 border-t border-hairline pt-4 text-sm",
                                div {
                                    dt { class: "text-xs text-mute", "per-kill drop rate" }
                                    dd { class: "text-ink font-medium tabular-nums", "{fmt::format_chance(probability)}" }
                                }
                                div {
                                    dt { class: "text-xs text-mute", "still dry after {fmt::format_integer(kills)} kills" }
                                    dd { class: "text-ink font-medium tabular-nums", "{fmt::format_chance(dry)}" }
                                }
                                div {
                                    dt { class: "text-xs text-mute", "expected kills per drop" }
                                    dd {
                                        class: "text-ink font-medium tabular-nums",
                                        if expected.is_finite() {
                                            "{fmt::format_integer(expected.ceil() as u64)}"
                                        } else {
                                            "∞"
                                        }
                                    }
                                }
                                div {
                                    dt { class: "text-xs text-mute", "median kills per drop" }
                                    dd {
                                        class: "text-ink font-medium tabular-nums",
                                        if median.is_finite() {
                                            "{fmt::format_integer(median.ceil() as u64)}"
                                        } else {
                                            "∞"
                                        }
                                    }
                                }
                            }

                            div {
                                class: "border border-hairline bg-surface-card overflow-hidden",
                                div {
                                    class: "px-4 sm:px-6 py-3 border-b border-hairline text-xs text-mute",
                                    "Kills needed for a chosen level of confidence"
                                }
                                table {
                                    class: "w-full text-sm",
                                    thead {
                                        class: "bg-surface-card",
                                        tr {
                                            class: "text-left text-xs text-mute border-b border-hairline",
                                            th { class: "font-medium px-4 sm:px-6 py-2.5", "confidence" }
                                            th { class: "font-medium px-4 sm:px-6 py-2.5 text-right", "kills needed" }
                                        }
                                    }
                                    tbody {
                                        {CONFIDENCE_TARGETS.iter().map(|&(target, label)| {
                                            let needed = counter.kills_for_confidence(target);
                                            rsx! {
                                                tr {
                                                    class: "border-b border-hairline last:border-0",
                                                    td {
                                                        class: "px-4 sm:px-6 py-2 text-ink font-medium tabular-nums",
                                                        "{label}"
                                                    }
                                                    td {
                                                        class: "px-4 sm:px-6 py-2 text-right tabular-nums text-body",
                                                        if needed.is_finite() {
                                                            "{fmt::format_integer(needed.ceil() as u64)}"
                                                        } else {
                                                            "∞"
                                                        }
                                                    }
                                                }
                                            }
                                        })}
                                    }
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
