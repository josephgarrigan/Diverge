//! A run the program asks for itself: `POST /autonomous`.
//!
//! An agent's runs are the proxy's to start: it posts the program's
//! `/run` and relays the stream, whose start and end are the agent's
//! `active` and `inactive`. A run is started on the messages the
//! caller sends, on a structured decision — and, by this, on nothing:
//! the program asks, and the proxy posts `/run` with
//! `{"type":"autonomous"}`, a run the program works on its own. Who
//! starts the stream, and so the agent's activity, is still the
//! proxy; what this adds is that the program may ask for one.

use crate::container_proxy::inside::{Client, Error};

/// The path the proxy takes a request for a run of the program's own
/// on.
const AUTONOMOUS: &str = "/autonomous";

impl Client {
    /// Ask the proxy for a run of the program's own: `POST /autonomous`,
    /// with no body, an agent container's alone. The rules, which are
    /// the proxy's:
    ///
    /// 1. **`204`: a run will begin.** At once where no run is in
    ///    progress; where one is, right after it ends. Asks made while
    ///    one run is in progress are one more run, not one each.
    /// 2. **The run is the proxy's to post**: `/run` with
    ///    `{"type":"autonomous"}`, the agent `active` before its first
    ///    chunk and `inactive` after its last, as every run.
    /// 3. **Messages join it**, enqueued onto it as onto a chat run;
    ///    a structured decision waits for it to end, as for any run
    ///    but one a decision started.
    /// 4. **A structured decision the proxy holds goes first** where
    ///    both are waiting for the agent to be inactive.
    /// 5. **`404` in a tool container**, which runs no loop.
    pub async fn autonomous(&self) -> Result<(), Error> {
        let response = super::client::loopback()
            .build()
            .map_err(Error::Autonomous)?
            .post(crate::container_proxy::inside::url(AUTONOMOUS))
            .send()
            .await
            .map_err(Error::Autonomous)?;
        let status = response.status();
        if status.is_success() {
            Ok(())
        } else {
            Err(Error::AutonomousRefused(status.as_u16()))
        }
    }
}
