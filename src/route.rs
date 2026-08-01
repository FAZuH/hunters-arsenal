use dioxus::prelude::*;
use dioxus_router::Routable;
use dioxus_router::components::Outlet;

use crate::components::*;
use crate::pages::*;
use crate::state::AppState;
use crate::state::Theme;

#[derive(Routable, Clone, PartialEq)]
pub enum Route {
    #[layout(Layout)]
    #[route("/")]
    Home {},
    #[route("/crafting")]
    Crafting {},
    #[route("/drop-chance")]
    DropChance {},
    #[route("/drop-confidence")]
    Confidence {},
    #[route("/drop-distribution")]
    DropDistribution {},
    #[route("/kill-counter")]
    KillCounter {},
}

#[component]
fn Layout() -> Element {
    use_context_provider(AppState::new);
    let mut app_state = use_context::<AppState>();
    let sidebar_open = app_state.sidebar_open;

    use_effect(move || {
        spawn(async move {
            let js = r#"
                try {
                    let t = localStorage.getItem('ha-theme');
                    if (t === 'light' || t === 'dark') {
                        document.documentElement.setAttribute('data-theme', t);
                        dioxus.send(t);
                    } else {
                        dioxus.send('dark');
                    }
                } catch(e) { dioxus.send('dark'); }
            "#;
            let mut eval = document::eval(js);
            if let Ok(saved) = eval.recv::<String>().await
                && saved == "light"
            {
                app_state.theme.set(Theme::Light);
            }
        });
    });

    let theme = app_state.theme;
    use_effect(move || {
        let is_light = theme() == Theme::Light;
        spawn(async move {
            let theme_str = if is_light { "light" } else { "dark" };
            let js = format!(
                r#"document.documentElement.setAttribute('data-theme','{t}'); try {{ localStorage.setItem('ha-theme','{t}'); }} catch(e) {{}}"#,
                t = theme_str
            );
            document::eval(&js);
        });
    });

    let mut sidebar_open_init = sidebar_open;
    use_effect(move || {
        spawn(async move {
            let js = r#"
                try {
                    dioxus.send(window.innerWidth >= 768 ? 'desktop' : 'mobile');
                } catch(e) { dioxus.send('mobile'); }
            "#;
            let mut eval = document::eval(js);
            if let Ok(v) = eval.recv::<String>().await
                && v == "desktop"
                && !sidebar_open_init()
            {
                sidebar_open_init.set(true);
            }
        });
    });

    rsx! {
        Head {}
        div {
            class: "flex min-h-screen",
            Sidebar {}
            div {
                class: if sidebar_open() {
                    "flex-1 flex flex-col min-w-0 transition-[margin] duration-200 md:ml-56"
                } else {
                    "flex-1 flex flex-col min-w-0 transition-[margin] duration-200 md:ml-0"
                },
                TopBar {}
                main {
                    class: "flex-1 max-w-[960px] w-full mx-auto px-4 sm:px-6 pb-24 pt-6",
                    Outlet::<Route> {}
                }
            }
        }
    }
}
