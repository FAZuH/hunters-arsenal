use dioxus::prelude::*;

static TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");
static FAVICON: Asset = asset!("/assets/favicon.svg");
static FONT_REG: Asset = asset!("/assets/fonts/JetBrainsMono-Regular.woff2");
static FONT_MED: Asset = asset!("/assets/fonts/JetBrainsMono-Medium.woff2");
static FONT_BOLD: Asset = asset!("/assets/fonts/JetBrainsMono-Bold.woff2");

#[component]
pub fn Head() -> Element {
    rsx! {
        document::Title { "Hunter Arsenal · Wynncraft roll, drop & statistics calculators" }
        document::Meta {
            name: "description",
            content: "Crafted roll probability, drop chance, drop confidence, drop distribution, and kill counter calculators for Wynncraft.",
        }
        document::Meta {
            property: "og:title",
            content: "Hunter Arsenal",
        }
        document::Meta {
            property: "og:description",
            content: "Crafted roll probability, drop chance, drop confidence, drop distribution, and kill counter calculators for Wynncraft.",
        }
        document::Meta {
            property: "og:type",
            content: "website",
        }
        document::Link {
            rel: "icon",
            r#type: "image/svg+xml",
            href: FAVICON,
        }
        document::Stylesheet { href: TAILWIND_CSS }
        document::Link {
            rel: "preload",
            href: FONT_REG,
            r#as: "font",
            r#type: "font/woff2",
            crossorigin: "anonymous",
        }
        document::Link {
            rel: "preload",
            href: FONT_MED,
            r#as: "font",
            r#type: "font/woff2",
            crossorigin: "anonymous",
        }
        document::Link {
            rel: "preload",
            href: FONT_BOLD,
            r#as: "font",
            r#type: "font/woff2",
            crossorigin: "anonymous",
        }
        document::Style {
            "
            @font-face {{
              font-family: 'JetBrains Mono';
              src: url('{FONT_REG}') format('woff2');
              font-weight: 400;
              font-style: normal;
              font-display: swap;
            }}
            @font-face {{
              font-family: 'JetBrains Mono';
              src: url('{FONT_MED}') format('woff2');
              font-weight: 500;
              font-style: normal;
              font-display: swap;
            }}
            @font-face {{
              font-family: 'JetBrains Mono';
              src: url('{FONT_BOLD}') format('woff2');
              font-weight: 700;
              font-style: normal;
              font-display: swap;
            }}
            "
        }
    }
}
