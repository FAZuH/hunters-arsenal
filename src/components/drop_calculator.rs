use dioxus::prelude::*;

use crate::components::FieldInput;
use crate::components::ResetButton;
use crate::fmt;
use crate::input::CalcOutcome;
use crate::input::parse_optional_i64;
use crate::persist;
use crate::wynn::IngredientDropProbability;
use crate::wynn::parse_base_chance;

#[component]
pub fn DropCalculator() -> Element {
    let mut base_chance = persist::use_stored("ha-drop-base", String::new());
    let mut loot_bonus = persist::use_stored("ha-drop-bonus", String::new());
    let mut loot_quality = persist::use_stored("ha-drop-quality", String::new());

    let outcome = use_memo(move || {
        if base_chance.read().trim().is_empty()
            && loot_bonus.read().trim().is_empty()
            && loot_quality.read().trim().is_empty()
        {
            return CalcOutcome::Empty;
        }
        let base = match parse_base_chance(&base_chance.read()) {
            Ok(base) => base,
            Err(e) => return CalcOutcome::Invalid(format!("base chance: {e}")),
        };
        let bonus = match parse_optional_i64(&loot_bonus.read(), "loot bonus") {
            Ok(bonus) => bonus,
            Err(e) => return CalcOutcome::Invalid(e),
        };
        let quality = match parse_optional_i64(&loot_quality.read(), "loot quality") {
            Ok(quality) => quality,
            Err(e) => return CalcOutcome::Invalid(e),
        };
        CalcOutcome::Ready(IngredientDropProbability::new(base, quality, bonus))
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
                        class: "flex items-center justify-between gap-3 mb-4",
                        span {
                            class: "text-xs text-ash",
                            "values are saved in this browser"
                        }
                        ResetButton {
                            onclick: move |_| {
                                base_chance.set(String::new());
                                loot_bonus.set(String::new());
                                loot_quality.set(String::new());
                            },
                        }
                    }
                    div {
                        class: "grid gap-4 sm:grid-cols-3",
                        FieldInput {
                            id: "base-chance",
                            label: "base chance",
                            placeholder: "1.2%",
                            value: base_chance(),
                            oninput: move |evt: FormEvent| base_chance.set(evt.value()),
                        }
                        FieldInput {
                            id: "loot-bonus",
                            label: "loot bonus %",
                            placeholder: "0",
                            value: loot_bonus(),
                            oninput: move |evt: FormEvent| loot_bonus.set(evt.value()),
                        }
                        FieldInput {
                            id: "loot-quality",
                            label: "loot quality %",
                            placeholder: "0",
                            value: loot_quality(),
                            oninput: move |evt: FormEvent| loot_quality.set(evt.value()),
                        }
                    }

                {match &*outcome.read() {
                    CalcOutcome::Empty => rsx! {
                        div {
                            class: "mt-4 border border-dashed border-hairline py-10 text-center text-sm text-mute",
                            "Enter a base chance to see the boosted drop rate."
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
