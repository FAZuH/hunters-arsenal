mod app;
mod components;
mod fmt;
mod pages;
mod route;
mod state;
mod wynn;

use app::App;

fn main() {
    dioxus::launch(App);
}
