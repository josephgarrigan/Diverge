//! Long-lived watch pump bridging `diverge-tool-antigravity` items into
//! Diverge runs (and triggering `Client::autonomous()` on unsolicited activity).

use std::collections::VecDeque;

use diverge_sdk::daemon::endpoints::tools::api::server::response::Frame;
use futures_util::StreamExt as _;
use tokio::sync::{Mutex, mpsc};

use crate::approvals::Approvals;
use crate::convert::{self, Converted};
use crate::setup;
use crate::tool::{self, Refused};

const HELD: usize = 256;

pub enum Handed {
    Item(Converted),
    Ended,
}

struct Route {
    current: Option<mpsc::UnboundedSender<Handed>>,
    held: VecDeque<Converted>,
    asked: bool,
}

static ROUTE: Mutex<Route> = Mutex::const_new(Route {
    current: None,
    held: VecDeque::new(),
    asked: false,
});

fn data(event: &[u8]) -> Option<String> {
    let text = String::from_utf8_lossy(event);
    let lines: Vec<&str> = text
        .lines()
        .filter_map(|line| line.strip_prefix("data:"))
        .map(|line| line.strip_prefix(' ').unwrap_or(line))
        .collect();
    (!lines.is_empty()).then(|| lines.join("\n"))
}

pub async fn pump() {
    loop {
        setup::ready().await;
        match tool::begin().await {
            Ok(mut answers) => {
                let mut approvals = Approvals::default();
                let mut buffer: Vec<u8> = Vec::new();
                while let Some(Ok(Frame::Body(bytes))) = answers.next().await {
                    buffer.extend_from_slice(&bytes);
                    while let Some(at) = buffer.windows(2).position(|pair| pair == b"\n\n") {
                        let event: Vec<u8> = buffer.drain(..at + 2).collect();
                        let Some(data) = data(&event) else { continue };
                        match convert::convert(&data) {
                            Converted::Approval(approval) => approvals.item(approval),
                            converted => hand(converted).await,
                        }
                    }
                }
                ended().await;
            }
            Err(Refused::Answered(..)) => {
                setup::lost();
                ended().await;
            }
            Err(_) => ended().await,
        }
        tokio::time::sleep(setup::EVERY).await;
    }
}

async fn hand(converted: Converted) {
    let mut route = ROUTE.lock().await;
    if let Some(current) = route.current.as_ref().filter(|c| !c.is_closed()) {
        let _ = current.send(Handed::Item(converted));
        return;
    }
    if converted == Converted::Idle && route.held.is_empty() {
        return;
    }
    if route.held.len() >= HELD {
        route.held.pop_front();
    }
    route.held.push_back(converted);
    ask(route).await;
}

async fn ask(mut route: tokio::sync::MutexGuard<'_, Route>) {
    if route.asked {
        return;
    }
    route.asked = true;
    drop(route);
    if tool::client().autonomous().await.is_err() {
        ROUTE.lock().await.asked = false;
    }
}

async fn ended() {
    let mut route = ROUTE.lock().await;
    route.held.clear();
    if let Some(current) = route.current.take() {
        let _ = current.send(Handed::Ended);
    }
}

pub async fn begin(autonomous: bool) -> Option<Taken> {
    let mut route = ROUTE.lock().await;
    if route.current.as_ref().is_some_and(|c| !c.is_closed()) {
        return None;
    }
    let (current, handed) = mpsc::unbounded_channel();
    if autonomous && route.held.is_empty() {
        let _ = current.send(Handed::Ended);
    }
    for held in route.held.drain(..) {
        let _ = current.send(Handed::Item(held));
    }
    route.asked = false;
    route.current = Some(current);
    Some(Taken {
        handed: Some(handed),
        read: VecDeque::new(),
    })
}

pub struct Taken {
    handed: Option<mpsc::UnboundedReceiver<Handed>>,
    read: VecDeque<Handed>,
}

impl Taken {
    pub async fn next(&mut self) -> Option<Handed> {
        if let Some(handed) = self.read.pop_front() {
            return Some(handed);
        }
        self.handed.as_mut()?.recv().await
    }

    pub fn posted(&mut self) {
        let Some(handed) = self.handed.as_mut() else {
            return;
        };
        while let Ok(item) = handed.try_recv() {
            if !matches!(item, Handed::Item(Converted::Idle)) {
                self.read.push_back(item);
            }
        }
    }
}

impl Drop for Taken {
    fn drop(&mut self) {
        let Some(mut handed) = self.handed.take() else {
            return;
        };
        handed.close();
        let mut unread: Vec<Converted> = Vec::new();
        for handed in self
            .read
            .drain(..)
            .chain(std::iter::from_fn(|| handed.try_recv().ok()))
        {
            match handed {
                Handed::Item(converted) => unread.push(converted),
                Handed::Ended => {
                    unread.clear();
                    break;
                }
            }
        }
        while unread.first() == Some(&Converted::Idle) {
            unread.remove(0);
        }
        if unread.is_empty() {
            return;
        }
        tokio::spawn(async move {
            let mut route = ROUTE.lock().await;
            for converted in unread.into_iter().rev() {
                route.held.push_front(converted);
            }
            route.held.truncate(HELD);
            ask(route).await;
        });
    }
}
