use dioxus::prelude::*;
use dioxus_primitives::{
    ContentSide,
    hover_card::{HoverCard, HoverCardContent, HoverCardTrigger},
};

use crate::components::action::use_actions;
use crate::components::icon::Icon;

#[css_module("/assets/style/header/header.css")]
struct Styles;

#[component]
pub fn Header() -> Element {
    let actions = use_actions();

    rsx! {
        header { class: Styles::header,
            nav {
                HoverCard { class: Styles::popover,
                    HoverCardTrigger {
                        class: Styles::item,

                        Icon { name: "book-open" }
                        span { "Library" }
                    }
                    HoverCardContent { class: Styles::popup, side: ContentSide::Bottom }
                }

                HoverCard { class: Styles::popover,
                    HoverCardTrigger {
                        class: Styles::item,

                        Icon { name: "search" }
                        span { "Finder" }
                    }
                    HoverCardContent { class: Styles::popup, side: ContentSide::Bottom }
                }

                a {
                    class: Styles::item,
                    href: "https://legendsofxania.github.io/Computer/docs/",

                    Icon { name: "computer" }
                }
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

//todo font & i18n