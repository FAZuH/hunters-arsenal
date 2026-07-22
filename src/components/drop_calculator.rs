use dioxus::prelude::*;

use crate::fmt;
use crate::wynn::IngredientDropProbability;
use crate::wynn::parse_base_chance;

#[derive(PartialEq)]
enum DropOutcome {
    Empty,
    Invalid(String),
    Ready(IngredientDropProbability),
}

/// Parses an optional integer field: empty means zero, anything else must be
/// a whole number.
fn parse_optional_i64(value: &str, name: &str) -> Result<i64, String> {
    let value = value.trim();
    if value.is_empty() {
        return Ok(0);
    }
    value
        .parse::<i64>()
        .map_err(|_| format!("{name} must be a whole number"))
}

#[component]
pub fn DropCalculator() -> Element {
    let mut base_chance = use_signal(String::new);
    let mut loot_bonus = use_signal(String::new);
    let mut loot_quality = use_signal(String::new);

    let outcome = use_memo(move || {
        if base_chance.read().trim().is_empty()
            && loot_bonus.read().trim().is_empty()
            && loot_quality.read().trim().is_empty()
        {
            return DropOutcome::Empty;
        }
        let base = match parse_base_chance(&base_chance.read()) {
            Ok(base) => base,
            Err(e) => return DropOutcome::Invalid(format!("base chance: {e}")),
        };
        let bonus = match parse_optional_i64(&loot_bonus.read(), "loot bonus") {
            Ok(bonus) => bonus,
            Err(e) => return DropOutcome::Invalid(e),
        };
        let quality = match parse_optional_i64(&loot_quality.read(), "loot quality") {
            Ok(quality) => quality,
            Err(e) => return DropOutcome::Invalid(e),
        };
        DropOutcome::Ready(IngredientDropProbability::new(base, quality, bonus))
    });

    rsx! {
        section {
            id: "drop-chance",
            class: "scroll-mt-20 mt-16",
            h2 {
                class: "text-xl font-bold tracking-tight text-ink",
                "Ingredient drop chance"
            }
            p {
                class: "mt-1 mb-5 text-sm text-body max-w-[65ch] text-pretty",
                "Enter an ingredient's base drop chance. Add your loot bonus and loot quality \
                to see the boosted rate."
            }

            div {
                class: "border border-hairline bg-surface-card p-4 sm:p-6",
                div {
                    class: "grid gap-4 sm:grid-cols-3",
                    div {
                        class: "flex flex-col gap-2",
                        label {
                            r#for: "base-chance",
                            class: "text-xs text-mute",
                            "base chance"
                        }
                        input {
                            id: "base-chance",
                            r#type: "text",
                            placeholder: "1.2%",
                            value: base_chance(),
                            oninput: move |evt: FormEvent| base_chance.set(evt.value()),
                            class: "w-full h-10 px-3 rounded-lg bg-surface-soft border border-hairline text-ink \
                                placeholder:text-ash text-base sm:text-sm tabular-nums \
                                focus:outline-none focus:border-accent/60 transition-colors",
                        }
                    }
                    div {
                        class: "flex flex-col gap-2",
                        label {
                            r#for: "loot-bonus",
                            class: "text-xs text-mute",
                            "loot bonus %"
                        }
                        input {
                            id: "loot-bonus",
                            r#type: "text",
                            placeholder: "0",
                            value: loot_bonus(),
                            oninput: move |evt: FormEvent| loot_bonus.set(evt.value()),
                            class: "w-full h-10 px-3 rounded-lg bg-surface-soft border border-hairline text-ink \
                                placeholder:text-ash text-base sm:text-sm tabular-nums \
                                focus:outline-none focus:border-accent/60 transition-colors",
                        }
                    }
                    div {
                        class: "flex flex-col gap-2",
                        label {
                            r#for: "loot-quality",
                            class: "text-xs text-mute",
                            "loot quality %"
                        }
                        input {
                            id: "loot-quality",
                            r#type: "text",
                            placeholder: "0",
                            value: loot_quality(),
                            oninput: move |evt: FormEvent| loot_quality.set(evt.value()),
                            class: "w-full h-10 px-3 rounded-lg bg-surface-soft border border-hairline text-ink \
                                placeholder:text-ash text-base sm:text-sm tabular-nums \
                                focus:outline-none focus:border-accent/60 transition-colors",
                        }
                    }
                }

                {match &*outcome.read() {
                    DropOutcome::Empty => rsx! {
                        div {
                            class: "mt-4 border border-dashed border-hairline py-10 text-center text-sm text-mute",
                            "Enter a base chance to see the boosted drop rate."
                        }
                    },
                    DropOutcome::Invalid(message) => rsx! {
                        div {
                            class: "mt-4 border border-danger/30 bg-danger/10 px-4 py-3 text-sm text-danger",
                            role: "alert",
                            "{message}"
                        }
                    },
                    DropOutcome::Ready(calc) => {
                        let boosted = calc.boosted_probability();
                        let boost_prefix = if calc.loot_boost() >= 0 { "+" } else { "" };
                        rsx! {
                            div {
                                class: "mt-6 flex flex-col gap-5",
                                div {
                                    class: "flex flex-wrap items-end gap-x-8 gap-y-2",
                                    div {
                                        class: "text-3xl sm:text-4xl font-bold tracking-tight text-accent tabular-nums",
                                        "{fmt::format_chance(boosted)}"
                                    }
                                    div {
                                        class: "text-sm text-body tabular-nums pb-1",
                                        if boosted > 0.0 {
                                            "1 in {fmt::format_one_in_n(boosted)} mobs"
                                        } else {
                                            "no drops"
                                        }
                                    }
                                }
                                dl {
                                    class: "grid grid-cols-2 sm:grid-cols-4 gap-x-6 gap-y-3 border-t border-hairline pt-4 text-sm",
                                    div {
                                        dt { class: "text-xs text-mute", "base chance" }
                                        dd {
                                            class: "text-ink font-medium tabular-nums",
                                            "{fmt::format_chance(calc.base_probability())}"
                                        }
                                    }
                                    div {
                                        dt { class: "text-xs text-mute", "loot bonus" }
                                        dd {
                                            class: "text-ink font-medium tabular-nums",
                                            "{calc.loot_bonus()}%"
                                        }
                                    }
                                    div {
                                        dt { class: "text-xs text-mute", "loot quality" }
                                        dd {
                                            class: "text-ink font-medium tabular-nums",
                                            "{calc.loot_quality()}%"
                                        }
                                    }
                                    div {
                                        dt { class: "text-xs text-mute", "loot boost" }
                                        dd {
                                            class: "text-accent font-medium tabular-nums",
                                            "{boost_prefix}{calc.loot_boost()}%"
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
}
