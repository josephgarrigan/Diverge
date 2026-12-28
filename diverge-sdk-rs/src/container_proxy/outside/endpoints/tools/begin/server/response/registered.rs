//! What the container's program declared when it registered.

use serde::{Deserialize, Serialize};

use crate::shared::permission::Grant;

/// The program's answer to its registration, as `Begun` carries it:
/// the name its MCP server gives itself, and the permissions it holds
/// over the civilization, the container's for its
/// life. A tool container declares no dependencies — a list its
/// program answers with is ignored by the proxy, and none rides here.
/// The provider carries them to the caller in one
/// [`registration`](crate::shared::containers::registration) ask when
/// there is at least one, and reads nothing of them.
///
/// # The name
///
/// The proxy asks the program's MCP server who it is once, when the
/// registration is answered and before `Begun` is sent: one
/// `server/discover` on the protocol version `2026-07-28`, or else —
/// the server answers none, or its answer carries no name — one
/// `initialize` on `2025-11-25`, neither carrying a caller. The
/// answer's `serverInfo.name` is the [`name`](Self::name), and each
/// session opened to ask is closed. A program serves MCP by the time
/// it answers its registration. The rules:
///
/// 1. **The name is required.** An answer with no `serverInfo`, or a
///    name with nothing left once it is folded as rule 2 folds it, is
///    the begin's `Error`: the connection has not begun.
/// 2. **It is carried as the server said it.** The caller that merges
///    the tool's list under it folds it: lowercase, every character
///    outside `[a-z0-9]` made `-`, runs of `-` one, none leading or
///    trailing.
/// 3. **It is asked once.** A server that names itself otherwise later
///    in the container's life is not asked again.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Registered {
    /// The name the program's MCP server gives itself: its
    /// `serverInfo.name`, as it answered the proxy's `server/discover`
    /// or, failing that, its `initialize`.
    pub name: String,
    /// What the program may ask of the civilization, as grants, in the order
    /// it declared them: see [`Grant`]. Absent when empty.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub permissions: Vec<Grant>,
}
