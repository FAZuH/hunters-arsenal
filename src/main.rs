mod app;
mod components;
mod fmt;
mod input;
mod pages;
mod persist;
mod route;
mod state;
mod wynn;

use app::App;

fn main() {
    dioxus::launch(App);
}
