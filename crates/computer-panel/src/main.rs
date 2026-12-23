mod components;
mod net;
mod search;
mod state;

use dioxus::prelude::*;
use dioxus_stores::ReadStore;

use state::{app::App, search::Search, ui::Ui};

use crate::components::Panel;

fn main() {
    launch(|| {
        let app = use_store(App::default);
        use_context_provider(|| ReadStore::from(app));

        let ui = use_store(Ui::default);
        use_context_provider(|| ui);

        let search = use_store(Search::default);
        use_context_provider(|| search);

        #[cfg(feature = "mock")]
        let client = net::mock::use_mock(app);
        #[cfg(not(feature = "mock"))]
        let client = net::ws::use_ws(app);
        use_context_provider(|| client);

        rsx! {
            Panel {}
        }
    });
}
