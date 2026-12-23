use dioxus::prelude::*;

const ICONS: Asset = asset!("/assets/icons");

#[component]
pub fn Icon(
    #[props(into, default = "close".to_string())] name: String,
    #[props(into, default = "1.25em".to_string())] size: String,
    #[props(default = 2.0)] stroke_width: f32,
) -> Element {
    rsx! {
        svg {
            width: "{size}",
            height: "{size}",
            view_box: "0 0 24 24",
            fill: "currentColor",
            stroke_width: "{stroke_width}",
            style: "flex-shrink:0;display:block",
            r#use {
                href: "{ICONS}/{name}.svg#{name}"
            }
        }
    }
}
