use dioxus::prelude::*;
use crate::components::header::Header;

#[component]
pub fn Editor() -> Element {
    rsx! {
        Header {}
        // header
        //  docs
        //  library
        //  search
        //  push
        //
        // flow
        //
        // inspector

        h1 { "Hello World" }
    }
}