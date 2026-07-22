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
    let no_results = !q.is_empty() && !show_crafting && !show_drop;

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
