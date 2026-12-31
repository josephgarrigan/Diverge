//! What a client can ask the civilization for.
//!
//! Each of these is one or more SCOPES — a request that opens one,
//! whatever channels either side needs inside it, and the answer that
//! comes back on channel `0`.
//!
//! | endpoint | scopes |
//! |----------|--------|
//! | [`agents`] | create an agent under a name; get one; delete one; send one a message; list them, narrowed; rename one; attach a tool to one and detach tools from one; tag one and untag one; make, get, list, delete, tag and untag the templates agents are made from; download files out of one, upload files into one, transfer files out of one; watch one's container whole |
//! | [`tools`] | make, get, list, delete, tag and untag the templates tools are made from; list the tools agents have, one per template and owner, narrowed, each with the agents that have it and its run; get one; tag one and untag one; watch a running one's container whole; download files out of one, upload files into one, transfer files out of one; run a command in one, open a terminal in one, reach its frontend and its API; read what one's container uses |
//! | [`providers`] | add a provider's record, get one, list them, edit one, delete a disabled one, enable one, disable one, tag one and untag one |
//! | [`civilizations`] | record a remote civilization, get one, list them, edit one, delete one, tag one and untag one |
//! | [`accounts`] | create an account — a name, a credential, or both — with its [authorizer](crate::civilization::authorizer); get one; list them, narrowed; delete one; change one; tag one and untag one |
//! | [`postgres`] | see which database containers are served, the civilization's own or a remote one, as the civilization is configured; list the container connections open through it; list the compartments those connections reach, get one, tag one and untag one, make one early, open a Postgres connection into one, and delete one |
//! | [`events`] | list the events — who sent what to whom through the civilization, a message, an MCP call or an MCP read, and how often — narrowed, the latest so many, and keep the list |
//! | [`images`] | ask whether an image can be supplied, and read it: its manifests, its blobs, its proof and its DIVERGE.md; push one to a provider, list the civilization's Stores and get one image of them |
//! | [`info`] | say what the civilization is: its version |
//! | [`logs`] | an agent's, a tool's and an account's log: read one, narrowed, and watch it; delete the oldest of any; how much disk they take |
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
//! | `4` | [`requests::list`] |
//! | `5` | [`agents::list`] |
//! | `6` | [`agents::rename`] |
//! | `7` | [`agents::tag`] |
//! | `8` | [`agents::untag`] |
//! | `9` | [`agents::templates::create`] |
//! | `10` | [`agents::templates::get`] |
//! | `11` | [`agents::templates::list`] |
//! | `12` | [`agents::templates::delete`] |
//! | `13` | [`agents::templates::tag`] |
//! | `14` | [`agents::templates::untag`] |
//! | `15` | [`requests::respond`] |
//! | `16` | [`identities::delete`] |
//! | `17` | [`agents::attach`] |
//! | `18` | [`agents::detach`] |
//! | `19` | [`tools::delete`] |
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
//! | `52` | unused |
//! | `53` | unused |
//! | `54` | unused |
//! | `55` | unused |
//! | `56` | unused |
//! | `57` | unused |
//! | `58` | unused |
//! | `59` | [`agents::download`] |
//! | `60` | [`agents::upload`] |
//! | `61` | [`agents::transfer`] |
//! | `62` | unused |
//! | `63` | unused |
//! | `64` | unused |
//! | `65` | unused |
//! | `66` | unused |
//! | `67` | unused |
//! | `68` | unused |
//! | `69` | unused |
//! | `70` | unused |
//! | `71` | unused |
//! | `72` | unused |
//! | `73` | unused |
//! | `74` | unused |
//! | `75` | unused |
//! | `76` | [`agents::filetree`] |
//! | `77` | unused |
//! | `78` | unused |
//! | `79` | [`postgres::get`] |
//! | `80` | [`postgres::list`] |
//! | `81` | unused |
//! | `82` | unused |
//! | `83` | [`civilizations::get`] |
//! | `84` | [`civilizations::list`] |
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
//! | `114` | [`logs::list`] |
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
//! | `125` | unused |
//! | `126` | [`identities::list`] |
//! | `127` | [`identities::tag`] |
//! | `128` | [`identities::login`] |
//! | `129` | [`identities::untag`] |
//! | `130` | [`civilizations::add`] |
//! | `131` | [`civilizations::edit`] |
//! | `132` | [`civilizations::delete`] |
//! | `133` | [`civilizations::tag`] |
//! | `134` | [`civilizations::untag`] |
//! | `135` | [`accounts::disconnect`] |
//! | `136` | [`providers::add`] |
//! | `137` | [`providers::edit`] |
//! | `138` | [`providers::delete`] |
//! | `139` | [`providers::enable`] |
//! | `140` | [`providers::disable`] |
//! | `141` | [`providers::tag`] |
//! | `142` | [`providers::untag`] |
//! | `143` | unused |
//! | `144` | unused |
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
//! | `157` | unused |
//! | `158` | unused |
//! | `159` | [`images::list`] |
//! | `160` | [`images::push`] |
//! | `161` | [`identities::get`] |
//! | `162` | [`images::get`] |
//! | `163` | [`images::delete`] |
//! | `164` | [`images::publish`] |
//! | `165` | unused |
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
//! | `185` | unused |
//! | `186` | unused |
//! | `187` | unused |
//! | `188` | unused |
//! | `189` | unused |
//! | `190` | unused |
//! | `191` | unused |
//! | `192` | unused |
//! | `193` | unused |
//! | `194` | unused |
//! | `195` | [`logs::accounts::delete`] |
//! | `196` | [`logs::tools::delete`] |
//! | `197` | [`logs::agents::delete`] |
//! | `198` | [`logs::size`] |
//!
//! One hundred and ninety-eight, so far, the value `110` standing empty
//! where an image's document was once its own request, `91` where a
//! tool template's tools were once deleted by a request of their
//! own, `103` to `108` where a vault's keys were once kept, `123`
//! where an agent once had a frontend, and every value a tool once
//! took as a record of its own, attached and detached by request, or
//! as another civilization's held here: `20` to `24`, `62` to
//! `64`, `77`, `101`, `102`, `116`, `119`, `121`, `146` to `156`,
//! `173`, `179`, `180`, `183` and `184`. A tool is one family now,
//! [`tools`], and it kept the values its requests had. `81` stands
//! empty where a tool was once served to a client over MCP, and `185`
//! to `194` where the agents an account held here, and this civilization's
//! agents as other civilizations held them, were once kept. `125`, `143`
//! and `144` stand empty where a provider's civilizations were once listed,
//! listened to and sent a message: a civilization dials another itself, and
//! nothing is carried between civilizations by a provider. `65` to `75`,
//! `78` and `158` stand empty where a provider's volumes were once kept,
//! and `157` where an image was once built. `165` stands
//! empty where the requests made of a party were once heard, and
//! answered, on one held listen. Every one of them carries the optional
//! member `relay` — see [`Relay`](crate::shared::relay::Relay) — by
//! which a civilization serves it on another civilization, as an account it holds
//! there, as a conduit; the member is taken out before the request
//! goes on, so it is never relayed twice. Every one carries the
//! optional member `justification` before it: why the command is being
//! run, for the caller's authorizer to read — see
//! [`authorizer`](crate::civilization::authorizer). Tags are handed out in the order scopes are defined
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
//! what the civilization answered: the variant, snake case, over its payload
//! — `{"found":…}` — and a bare variant the string alone —
//! `"not_found"`. The wire never carries this form; a download's
//! chunk writes its path and its size and not its body.
//!
//! # Who asks, and what they may
//!
//! Every request is asked by an [account](accounts) — the account
//! the connection dialed in as — or by a container, an agent's or a
//! tool's. Every one is put to the caller's
//! [authorizer](crate::civilization::authorizer) first: the account's own,
//! or that of the container's template. Every response has an
//! `Unauthorized` answer for a request the authorizer refused, an
//! `UnauthorizedWithMessage` for one it refused with a message, and an
//! `UnauthorizedWithError` for one it gave no answer to.
//!
//! # The wire is the provider's
//!
//! The header, the seven frame types, scopes and channels, and the
//! encode and decode contract are [`provider`](crate::provider)'s,
//! taken as they are; the civilization's tag table is its own, and a tag here
//! means nothing on the provider's wire, nor the other way round.

mod client_request;
mod hop;
mod refusal;

pub use client_request::*;

pub mod accounts;
pub mod agents;
pub mod civilizations;
pub mod events;
pub mod identities;
pub mod images;
pub mod info;
pub mod logs;
pub mod postgres;
pub mod providers;
pub mod requests;
pub mod tools;
