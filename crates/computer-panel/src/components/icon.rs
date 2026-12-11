use dioxus::prelude::*;

const ICONS: Asset = asset!("/assets/icons");

#[component]
pub fn Icon(#[props(into, default = "close".to_string())] name: String) -> Element {
    rsx! {
        svg {
            width: "1.25em",
            height: "1.25em",
            view_box: "0 0 24 24",
            fill: "currentColor",
            style: "flex-shrink:0;display:block",
            r#use { href: "{ICONS}/{name}.svg#{name}" }
        }
    }
}