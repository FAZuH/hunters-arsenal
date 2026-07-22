use dioxus::prelude::*;

#[component]
pub fn Footer() -> Element {
    rsx! {
        footer {
            class: "border-t border-hairline mt-12",
            div {
                class: "py-6 flex flex-col sm:flex-row justify-between gap-2 text-xs text-mute",
                span { "Hunter Arsenal \u{2014} not affiliated with Wynncraft." }
                a {
                    href: "https://github.com/FAZuH/fazuh-wynn-site",
                    target: "_blank",
                    rel: "noopener noreferrer",
                    class: "hover:text-ink transition-colors",
                    "source on GitHub"
                }
            }
        }
    }
}
