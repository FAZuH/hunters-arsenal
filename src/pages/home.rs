use dioxus::prelude::*;
use dioxus_router::components::Link;

use crate::route::Route;
use crate::state::AppState;

#[component]
pub fn Home() -> Element {
    let app_state = use_context::<AppState>();
    let q = (app_state.search_query)().to_lowercase();
    let show_crafting = q.is_empty() || q.contains("craft");
    let show_drop = q.is_empty() || q.contains("drop") || q.contains("chance");
    let show_confidence = q.is_empty()
        || q.contains("confidence")
        || q.contains("interval")
        || q.contains("estimate")
        || q.contains("rarity")
        || q.contains("drop");
    let show_distribution = q.is_empty()
        || q.contains("poisson")
        || q.contains("distribution")
        || q.contains("binomial")
        || q.contains("drop")
        || q.contains("expected");
    let show_kill_counter = q.is_empty()
        || q.contains("kill")
        || q.contains("dry")
        || q.contains("streak")
        || q.contains("farm")
        || q.contains("drop")
        || q.contains("geometric");
    let no_results = !q.is_empty()
        && !show_crafting
        && !show_drop
        && !show_confidence
        && !show_distribution
        && !show_kill_counter;

    rsx! {
        section {
            class: "pt-6",
            h2 {
                class: "text-lg font-bold tracking-tight text-ink",
                "All the tools"
            }
            div {
                class: "mt-4 grid gap-4 sm:grid-cols-2",
                if show_crafting {
                    Link {
                        to: Route::Crafting {},
                        class: "block border border-hairline bg-surface-card px-5 py-6 \
                            hover:border-accent/50 transition-colors",
                        h3 {
                            class: "text-sm font-semibold text-ink",
                            "[>] Crafted roll probability"
                        }
                        p {
                            class: "mt-2 text-xs text-mute",
                            "See what stat roll your ingredients give you."
                        }
                    }
                }
                if show_drop {
                    Link {
                        to: Route::DropChance {},
                        class: "block border border-hairline bg-surface-card px-5 py-6 \
                            hover:border-accent/50 transition-colors",
                        h3 {
                            class: "text-sm font-semibold text-ink",
                            "[>] Ingredient drop chance"
                        }
                        p {
                            class: "mt-2 text-xs text-mute",
                            "Find out how loot bonus and loot quality change your drop rates."
                        }
                    }
                }
                if show_confidence {
                    Link {
                        to: Route::Confidence {},
                        class: "block border border-hairline bg-surface-card px-5 py-6 \
                            hover:border-accent/50 transition-colors",
                        h3 {
                            class: "text-sm font-semibold text-ink",
                            "[>] Base drop rate confidence"
                        }
                        p {
                            class: "mt-2 text-xs text-mute",
                            "Estimate the true base drop rate from your kills and drops."
                        }
                    }
                }
                if show_distribution {
                    Link {
                        to: Route::DropDistribution {},
                        class: "block border border-hairline bg-surface-card px-5 py-6 \
                            hover:border-accent/50 transition-colors",
                        h3 {
                            class: "text-sm font-semibold text-ink",
                            "[>] Drop count distribution"
                        }
                        p {
                            class: "mt-2 text-xs text-mute",
                            "See how many drops to expect over a kill session."
                        }
                    }
                }
                if show_kill_counter {
                    Link {
                        to: Route::KillCounter {},
                        class: "block border border-hairline bg-surface-card px-5 py-6 \
                            hover:border-accent/50 transition-colors",
                        h3 {
                            class: "text-sm font-semibold text-ink",
                            "[>] Kill counter & dry streak"
                        }
                        p {
                            class: "mt-2 text-xs text-mute",
                            "See the chance of a drop by N kills and the kills needed for X% confidence."
                        }
                    }
                }
                if no_results {
                    div {
                        class: "sm:col-span-2 text-center text-sm text-mute py-12",
                        "No tools match \"{q}\""
                    }
                }
            }
        }
    }
}
