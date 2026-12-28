//! What is done to tools that exist.

use serde::{Deserialize, Serialize};

/// The actions over tools that exist, which a grant
/// reaches as far as its `within` says: each tool is judged on its
/// own, by the tools list filter.
/// Snake case on the wire: `"get"`, `"list"`, `"arguments"`,
/// `"download"`, `"upload"`, `"transfer"`, `"filetree"`, `"exec"`,
/// `"frontend"`, `"api"`, `"logs"`, `"request"`,
/// `"usage"`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Over {
    /// Get one, as
    /// [`tools::get`](crate::civilization::endpoints::tools::get)
    /// does.
    Get,
    /// List them, as
    /// [`tools::list`](crate::civilization::endpoints::tools::list)
    /// does; the list sends what the grant reaches.
    List,
    /// See the arguments of one's template: have a
    /// [`get`](crate::civilization::endpoints::tools::get) or a
    /// [`list`](crate::civilization::endpoints::tools::list)
    /// whose request says `"arguments": true` answered with them. It
    /// is held beside `get` or `list` and never in place of either:
    /// alone it answers nothing.
    Arguments,
    /// Send the client files out of one, running, as
    /// [`tools::download`](crate::civilization::endpoints::tools::download)
    /// does.
    Download,
    /// Put files into one, running, as
    /// [`tools::upload`](crate::civilization::endpoints::tools::upload)
    /// does, and as a transfer landing in one does.
    Upload,
    /// Copy files out of one, running, as
    /// [`tools::transfer`](crate::civilization::endpoints::tools::transfer)
    /// does; where they land is judged by its own grant.
    Transfer,
    /// Watch one's container whole, as
    /// [`tools::filetree`](crate::civilization::endpoints::tools::filetree)
    /// does.
    Filetree,
    /// Run a command in one's container — any program it holds, as
    /// the container's own user — as
    /// [`tools::exec`](crate::civilization::endpoints::tools::exec) does.
    Exec,
    /// Send HTTP requests to the frontend its program serves, as
    /// [`tools::frontend`](crate::civilization::endpoints::tools::frontend) does.
    Frontend,
    /// Send HTTP requests to the API its program serves, as
    /// [`tools::api`](crate::civilization::endpoints::tools::api) does.
    Api,
    /// Read one's log, running or not, as
    /// [`logs`](crate::civilization::endpoints::logs)
    /// does.
    Logs,
    /// Make a request of them, as
    /// [`requests::create`](crate::civilization::endpoints::requests::create)
    /// does: a request is made of a tool it addresses — by itself, by
    /// a tag, or as one of all — only where the grant reaches it.
    Request,
    /// Ask how much memory one's container is using, and how much of
    /// its own disk, as
    /// [`memory_usage`](crate::civilization::endpoints::tools::memory_usage)
    /// and
    /// [`disk_usage`](crate::civilization::endpoints::tools::disk_usage)
    /// do. One action allows both.
    Usage,
}
