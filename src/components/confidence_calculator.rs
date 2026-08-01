use dioxus::prelude::*;
use strum::IntoEnumIterator;

use crate::components::FieldInput;
use crate::components::ResetButton;
use crate::components::SegmentedControl;
use crate::fmt;
use crate::input::CalcOutcome;
use crate::input::parse_optional_i64;
use crate::input::parse_required_u64;
use crate::persist;
use crate::wynn::BaseDropConfidence;
use crate::wynn::BaseDropConfidenceError;
use crate::wynn::ConfidenceLevel;
use crate::wynn::RARITY_BASE_RATES;

fn error_message(error: BaseDropConfidenceError, kills: u64, drops: u64) -> String {
    match error {
        BaseDropConfidenceError::NoKills => {
            if kills == 0 && drops > 0 {
                "kills must be at least 1 to estimate a drop rate".to_string()
            } else {
                error.to_string()
            }
        }
        BaseDropConfidenceError::DropsExceedKills => {
            format!("drops ({drops}) cannot exceed kills ({kills})")
        }
        other => other.to_string(),
    }
}

#[component]
pub fn ConfidenceCalculator() -> Element {
    let mut loot_bonus = persist::use_stored("ha-conf-bonus", String::new());
    let mut loot_quality = persist::use_stored("ha-conf-quality", String::new());
    let mut kills = persist::use_stored("ha-conf-kills", String::new());
    let mut drops = persist::use_stored("ha-conf-drops", String::new());
    let mut level = persist::use_stored("ha-conf-level", ConfidenceLevel::NinetyFive);

    let outcome = use_memo(move || {
        if loot_bonus.read().trim().is_empty()
            && loot_quality.read().trim().is_empty()
            && kills.read().trim().is_empty()
            && drops.read().trim().is_empty()
        {
            return CalcOutcome::Empty;
        }
        let bonus = match parse_optional_i64(&loot_bonus.read(), "loot bonus") {
            Ok(bonus) => bonus,
            Err(e) => return CalcOutcome::Invalid(e),
        };
        let quality = match parse_optional_i64(&loot_quality.read(), "loot quality") {
            Ok(quality) => quality,
            Err(e) => return CalcOutcome::Invalid(e),
        };
        let parsed_kills = match parse_required_u64(&kills.read(), "kills") {
            Ok(kills) => kills,
            Err(e) => return CalcOutcome::Invalid(e),
        };
        let parsed_drops = match parse_optional_i64(&drops.read(), "drops") {
            Ok(drops) => drops,
            Err(e) => return CalcOutcome::Invalid(e),
        };
        let parsed_drops = match u64::try_from(parsed_drops) {
            Ok(drops) => drops,
            Err(_) => return CalcOutcome::Invalid("drops must be a whole number".into()),
        };
        match BaseDropConfidence::new(parsed_kills, parsed_drops, quality, bonus, level()) {
            Ok(calc) => CalcOutcome::Ready(calc),
            Err(e) => CalcOutcome::Invalid(error_message(e, parsed_kills, parsed_drops)),
        }
    });

    rsx! {
        section {
            id: "drop-confidence",
            class: "scroll-mt-20 mt-16",
            h2 {
                class: "text-xl font-bold tracking-tight text-ink",
                "Base drop rate confidence"
            }
            p {
                class: "mt-1 mb-5 text-sm text-body max-w-[65ch] text-pretty",
                "The tool tracks how many mobs you killed and how many dropped. It \
                uses your loot quality and loot bonus to estimate the true base \
                drop rate and its confidence interval. Then it compares the \
                estimate with the estimated rarity tiers."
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
                            loot_bonus.set(String::new());
                            loot_quality.set(String::new());
                            kills.set(String::new());
                            drops.set(String::new());
                            level.set(ConfidenceLevel::NinetyFive);
                        },
                    }
                }
                div {
                    class: "grid gap-4 sm:grid-cols-2 lg:grid-cols-4",
                    FieldInput {
                        id: "ci-loot-bonus",
                        label: "loot bonus %",
                        placeholder: "0",
                        value: loot_bonus(),
                        oninput: move |evt: FormEvent| loot_bonus.set(evt.value()),
                    }
                    FieldInput {
                        id: "ci-loot-quality",
                        label: "loot quality %",
                        placeholder: "0",
                        value: loot_quality(),
                        oninput: move |evt: FormEvent| loot_quality.set(evt.value()),
                    }
                    FieldInput {
                        id: "ci-kills",
                        label: "kills",
                        placeholder: "1000",
                        value: kills(),
                        oninput: move |evt: FormEvent| kills.set(evt.value()),
                    }
                    FieldInput {
                        id: "ci-drops",
                        label: "drops",
                        placeholder: "0",
                        value: drops(),
                        oninput: move |evt: FormEvent| drops.set(evt.value()),
                    }
                }

                div {
                    class: "mt-4 flex flex-wrap items-center justify-between gap-x-6 gap-y-3",
                    SegmentedControl {
                        label: "confidence level",
                        options: ConfidenceLevel::iter().collect(),
                        selected: level(),
                        onselect: move |value: ConfidenceLevel| level.set(value),
                    }
                }
            }

            {match &*outcome.read() {
                CalcOutcome::Empty => rsx! {
                    div {
                        class: "mt-4 border border-dashed border-hairline py-10 text-center text-sm text-mute",
                        "Enter your kills and drops to estimate the base drop rate."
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
                    let estimate = calc.base_estimate();
                    let (base_lo, base_hi) = calc.base_interval();
                    let (boosted_lo, boosted_hi) = calc.boosted_interval();
                    let compatible = calc.compatible_tiers();
                    let closest = calc.closest_tier().tier;
                    rsx! {
                        div {
                            class: "mt-6 flex flex-col gap-5",
                            div {
                                class: "flex flex-wrap items-end gap-x-8 gap-y-2",
                                div {
                                    class: "text-3xl sm:text-4xl font-bold tracking-tight text-accent tabular-nums",
                                    "{fmt::format_chance(estimate)}"
                                }
                                div {
                                    class: "text-sm text-body tabular-nums pb-1",
                                    if estimate > 0.0 {
                                        "1 in {fmt::format_one_in_n(estimate)} mobs"
                                    } else {
                                        "no drops observed"
                                    }
                                }
                            }

                            dl {
                                class: "grid grid-cols-2 sm:grid-cols-4 gap-x-6 gap-y-3 border-t border-hairline pt-4 text-sm",
                                div {
                                    dt { class: "text-xs text-mute", "kills" }
                                    dd { class: "text-ink font-medium tabular-nums", "{calc.kills()}" }
                                }
                                div {
                                    dt { class: "text-xs text-mute", "drops" }
                                    dd { class: "text-ink font-medium tabular-nums", "{calc.drops()}" }
                                }
                                div {
                                    dt { class: "text-xs text-mute", "loot bonus" }
                                    dd { class: "text-ink font-medium tabular-nums", "{calc.loot_bonus()}%" }
                                }
                                div {
                                    dt { class: "text-xs text-mute", "loot quality" }
                                    dd { class: "text-ink font-medium tabular-nums", "{calc.loot_quality()}%" }
                                }
                                div {
                                    dt { class: "text-xs text-mute", "observed boosted" }
                                    dd {
                                        class: "text-ink font-medium tabular-nums",
                                        "{fmt::format_chance(calc.observed_boosted_rate())}"
                                    }
                                }
                                div {
                                    dt { class: "text-xs text-mute", "closest rarity tier" }
                                    dd { class: "text-accent font-medium tabular-nums", "tier {closest}" }
                                }
                            }

                            div {
                                class: "grid gap-4 sm:grid-cols-2",
                                div {
                                    class: "border border-hairline bg-surface-soft px-4 py-3",
                                    div { class: "text-xs text-mute", "base rate ({calc.level()} CI)" }
                                    div {
                                        class: "mt-1 text-lg font-semibold text-ink tabular-nums",
                                        "{fmt::format_chance_range(base_lo, base_hi)}"
                                    }
                                }
                                div {
                                    class: "border border-hairline bg-surface-soft px-4 py-3",
                                    div { class: "text-xs text-mute", "boosted rate ({calc.level()} CI)" }
                                    div {
                                        class: "mt-1 text-lg font-semibold text-ink tabular-nums",
                                        "{fmt::format_chance_range(boosted_lo, boosted_hi)}"
                                    }
                                }
                            }

                            div {
                                class: "border border-hairline bg-surface-card overflow-hidden",
                                div {
                                    class: "px-4 sm:px-6 py-3 border-b border-hairline text-xs text-mute",
                                    "Estimated rarity tiers: which base rate matches?"
                                }
                                table {
                                    class: "w-full text-sm",
                                    thead {
                                        class: "bg-surface-card",
                                        tr {
                                            class: "text-left text-xs text-mute border-b border-hairline",
                                            th { class: "font-medium px-4 sm:px-6 py-2.5", "rarity" }
                                            th { class: "font-medium px-4 py-2.5", "base chance" }
                                            th { class: "font-medium px-4 py-2.5", "1 in N" }
                                            th { class: "font-medium px-4 sm:px-6 py-2.5 text-right", "in interval" }
                                        }
                                    }
                                    tbody {
                                        {RARITY_BASE_RATES.iter().map(|rate| {
                                            let in_interval = compatible
                                                .iter()
                                                .any(|compatible| compatible.tier == rate.tier);
                                            let is_closest = rate.tier == closest;
                                            rsx! {
                                                tr {
                                                    class: if is_closest {
                                                        "border-b border-hairline last:border-0 bg-accent/10"
                                                    } else {
                                                        "border-b border-hairline last:border-0"
                                                    },
                                                    td {
                                                        class: "px-4 sm:px-6 py-2 text-ink font-medium tabular-nums",
                                                        "{rate.tier}"
                                                    }
                                                    td {
                                                        class: "px-4 py-2 tabular-nums text-body",
                                                        "{fmt::format_chance(rate.base_probability)}"
                                                    }
                                                    td {
                                                        class: "px-4 py-2 tabular-nums text-body",
                                                        "{fmt::format_one_in_n(rate.base_probability)}"
                                                    }
                                                    td {
                                                        class: "px-4 sm:px-6 py-2 text-right tabular-nums",
                                                        if in_interval {
                                                            span { class: "text-accent font-medium", "yes" }
                                                        } else {
                                                            span { class: "text-mute", "no" }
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
