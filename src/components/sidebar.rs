use dioxus::prelude::*;
use dioxus_router::components::Link;
use dioxus_router::hooks::use_route;

use crate::route::Route;
use crate::state::AppState;

#[component]
pub fn Sidebar() -> Element {
    let app_state = use_context::<AppState>();
    let mut sidebar_open = app_state.sidebar_open;

    rsx! {
        if sidebar_open() {
            div {
                class: "fixed inset-0 z-40 bg-black/50 md:hidden",
                onclick: move |_| sidebar_open.set(false),
            }
        }
        aside {
            class: "fixed top-0 left-0 z-50 h-full w-56 bg-canvas border-r border-hairline \
                flex flex-col transition-transform duration-200 md:translate-x-0 \
                max-md:data-[open=false]:-translate-x-full",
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
                class: "px-3 py-3 border-t border-hairline shrink-0",
                a {
                    href: "https://github.com/FAZuH/hunters-arsenal",
                    target: "_blank",
                    rel: "noopener noreferrer",
                    class: "flex items-center gap-2 text-xs text-mute hover:text-ink transition-colors",
                    GitHubIcon {}
                    "source"
                }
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

#[component]
fn GitHubIcon() -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            width: "14",
            height: "14",
            view_box: "0 0 24 24",
            fill: "currentColor",
            path { d: "M12 0C5.37 0 0 5.37 0 12c0 5.31 3.435 9.795 8.205 11.385.6.105.825-.255.825-.57 0-.285-.015-1.23-.015-2.235-3.015.555-3.795-.735-4.05-1.41-.135-.345-.72-1.41-1.23-1.695-.42-.225-1.02-.78-.015-.795.945-.015 1.62.87 1.845 1.23 1.08 1.815 2.805 1.305 3.495.99.105-.78.42-1.305.765-1.605-2.67-.3-5.46-1.335-5.46-5.925 0-1.305.465-2.385 1.23-3.225-.12-.3-.54-1.53.12-3.18 0 0 1.005-.315 3.3 1.23.96-.27 1.98-.405 3-.405s2.04.135 3 .405c2.295-1.56 3.3-1.23 3.3-1.23.66 1.65.24 2.88.12 3.18.765.84 1.23 1.905 1.23 3.225 0 4.605-2.805 5.625-5.475 5.925.435.375.81 1.095.81 2.22 0 1.605-.015 2.895-.015 3.3 0 .315.225.69.825.57A12.02 12.02 0 0 0 24 12c0-6.63-5.37-12-12-12z" }
        }
    }
}
