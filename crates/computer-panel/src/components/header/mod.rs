mod dropdown;
mod library;

use dioxus::prelude::*;

use crate::components::action::use_actions;
use crate::components::icon::Icon;
use dropdown::{Active, Dropdown};
use library::Library;

#[css_module("assets/style/header/header.css")]
struct Styles;

#[component]
pub fn Header() -> Element {
    let actions = use_actions();
    use_context_provider::<Active>(|| Signal::new(None));

    rsx! {
        header { class: Styles::header,
            nav {
                a {
                    class: Styles::item,
                    href: "https://legendsofxania.github.io/Computer/docs/",

                    Icon { name: "computer" }
                }

                Library {}

                Dropdown { index: 1, icon: "search", label: "Finder" }
            }

            button {
                class: Styles::push,
                onclick: move |_| {
                    spawn(async move { actions.push().await });
                },

                Icon { name: "chevron-right" }
                span { "Push" }
            }
        }
    }
}