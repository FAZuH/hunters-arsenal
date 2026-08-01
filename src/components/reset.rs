use dioxus::prelude::*;

/// Clears a calculator's persisted inputs back to their defaults.
#[component]
pub fn ResetButton(onclick: EventHandler<()>) -> Element {
    rsx! {
        button {
            r#type: "button",
            onclick: move |_| onclick.call(()),
            class: "px-3 h-8 rounded-lg border border-hairline text-xs text-mute \
                hover:text-danger hover:border-danger/40 btn-press select-none",
            "reset"
        }
    }
}
