use dioxus::prelude::*;

#[css_module("/assets/style/header/header.css")]
struct Styles;
#[component]
pub fn Header() -> Element {
    rsx! {
        header {
            nav {
                // doc

                // library

                // search
            }

            button {
                // push
            }
        }
    }
}