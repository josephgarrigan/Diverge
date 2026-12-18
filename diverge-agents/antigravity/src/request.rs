//! Standing Diverge requests to accounts, agents, or tools.

use diverge_sdk::daemon::endpoints::requests::create;
use diverge_sdk::daemon::link::{Link, Tab, Target};
use futures_util::StreamExt as _;
use serde_json::json;

use crate::{register, tool};

pub type Standing = (
    create::client::execute::ExecuteStream,
    diverge_sdk::daemon::client::Cancel,
);

pub enum Ended {
    Answered,
    Over,
}

pub fn frontend() -> Option<String> {
    let template = register::tool()?.template.clone();
    Link::new(
        Target::Tool {
            template,
            agent: None,
        },
        Tab::Frontend,
    )
    .map(|link| link.to_string())
}

pub async fn ask(text: &str) -> Option<Standing> {
    let block = serde_json::from_value(json!({ "type": "text", "text": text })).ok()?;
    let request = create::client::request::Frame {
        request: vec![block],
        to: create::client::request::To::All,
        relay: None,
    };
    let handle = tool::handle().await.ok()?;
    match create::client::execute::execute(&handle, &request).await {
        Ok(standing) => Some(standing),
        Err(_) => {
            tool::forget().await;
            None
        }
    }
}

pub async fn heard(standing: &mut Standing) -> Ended {
    loop {
        match standing.0.next().await {
            Some(Ok(
                create::server::response::Frame::Created(_)
                | create::server::response::Frame::Delivered(_),
            )) => {}
            Some(Ok(create::server::response::Frame::Responded(_))) => return Ended::Answered,
            _ => return Ended::Over,
        }
    }
}

pub async fn withdraw(standing: Standing) {
    let _ = standing.1.cancel().await;
}
