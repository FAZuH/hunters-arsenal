use dioxus::prelude::*;

/// Toggle between a small set of options, e.g. calculation method or
/// distribution view. The active option is highlighted.
#[component]
pub fn SegmentedControl<T>(
    label: String,
    options: Vec<T>,
    selected: T,
    onselect: EventHandler<T>,
) -> Element
where
    T: PartialEq + Copy + std::fmt::Display + 'static,
{
    rsx! {
        div {
            class: "flex flex-col gap-1",
            span { class: "text-xs text-mute", "{label}" }
            div {
                class: "flex rounded-[10px] bg-surface-soft p-1",
                role: "group",
                aria_label: "{label}",
                {options.iter().map(|option| {
                    let option = *option;
                    let active = selected == option;
                    let label = option.to_string();
                    rsx! {
                        button {
                            r#type: "button",
                            aria_pressed: active,
                            onclick: move |_| onselect.call(option),
                            class: if active {
                                "px-3 h-8 rounded-md text-xs font-medium bg-accent text-canvas \
                                btn-press select-none"
                            } else {
                                "px-3 h-8 rounded-md text-xs font-medium text-mute hover:text-ink \
                                btn-press select-none"
                            },
                            "{label}"
                        }
                    }
                })}
            }
        }
    }
}
