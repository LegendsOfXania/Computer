pub(crate) mod client;
#[cfg(feature = "mock")]
pub(crate) mod mock;
pub(crate) mod status;
pub(crate) mod ws;

use std::{pin::pin, time::Duration};

use dioxus_timers::sleep;
use futures_util::future::{Either, select};

const TIMEOUT: Duration = Duration::from_secs(10);

async fn timeout<T>(future: impl Future<Output = T>) -> Option<T> {
    match select(pin!(future), pin!(sleep(TIMEOUT))).await {
        Either::Left((output, _)) => Some(output),
        Either::Right(_) => None,
    }
}
