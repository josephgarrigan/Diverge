//! What a client can ask the daemon for.
//!
//! Each of these is one or more SCOPES — a request that opens one,
//! whatever channels either side needs inside it, and the answer that
//! comes back on channel `0`.
//!
//! | endpoint | scopes |
//! |----------|--------|
//! | [`agents`] | create an agent under a name; get one; delete one; send one a message; list them, narrowed; change one's name, its mounts and the tools its record lists; tag one and untag one; make, get, list, delete, tag and untag the templates agents are made from; download files out of one, upload files into one, transfer files out of one; watch one's container whole |
//! | [`tools`] | make, get, list, delete, tag and untag the templates tools are made from; list the tools agents declare and list, one per template and owner, narrowed, each with the agents that have it and its run; get one; tag one and untag one; serve one to a client or another daemon; watch a running one's container whole; download files out of one, upload files into one, transfer files out of one; run a command in one, open a terminal in one, reach its frontend and its API; read what one's container uses |
//! | [`providers`] | add a provider's record, get one, list them, edit one, delete a disabled one, enable one, disable one, tag one and untag one; list the identities their listings hold, listen for the messages sent to the daemon through them, and send one through them |
//! | [`daemons`] | record a remote daemon, get one, list them, edit one, delete one, tag one and untag one |
//! | [`accounts`] | create an account — a name, a credential, or both — with its roles; get one; list them, narrowed; delete one; change one; tag one and untag one |
//! | [`roles`] | create a role, a named list of grants; get one; list them, narrowed; delete one; change one; tag one and untag one |
//! | [`volumes`] | create a volume on a provider; get one; list them across providers, narrowed; delete one; change its size or mode; walk one for its use and its hash; download files out of one, upload files into one, transfer files out of one; see one's tree |
//! | [`postgres`] | see which database containers are served, the daemon's own or a remote one, as the daemon is configured; list the container connections open through it; list the compartments those connections reach, get one, tag one and untag one, make one early, open a Postgres connection into one, and delete one |
//! | [`events`] | list the events — who sent what to whom through the daemon, a message, an MCP call or an MCP read, and how often — narrowed, the latest so many, and keep the list |
//! | [`images`] | ask whether an image can be supplied, and read it: its manifests, its blobs, its proof and its DIVERGE.md; build one on a provider, push one there, list the daemon's Stores and get one image of them |
//! | [`info`] | say what the daemon is: its version |
//! | [`logs`] | read an agent's or a tool's log, narrowed, and watch it |
//!
//! # The tags
//!
//! Every request names itself with one byte at the front of its
//! payload. The frame layer never reads it — it carries one kind of
//! request frame and hands the bytes on — so this is the only thing
//! telling one request from another.
//!
//! | tag | request |
//! |-----|---------|
//! | `0` | [`agents::create`] |
//! | `1` | [`agents::get`] |
//! | `2` | [`agents::delete`] |
//! | `3` | [`agents::message`] |
//! | `4` | unused |
//! | `5` | [`agents::list`] |
//! | `6` | [`agents::edit`] |
//! | `7` | [`agents::tag`] |
//! | `8` | [`agents::untag`] |
//! | `9` | [`agents::templates::create`] |
//! | `10` | [`agents::templates::get`] |
//! | `11` | [`agents::templates::list`] |
//! | `12` | [`agents::templates::delete`] |
//! | `13` | [`agents::templates::tag`] |
//! | `14` | [`agents::templates::untag`] |
//! | `15` | unused |
//! | `16` | unused |
//! | `17` | unused |
//! | `18` | unused |
//! | `19` | unused |
//! | `20` | unused |
//! | `21` | unused |
//! | `22` | unused |
//! | `23` | unused |
//! | `24` | unused |
//! | `25` | [`tools::templates::create`] |
//! | `26` | [`tools::templates::get`] |
//! | `27` | [`tools::templates::list`] |
//! | `28` | [`tools::templates::delete`] |
//! | `29` | [`tools::templates::tag`] |
//! | `30` | [`tools::templates::untag`] |
//! | `31` | unused |
//! | `32` | [`providers::get`] |
//! | `33` | [`providers::list`] |
//! | `34` | unused |
//! | `35` | unused |
//! | `36` | unused |
//! | `37` | unused |
//! | `38` | unused |
//! | `39` | unused |
//! | `40` | unused |
//! | `41` | unused |
//! | `42` | unused |
//! | `43` | unused |
//! | `44` | unused |
//! | `45` | [`accounts::create`] |
//! | `46` | [`accounts::get`] |
//! | `47` | [`accounts::list`] |
//! | `48` | [`accounts::delete`] |
//! | `49` | [`accounts::edit`] |
//! | `50` | [`accounts::tag`] |
//! | `51` | [`accounts::untag`] |
//! | `52` | [`roles::create`] |
//! | `53` | [`roles::get`] |
//! | `54` | [`roles::list`] |
//! | `55` | [`roles::delete`] |
//! | `56` | [`roles::edit`] |
//! | `57` | [`roles::tag`] |
//! | `58` | [`roles::untag`] |
//! | `59` | [`agents::download`] |
//! | `60` | [`agents::upload`] |
//! | `61` | [`agents::transfer`] |
//! | `62` | unused |
//! | `63` | unused |
//! | `64` | unused |
//! | `65` | [`volumes::create`] |
//! | `66` | [`volumes::get`] |
//! | `67` | [`volumes::list`] |
//! | `68` | [`volumes::delete`] |
//! | `69` | [`volumes::edit`] |
//! | `70` | [`volumes::tag`] |
//! | `71` | [`volumes::untag`] |
//! | `72` | [`volumes::stat`] |
//! | `73` | [`volumes::download`] |
//! | `74` | [`volumes::upload`] |
//! | `75` | [`volumes::transfer`] |
//! | `76` | [`agents::filetree`] |
//! | `77` | unused |
//! | `78` | [`volumes::filetree`] |
//! | `79` | [`postgres::get`] |
//! | `80` | [`postgres::list`] |
//! | `81` | [`tools::connect`] |
//! | `82` | unused |
//! | `83` | [`daemons::get`] |
//! | `84` | [`daemons::list`] |
//! | `85` | unused |
//! | `86` | unused |
//! | `87` | unused |
//! | `88` | unused |
//! | `89` | [`tools::list`] |
//! | `90` | [`tools::get`] |
//! | `91` | unused |
//! | `92` | [`tools::tag`] |
//! | `93` | [`tools::untag`] |
//! | `94` | [`tools::filetree`] |
//! | `95` | [`tools::download`] |
//! | `96` | [`tools::upload`] |
//! | `97` | [`tools::transfer`] |
//! | `98` | unused |
//! | `99` | unused |
//! | `100` | unused |
//! | `101` | unused |
//! | `102` | unused |
//! | `103` | unused |
//! | `104` | unused |
//! | `105` | unused |
//! | `106` | unused |
//! | `107` | unused |
//! | `108` | unused |
//! | `109` | [`events::list`] |
//! | `111` | [`info`] |
//! | `112` | unused |
//! | `113` | unused |
//! | `114` | [`logs`] |
//! | `115` | [`agents::exec`] |
//! | `116` | unused |
//! | `117` | [`tools::exec`] |
//! | `118` | [`agents::terminal`] |
//! | `119` | unused |
//! | `120` | [`tools::terminal`] |
//! | `121` | unused |
//! | `122` | [`tools::frontend`] |
//! | `123` | unused |
//! | `124` | [`agents::connect`] |
//! | `125` | [`providers::daemons::list`] |
//! | `126` | [`identities::list`] |
//! | `127` | [`identities::tag`] |
//! | `128` | [`identities::login`] |
//! | `129` | [`identities::untag`] |
//! | `130` | [`daemons::add`] |
//! | `131` | [`daemons::edit`] |
//! | `132` | [`daemons::delete`] |
//! | `133` | [`daemons::tag`] |
//! | `134` | [`daemons::untag`] |
//! | `135` | [`accounts::disconnect`] |
//! | `136` | [`providers::add`] |
//! | `137` | [`providers::edit`] |
//! | `138` | [`providers::delete`] |
//! | `139` | [`providers::enable`] |
//! | `140` | [`providers::disable`] |
//! | `141` | [`providers::tag`] |
//! | `142` | [`providers::untag`] |
//! | `143` | [`providers::daemons::listen`] |
//! | `144` | [`providers::daemons::message`] |
//! | `145` | [`images::read`] |
//! | `146` | unused |
//! | `147` | unused |
//! | `148` | unused |
//! | `149` | unused |
//! | `150` | unused |
//! | `151` | unused |
//! | `152` | unused |
//! | `153` | unused |
//! | `154` | unused |
//! | `155` | unused |
//! | `156` | unused |
//! | `157` | [`images::build`] |
//! | `158` | [`volumes::fuse_serve`] |
//! | `159` | [`images::list`] |
//! | `160` | [`images::push`] |
//! | `161` | [`identities::get`] |
//! | `162` | [`images::get`] |
//! | `163` | [`images::delete`] |
//! | `164` | [`images::publish`] |
//! | `165` | [`requests::listen`] |
//! | `166` | [`requests::create`] |
//! | `167` | [`images::merge`] |
//! | `168` | [`postgres::compartments::list`] |
//! | `169` | [`postgres::compartments::get`] |
//! | `170` | [`postgres::compartments::tag`] |
//! | `171` | [`postgres::compartments::untag`] |
//! | `172` | [`postgres::compartments::delete`] |
//! | `173` | unused |
//! | `174` | [`tools::api`] |
//! | `175` | [`postgres::compartments::create`] |
//! | `176` | [`postgres::compartments::connect`] |
//! | `177` | [`agents::memory_usage`] |
//! | `178` | [`agents::disk_usage`] |
//! | `179` | unused |
//! | `180` | unused |
//! | `181` | [`tools::memory_usage`] |
//! | `182` | [`tools::disk_usage`] |
//! | `183` | unused |
//! | `184` | unused |
//!
//! One hundred and eighty-four, so far, the value `110` standing empty
//! where an image's document was once its own request, `91` where a
//! tool template's tools were once deleted by a request of their
//! own, `103` to `108` where a vault's keys were once kept, `123`
//! where an agent once had a frontend, and every value a tool once
//! took as a record of its own, attached and detached by request, or
//! as another daemon's held here: `15` to `17`, `19` to `24`, `62` to
//! `64`, `77`, `101`, `102`, `116`, `119`, `121`, `146` to `156`,
//! `173`, `179`, `180`, `183` and `184`. A tool is one family now,
//! [`tools`], and it kept the values its requests had. Every one of them carries the optional
//! member `relay` — see [`Relay`](crate::shared::relay::Relay) — by
//! which a daemon serves it on another daemon, as an account it holds
//! there, as a conduit; the member is taken out before the request
//! goes on, so it is never relayed twice. Tags are handed out in the order scopes are defined
//! and nothing reads them in order; a new scope takes the next value
//! wherever it belongs conceptually. This table is the whole
//! allocation: each request states its own value and points here,
//! because a value chosen in one module has to be checked against every
//! other, and no module can see the others.
//!
//! [`ClientRequest`] is the same table as a type: one variant per row,
//! in tag order, plus an [`Invalid`](ClientRequest::Invalid) for a
//! payload that is none of them. It is the only place the values meet.
//! A request's NAME, for a client that takes one from a command line,
//! is its module path slashed — `agents/create`,
//! `tools/templates/list` — and [`tag`] is the name to the
//! tag, [`ClientRequest::path`] the tag to the name.
//!
//! # The answers as JSON
//!
//! Every response frame serializes to JSON, for a client that prints
//! what the daemon answered: the variant, snake case, over its payload
//! — `{"found":…}` — and a bare variant the string alone —
//! `"not_found"`. The wire never carries this form; a download's
//! chunk writes its path and its size and not its body.
//!
//! # Who asks, and what they may
//!
//! Every request is asked by an [account](accounts) — the account
//! the connection dialed in as — or by a container, an agent's or a
//! tool's. An account's is allowed or refused by the
//! [grants](crate::daemon::grant) of the [`roles`] it holds, and a
//! container's by the grants its program declared at its registration.
//! Every response has a `Forbidden` answer for the refusal, tagged just
//! before its error.
//!
//! # The wire is the provider's
//!
//! The header, the seven frame types, scopes and channels, and the
//! encode and decode contract are [`provider`](crate::provider)'s,
//! taken as they are; the daemon's tag table is its own, and a tag here
//! means nothing on the provider's wire, nor the other way round.

mod client_request;
mod refusal;

pub use client_request::*;

pub mod accounts;
pub mod agents;
pub mod daemons;
pub mod events;
pub mod identities;
pub mod images;
pub mod info;
pub mod logs;
pub mod postgres;
pub mod providers;
pub mod requests;
pub mod roles;
pub mod tools;
pub mod volumes;
