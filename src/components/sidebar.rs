use dioxus::prelude::*;
use dioxus_router::components::Link;
use dioxus_router::hooks::use_route;

use crate::route::Route;
use crate::state::AppState;

#[component]
pub fn Sidebar() -> Element {
    let app_state = use_context::<AppState>();
    let mut sidebar_open = app_state.sidebar_open;
    let version = concat!("v", env!("CARGO_PKG_VERSION"));

    rsx! {
        if sidebar_open() {
            div {
                class: "fixed inset-0 z-40 bg-black/50 md:hidden",
                onclick: move |_| sidebar_open.set(false),
            }
        }
        aside {
            class: "fixed top-0 left-0 z-50 h-full w-56 bg-canvas border-r border-hairline \
                flex flex-col transition-transform duration-200 \
                data-[open=false]:-translate-x-full",
            "data-open": if sidebar_open() { "true" } else { "false" },
            div {
                class: "flex items-center gap-2.5 px-4 h-12 border-b border-hairline shrink-0",
                DiamondIcon {}
                span {
                    class: "text-sm font-bold text-ink tracking-tight",
                    "Hunter Arsenal"
                }
            }
            nav {
                class: "flex-1 flex flex-col gap-0.5 px-3 py-4 overflow-y-auto",
                NavLink { to: Route::Home {}, href: "/", label: "Home" }
                NavLink { to: Route::Crafting {}, href: "/crafting", label: "Crafting" }
                NavLink { to: Route::DropChance {}, href: "/drop-chance", label: "Drop chance" }
                NavLink {
                    to: Route::Confidence {},
                    href: "/drop-confidence",
                    label: "Drop confidence",
                }
                NavLink {
                    to: Route::DropDistribution {},
                    href: "/drop-distribution",
                    label: "Drop distribution",
                }
                NavLink { to: Route::KillCounter {}, href: "/kill-counter", label: "Kill counter" }
            }
            div {
                class: "px-3 py-3 border-t border-hairline shrink-0 \
                    flex items-center justify-between",
                span { class: "text-xs text-mute", "{version}" }
                span { class: "text-xs text-mute", "MIT" }
            }
        }
    }
}

#[component]
fn NavLink(to: Route, href: String, label: String) -> Element {
    let route = use_route::<Route>();
    let is_active = route == to;
    let marker = if is_active { "[>]" } else { "[+]" };
    let mut sidebar_open = use_context::<AppState>().sidebar_open;

    rsx! {
        Link {
            to: to,
            onclick: move |_| sidebar_open.set(false),
            class: if is_active {
                "flex items-center gap-2 px-2.5 py-2 text-sm text-accent font-medium \
                    bg-accent/10 transition-colors"
            } else {
                "flex items-center gap-2 px-2.5 py-2 text-sm text-body \
                    hover:text-ink hover:bg-surface-soft transition-colors"
            },
            span { class: "w-6 shrink-0", "{marker}" }
            span { "{label}" }
        }
    }
}

#[component]
fn DiamondIcon() -> Element {
    rsx! {
        svg {
            width: "20",
            height: "20",
            view_box: "0 0 32 32",
            rect { width: "32", height: "32", rx: "7", fill: "var(--color-surface-card)" }
            path {
                d: "M11 6h10l5 6-10 14L6 12l5-6z",
                fill: "var(--color-accent)",
            }
            path {
                d: "M11 6l5 6 5-6M6 12h20M16 26L11 6",
                fill: "none",
                stroke: "var(--color-canvas)",
                stroke_width: "1.4",
                stroke_linejoin: "round",
                opacity: "0.55",
            }
        }
    }
}
