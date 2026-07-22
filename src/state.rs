use dioxus::prelude::*;

#[derive(Clone, Copy, PartialEq)]
pub enum Theme {
    Dark,
    Light,
}

#[derive(Clone, Copy)]
pub struct AppState {
    pub theme: Signal<Theme>,
    pub sidebar_open: Signal<bool>,
    pub search_query: Signal<String>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            theme: Signal::new(Theme::Dark),
            sidebar_open: Signal::new(false),
            search_query: Signal::new(String::new()),
        }
    }
}
