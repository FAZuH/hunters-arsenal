use dioxus::prelude::*;

/// Labeled whole-number text input.
#[component]
pub fn FieldInput(
    id: String,
    label: String,
    placeholder: &'static str,
    value: String,
    oninput: EventHandler<FormEvent>,
) -> Element {
    rsx! {
        div {
            class: "flex flex-col gap-2",
            label {
                r#for: "{id}",
                class: "text-xs text-mute",
                "{label}"
            }
            input {
                id: "{id}",
                r#type: "text",
                placeholder: placeholder,
                value: value,
                oninput: oninput,
                class: "w-full h-10 px-3 rounded-lg bg-surface-soft border border-hairline text-ink \
                    placeholder:text-ash text-base sm:text-sm tabular-nums \
                    focus:outline-none focus:border-accent/60 transition-colors",
            }
        }
    }
}

/// Unlabeled whole-number text input, used inside grid rows.
#[component]
pub fn NumberInput(
    aria_label: String,
    placeholder: &'static str,
    value: String,
    oninput: EventHandler<FormEvent>,
) -> Element {
    rsx! {
        input {
            r#type: "text",
            aria_label: aria_label,
            placeholder: placeholder,
            value: value,
            oninput: oninput,
            class: "w-full min-w-0 h-10 px-3 rounded-lg bg-surface-soft border border-hairline text-ink \
                placeholder:text-ash text-base sm:text-sm tabular-nums \
                focus:outline-none focus:border-accent/60 transition-colors",
        }
    }
}
