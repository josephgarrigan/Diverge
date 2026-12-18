//! Standing Diverge approval requests for Antigravity GUI prompts.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use tokio::sync::Notify;

use crate::register;
use crate::request::{self, Ended};

const AGAIN: Duration = Duration::from_secs(3);
const LATER: Duration = Duration::from_secs(30);

#[derive(Debug, Clone, Default, PartialEq, serde::Deserialize)]
pub struct Approval {
    pub id: String,
    #[serde(default)]
    pub summary: Option<String>,
    #[serde(default)]
    pub reason: Option<String>,
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub command: Option<String>,
}

pub fn text(agent_name: &str, approval: &Approval, frontend: Option<&str>) -> String {
    let mut text = format!("Approval required for Antigravity agent `{agent_name}`");
    match approval
        .summary
        .as_deref()
        .filter(|summary| !summary.is_empty())
    {
        Some(summary) => text.push_str(&format!(": {summary}.")),
        None => text.push('.'),
    }
    if let Some(reason) = approval.reason.as_deref().filter(|r| !r.is_empty()) {
        text.push(' ');
        text.push_str(reason);
    }
    if let Some(command) = approval.command.as_deref().filter(|c| !c.is_empty()) {
        let longest = command.split(|c| c != '`').map(str::len).max().unwrap_or(0);
        let fence = "`".repeat(longest.max(2) + 1);
        text.push_str(&format!("\n\n{fence}\n{command}\n{fence}"));
    }
    if let Some(frontend) = frontend {
        text.push_str(&format!("\n\n[Decide it in the tool's frontend]({frontend})."));
    }
    text
}

async fn standing(text: String, decided: Arc<Notify>) {
    loop {
        let pause = match request::ask(&text).await {
            None => LATER,
            Some(mut standing) => tokio::select! {
                () = decided.notified() => {
                    request::withdraw(standing).await;
                    return;
                }
                ended = request::heard(&mut standing) => match ended {
                    Ended::Answered => AGAIN,
                    Ended::Over => LATER,
                },
            },
        };
        tokio::select! {
            () = decided.notified() => return,
            () = tokio::time::sleep(pause) => {}
        }
    }
}

#[derive(Default)]
pub struct Approvals {
    asked: HashMap<String, Arc<Notify>>,
}

impl Approvals {
    pub fn item(&mut self, approval: Approval) {
        let pending = approval
            .status
            .as_deref()
            .is_none_or(|status| status == "pending");
        if !pending {
            if let Some(decided) = self.asked.remove(&approval.id) {
                decided.notify_one();
            }
            return;
        }
        if self.asked.contains_key(&approval.id) {
            return;
        }
        let decided = Arc::new(Notify::new());
        self.asked.insert(approval.id.clone(), Arc::clone(&decided));
        let text = text(
            register::agent_name().unwrap_or("(unnamed)"),
            &approval,
            request::frontend().as_deref(),
        );
        tokio::spawn(standing(text, decided));
    }
}

impl Drop for Approvals {
    fn drop(&mut self) {
        for decided in self.asked.values() {
            decided.notify_one();
        }
    }
}
