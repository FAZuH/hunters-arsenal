use dioxus::prelude::*;
use dioxus_router::components::Link;

use crate::route::Route;
use crate::state::AppState;
use crate::state::Theme;

#[component]
pub fn TopBar() -> Element {
    let app_state = use_context::<AppState>();
    let mut search = app_state.search_query;
    let is_open = (app_state.sidebar_open)();

    rsx! {
        div {
            class: "relative z-50 flex items-center h-12 px-4 gap-2 border-b border-hairline shrink-0",
            button {
                r#type: "button",
                class: "flex items-center justify-center w-8 h-8 -ml-1 text-mute hover:text-ink",
                onclick: move |_| {
                    let mut open = app_state.sidebar_open;
                    open.set(!open());
                },
                if is_open {
                    CloseIcon {}
                } else {
                    MenuIcon {}
                }
            }
            Link {
                to: Route::Home {},
                class: "flex items-center justify-center w-8 h-8 text-mute hover:text-ink",
                HomeIcon {}
            }
            div {
                class: "hidden sm:flex flex-1",
                div {
                    class: "relative w-full",
                    SearchIcon {}
                    input {
                        r#type: "search",
                        placeholder: "Search tools\u{2026}",
                        value: search(),
                        oninput: move |e: FormEvent| search.set(e.value()),
                        class: "w-full h-8 pl-8 pr-3 rounded bg-surface-soft border border-hairline \
                            text-ink placeholder:text-ash text-sm \
                            focus:outline-none focus:border-accent/60 transition-colors",
                    }
                }
            }
            a {
                href: "https://github.com/FAZuH/hunters-arsenal",
                target: "_blank",
                rel: "noopener noreferrer",
                class: "ml-auto flex items-center justify-center w-8 h-8 text-mute hover:text-ink",
                aria_label: "GitHub repository",
                GitHubIcon {}
            }
            button {
                r#type: "button",
                class: "flex items-center justify-center w-8 h-8 text-mute hover:text-ink",
                aria_label: "Toggle color theme",
                onclick: move |_| {
                    let mut theme = app_state.theme;
                    theme.set(match theme() {
                        Theme::Dark => Theme::Light,
                        Theme::Light => Theme::Dark,
                    });
                },
                ThemeIcon {}
            }
        }
    }
}

#[component]
fn MenuIcon() -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            width: "18",
            height: "18",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            line { x1: "3", y1: "6", x2: "21", y2: "6" }
            line { x1: "3", y1: "12", x2: "21", y2: "12" }
            line { x1: "3", y1: "18", x2: "21", y2: "18" }
        }
    }
}

#[component]
fn CloseIcon() -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            width: "18",
            height: "18",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            line { x1: "18", y1: "6", x2: "6", y2: "18" }
            line { x1: "6", y1: "6", x2: "18", y2: "18" }
        }
    }
}

#[component]
fn HomeIcon() -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            width: "18",
            height: "18",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            path { d: "M3 12l2-2m0 0l7-7 7 7M5 10v10a1 1 0 001 1h3m10-11l2 2m-2-2v10a1 1 0 01-1 1h-3m-6 0a1 1 0 001-1v-4a1 1 0 011-1h2a1 1 0 011 1v4a1 1 0 001 1m-6 0h6" }
        }
    }
}

#[component]
fn SearchIcon() -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            width: "14",
            height: "14",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            class: "absolute left-2.5 top-1/2 -translate-y-1/2 text-mute pointer-events-none",
            circle { cx: "11", cy: "11", r: "8" }
            line { x1: "21", y1: "21", x2: "16.65", y2: "16.65" }
        }
    }
}

#[component]
fn GitHubIcon() -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            width: "18",
            height: "18",
            view_box: "0 0 24 24",
            fill: "currentColor",
            path { d: "M12 0C5.37 0 0 5.37 0 12c0 5.31 3.435 9.795 8.205 11.385.6.105.825-.255.825-.57 0-.285-.015-1.23-.015-2.235-3.015.555-3.795-.735-4.05-1.41-.135-.345-.72-1.41-1.23-1.695-.42-.225-1.02-.78-.015-.795.945-.015 1.62.87 1.845 1.23 1.08 1.815 2.805 1.305 3.495.99.105-.78.42-1.305.765-1.605-2.67-.3-5.46-1.335-5.46-5.925 0-1.305.465-2.385 1.23-3.225-.12-.3-.54-1.53.12-3.18 0 0 1.005-.315 3.3 1.23.96-.27 1.98-.405 3-.405s2.04.135 3 .405c2.295-1.56 3.3-1.23 3.3-1.23.66 1.65.24 2.88.12 3.18.765.84 1.23 1.905 1.23 3.225 0 4.605-2.805 5.625-5.475 5.925.435.375.81 1.095.81 2.22 0 1.605-.015 2.895-.015 3.3 0 .315.225.69.825.57A12.02 12.02 0 0 0 24 12c0-6.63-5.37-12-12-12z" }
        }
    }
}

#[component]
fn ThemeIcon() -> Element {
    let app_state = use_context::<AppState>();
    let is_light = (app_state.theme)() == Theme::Light;

    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            width: "18",
            height: "18",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            if is_light {
                circle { cx: "12", cy: "12", r: "5" }
                line { x1: "12", y1: "1", x2: "12", y2: "3" }
                line { x1: "12", y1: "21", x2: "12", y2: "23" }
                line { x1: "4.22", y1: "4.22", x2: "5.64", y2: "5.64" }
                line { x1: "18.36", y1: "18.36", x2: "19.78", y2: "19.78" }
                line { x1: "1", y1: "12", x2: "3", y2: "12" }
                line { x1: "21", y1: "12", x2: "23", y2: "12" }
                line { x1: "4.22", y1: "19.78", x2: "5.64", y2: "18.36" }
                line { x1: "18.36", y1: "5.64", x2: "19.78", y2: "4.22" }
            } else {
                path { d: "M21 12.79A9 9 0 1 1 11.21 3 7 7 0 0 0 21 12.79z" }
            }
        }
    }
}
