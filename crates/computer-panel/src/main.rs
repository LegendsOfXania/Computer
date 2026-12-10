mod state;
mod net;
mod components;

use dioxus::prelude::*;
use dioxus_stores::ReadStore;

use state::{app::App, ui::Ui};

use crate::components::Panel;

fn main() {
    launch(|| {
        let app = use_store(App::default);
        let ui = use_store(Ui::default);

        let client = net::ws::use_ws(app);

        use_context_provider(|| client);
        use_context_provider(|| ReadStore::from(app));
        use_context_provider(|| ui);

        rsx! {
            Panel {}
        }
    });
}