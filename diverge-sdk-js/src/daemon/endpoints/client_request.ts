// Every request a client can open a scope with.

import { jsonOf } from "../../wire/decode.js";

import * as agents_create from "./agents/create/client/request/index.js";
import * as agents_get from "./agents/get/client/request/index.js";
import * as agents_delete from "./agents/delete/client/request/index.js";
import * as agents_message from "./agents/message/client/request/index.js";
import * as agents_list from "./agents/list/client/request/index.js";
import * as agents_edit from "./agents/edit/client/request/index.js";
import * as agents_tag from "./agents/tag/client/request/index.js";
import * as agents_untag from "./agents/untag/client/request/index.js";
import * as agents_templates_create from "./agents/templates/create/client/request/index.js";
import * as agents_templates_get from "./agents/templates/get/client/request/index.js";
import * as agents_templates_list from "./agents/templates/list/client/request/index.js";
import * as agents_templates_delete from "./agents/templates/delete/client/request/index.js";
import * as agents_templates_tag from "./agents/templates/tag/client/request/index.js";
import * as agents_templates_untag from "./agents/templates/untag/client/request/index.js";
import * as tools_templates_create from "./tools/templates/create/client/request/index.js";
import * as tools_templates_get from "./tools/templates/get/client/request/index.js";
import * as tools_templates_list from "./tools/templates/list/client/request/index.js";
import * as tools_templates_delete from "./tools/templates/delete/client/request/index.js";
import * as tools_templates_tag from "./tools/templates/tag/client/request/index.js";
import * as tools_templates_untag from "./tools/templates/untag/client/request/index.js";
import * as providers_get from "./providers/get/client/request/index.js";
import * as providers_list from "./providers/list/client/request/index.js";
import * as accounts_create from "./accounts/create/client/request/index.js";
import * as accounts_get from "./accounts/get/client/request/index.js";
import * as accounts_list from "./accounts/list/client/request/index.js";
import * as accounts_delete from "./accounts/delete/client/request/index.js";
import * as accounts_edit from "./accounts/edit/client/request/index.js";
import * as accounts_tag from "./accounts/tag/client/request/index.js";
import * as accounts_untag from "./accounts/untag/client/request/index.js";
import * as roles_create from "./roles/create/client/request/index.js";
import * as roles_get from "./roles/get/client/request/index.js";
import * as roles_list from "./roles/list/client/request/index.js";
import * as roles_delete from "./roles/delete/client/request/index.js";
import * as roles_edit from "./roles/edit/client/request/index.js";
import * as roles_tag from "./roles/tag/client/request/index.js";
import * as roles_untag from "./roles/untag/client/request/index.js";
import * as agents_download from "./agents/download/client/request/index.js";
import * as agents_upload from "./agents/upload/client/request/index.js";
import * as agents_transfer from "./agents/transfer/client/request/index.js";
import * as volumes_create from "./volumes/create/client/request/index.js";
import * as volumes_get from "./volumes/get/client/request/index.js";
import * as volumes_list from "./volumes/list/client/request/index.js";
import * as volumes_delete from "./volumes/delete/client/request/index.js";
import * as volumes_edit from "./volumes/edit/client/request/index.js";
import * as volumes_tag from "./volumes/tag/client/request/index.js";
import * as volumes_untag from "./volumes/untag/client/request/index.js";
import * as volumes_stat from "./volumes/stat/client/request/index.js";
import * as volumes_download from "./volumes/download/client/request/index.js";
import * as volumes_upload from "./volumes/upload/client/request/index.js";
import * as volumes_transfer from "./volumes/transfer/client/request/index.js";
import * as agents_filetree from "./agents/filetree/client/request/index.js";
import * as volumes_filetree from "./volumes/filetree/client/request/index.js";
import * as postgres_get from "./postgres/get/client/request/index.js";
import * as postgres_list from "./postgres/list/client/request/index.js";
import * as tools_connect from "./tools/connect/client/request/index.js";
import * as daemons_get from "./daemons/get/client/request/index.js";
import * as daemons_list from "./daemons/list/client/request/index.js";
import * as tools_list from "./tools/list/client/request/index.js";
import * as tools_get from "./tools/get/client/request/index.js";
import * as tools_tag from "./tools/tag/client/request/index.js";
import * as tools_untag from "./tools/untag/client/request/index.js";
import * as tools_filetree from "./tools/filetree/client/request/index.js";
import * as tools_download from "./tools/download/client/request/index.js";
import * as tools_upload from "./tools/upload/client/request/index.js";
import * as tools_transfer from "./tools/transfer/client/request/index.js";
import * as events_list from "./events/list/client/request/index.js";
import * as info from "./info/client/request/index.js";
import * as logs from "./logs/client/request/index.js";
import * as agents_exec from "./agents/exec/client/request/index.js";
import * as tools_exec from "./tools/exec/client/request/index.js";
import * as agents_terminal from "./agents/terminal/client/request/index.js";
import * as tools_terminal from "./tools/terminal/client/request/index.js";
import * as tools_frontend from "./tools/frontend/client/request/index.js";
import * as agents_connect from "./agents/connect/client/request/index.js";
import * as providers_daemons_list from "./providers/daemons/list/client/request/index.js";
import * as identities_list from "./identities/list/client/request/index.js";
import * as identities_tag from "./identities/tag/client/request/index.js";
import * as identities_login from "./identities/login/client/request/index.js";
import * as identities_untag from "./identities/untag/client/request/index.js";
import * as daemons_add from "./daemons/add/client/request/index.js";
import * as daemons_edit from "./daemons/edit/client/request/index.js";
import * as daemons_delete from "./daemons/delete/client/request/index.js";
import * as daemons_tag from "./daemons/tag/client/request/index.js";
import * as daemons_untag from "./daemons/untag/client/request/index.js";
import * as accounts_disconnect from "./accounts/disconnect/client/request/index.js";
import * as providers_add from "./providers/add/client/request/index.js";
import * as providers_edit from "./providers/edit/client/request/index.js";
import * as providers_delete from "./providers/delete/client/request/index.js";
import * as providers_enable from "./providers/enable/client/request/index.js";
import * as providers_disable from "./providers/disable/client/request/index.js";
import * as providers_tag from "./providers/tag/client/request/index.js";
import * as providers_untag from "./providers/untag/client/request/index.js";
import * as providers_daemons_listen from "./providers/daemons/listen/client/request/index.js";
import * as providers_daemons_message from "./providers/daemons/message/client/request/index.js";
import * as images_read from "./images/read/client/request/index.js";
import * as images_build from "./images/build/client/request/index.js";
import * as volumes_fuse_serve from "./volumes/fuse_serve/client/request/index.js";
import * as images_list from "./images/list/client/request/index.js";
import * as images_push from "./images/push/client/request/index.js";
import * as identities_get from "./identities/get/client/request/index.js";
import * as images_get from "./images/get/client/request/index.js";
import * as images_delete from "./images/delete/client/request/index.js";
import * as images_publish from "./images/publish/client/request/index.js";
import * as requests_listen from "./requests/listen/client/request/index.js";
import * as requests_create from "./requests/create/client/request/index.js";
import * as images_merge from "./images/merge/client/request/index.js";
import * as postgres_compartments_list from "./postgres/compartments/list/client/request/index.js";
import * as postgres_compartments_get from "./postgres/compartments/get/client/request/index.js";
import * as postgres_compartments_tag from "./postgres/compartments/tag/client/request/index.js";
import * as postgres_compartments_untag from "./postgres/compartments/untag/client/request/index.js";
import * as postgres_compartments_delete from "./postgres/compartments/delete/client/request/index.js";
import * as postgres_compartments_create from "./postgres/compartments/create/client/request/index.js";
import * as postgres_compartments_connect from "./postgres/compartments/connect/client/request/index.js";
import * as agents_memory_usage from "./agents/memory_usage/client/request/index.js";
import * as agents_disk_usage from "./agents/disk_usage/client/request/index.js";
import * as tools_memory_usage from "./tools/memory_usage/client/request/index.js";
import * as tools_disk_usage from "./tools/disk_usage/client/request/index.js";
import * as tools_api from "./tools/api/client/request/index.js";

/**
 * The payload of a request frame, decoded: one variant per scope, in
 * tag order, each `{ kind, frame }` with `kind` the variant's name in
 * snake case and `frame` the request's own; plus `invalid`. This is
 * the only place the tag values meet: each request states its own in
 * its own module, and nothing else can see all of them at once — so
 * this is what the daemon's table of tags is a table OF, and what a
 * server dispatches on.
 *
 * DECODING CANNOT FAIL. A payload `decode` does not understand — an
 * unknown tag, a body that will not parse, no bytes at all — becomes
 * `invalid`, carrying the payload verbatim, rather than a failure, so
 * a server always has a request to answer and a malformed one is a
 * scope like any other: it finishes the scope over it with nothing in
 * front, which is already what the wire means by a request that could
 * not be served.
 */
export type ClientRequest =
  /** Tag `0`. Create an agent under a name. */
  | { readonly kind: "agents_create"; readonly frame: agents_create.Frame }
  /** Tag `1`. Get one agent. */
  | { readonly kind: "agents_get"; readonly frame: agents_get.Frame }
  /** Tag `2`. Delete an agent. */
  | { readonly kind: "agents_delete"; readonly frame: agents_delete.Frame }
  /** Tag `3`. Ask an agent something: a chat message, or a structured decision. */
  | { readonly kind: "agents_message"; readonly frame: agents_message.Frame }
  /** Tag `5`. List the caller's agents, narrowed, and keep the list. */
  | { readonly kind: "agents_list"; readonly frame: agents_list.Frame }
  /** Tag `6`. Change an agent. */
  | { readonly kind: "agents_edit"; readonly frame: agents_edit.Frame }
  /** Tag `7`. Put tags on an agent. */
  | { readonly kind: "agents_tag"; readonly frame: agents_tag.Frame }
  /** Tag `8`. Take tags off an agent. */
  | { readonly kind: "agents_untag"; readonly frame: agents_untag.Frame }
  /** Tag `9`. Make a template. */
  | { readonly kind: "agents_templates_create"; readonly frame: agents_templates_create.Frame }
  /** Tag `10`. Get one template by id. */
  | { readonly kind: "agents_templates_get"; readonly frame: agents_templates_get.Frame }
  /** Tag `11`. List the caller's templates, narrowed, and keep the list. */
  | { readonly kind: "agents_templates_list"; readonly frame: agents_templates_list.Frame }
  /** Tag `12`. Delete a template by id. */
  | { readonly kind: "agents_templates_delete"; readonly frame: agents_templates_delete.Frame }
  /** Tag `13`. Put tags on a template. */
  | { readonly kind: "agents_templates_tag"; readonly frame: agents_templates_tag.Frame }
  /** Tag `14`. Take tags off a template. */
  | { readonly kind: "agents_templates_untag"; readonly frame: agents_templates_untag.Frame }
  /** Tag `25`. Make a tool template. */
  | { readonly kind: "tools_templates_create"; readonly frame: tools_templates_create.Frame }
  /** Tag `26`. Get one tool template by id. */
  | { readonly kind: "tools_templates_get"; readonly frame: tools_templates_get.Frame }
  /** Tag `27`. List the caller's tool templates, narrowed, and keep the list. */
  | { readonly kind: "tools_templates_list"; readonly frame: tools_templates_list.Frame }
  /** Tag `28`. Delete a tool template by id. */
  | { readonly kind: "tools_templates_delete"; readonly frame: tools_templates_delete.Frame }
  /** Tag `29`. Put tags on a tool template. */
  | { readonly kind: "tools_templates_tag"; readonly frame: tools_templates_tag.Frame }
  /** Tag `30`. Take tags off a tool template. */
  | { readonly kind: "tools_templates_untag"; readonly frame: tools_templates_untag.Frame }
  /** Tag `32`. Get one provider. */
  | { readonly kind: "providers_get"; readonly frame: providers_get.Frame }
  /** Tag `33`. List the providers, narrowed. */
  | { readonly kind: "providers_list"; readonly frame: providers_list.Frame }
  /** Tag `45`. Create an account. */
  | { readonly kind: "accounts_create"; readonly frame: accounts_create.Frame }
  /** Tag `46`. Get one account. */
  | { readonly kind: "accounts_get"; readonly frame: accounts_get.Frame }
  /** Tag `47`. List the accounts, narrowed, and keep the list. */
  | { readonly kind: "accounts_list"; readonly frame: accounts_list.Frame }
  /** Tag `48`. Delete an account. */
  | { readonly kind: "accounts_delete"; readonly frame: accounts_delete.Frame }
  /** Tag `49`. Change an account. */
  | { readonly kind: "accounts_edit"; readonly frame: accounts_edit.Frame }
  /** Tag `50`. Put tags on an account. */
  | { readonly kind: "accounts_tag"; readonly frame: accounts_tag.Frame }
  /** Tag `51`. Take tags off an account. */
  | { readonly kind: "accounts_untag"; readonly frame: accounts_untag.Frame }
  /** Tag `52`. Create a role. */
  | { readonly kind: "roles_create"; readonly frame: roles_create.Frame }
  /** Tag `53`. Get one role. */
  | { readonly kind: "roles_get"; readonly frame: roles_get.Frame }
  /** Tag `54`. List the roles, narrowed, and keep the list. */
  | { readonly kind: "roles_list"; readonly frame: roles_list.Frame }
  /** Tag `55`. Delete a role. */
  | { readonly kind: "roles_delete"; readonly frame: roles_delete.Frame }
  /** Tag `56`. Change a role. */
  | { readonly kind: "roles_edit"; readonly frame: roles_edit.Frame }
  /** Tag `57`. Put tags on a role. */
  | { readonly kind: "roles_tag"; readonly frame: roles_tag.Frame }
  /** Tag `58`. Take tags off a role. */
  | { readonly kind: "roles_untag"; readonly frame: roles_untag.Frame }
  /** Tag `59`. Send the client files out of an agent's container. */
  | { readonly kind: "agents_download"; readonly frame: agents_download.Frame }
  /** Tag `60`. Put files into an agent's container. */
  | { readonly kind: "agents_upload"; readonly frame: agents_upload.Frame }
  /** Tag `61`. Copy files out of an agent's container elsewhere. */
  | { readonly kind: "agents_transfer"; readonly frame: agents_transfer.Frame }
  /** Tag `65`. Create a volume on a provider. */
  | { readonly kind: "volumes_create"; readonly frame: volumes_create.Frame }
  /** Tag `66`. Get one volume. */
  | { readonly kind: "volumes_get"; readonly frame: volumes_get.Frame }
  /** Tag `67`. List the volumes, narrowed. */
  | { readonly kind: "volumes_list"; readonly frame: volumes_list.Frame }
  /** Tag `68`. Delete a volume. */
  | { readonly kind: "volumes_delete"; readonly frame: volumes_delete.Frame }
  /** Tag `69`. Change a volume's size or mode. */
  | { readonly kind: "volumes_edit"; readonly frame: volumes_edit.Frame }
  /** Tag `70`. Put tags on a volume. */
  | { readonly kind: "volumes_tag"; readonly frame: volumes_tag.Frame }
  /** Tag `71`. Take tags off a volume. */
  | { readonly kind: "volumes_untag"; readonly frame: volumes_untag.Frame }
  /** Tag `72`. Walk a volume for its use and its hash. */
  | { readonly kind: "volumes_stat"; readonly frame: volumes_stat.Frame }
  /** Tag `73`. Send the client files out of a volume. */
  | { readonly kind: "volumes_download"; readonly frame: volumes_download.Frame }
  /** Tag `74`. Put files into a volume. */
  | { readonly kind: "volumes_upload"; readonly frame: volumes_upload.Frame }
  /** Tag `75`. Copy files out of a volume elsewhere. */
  | { readonly kind: "volumes_transfer"; readonly frame: volumes_transfer.Frame }
  /** Tag `76`. Watch an agent's container whole. */
  | { readonly kind: "agents_filetree"; readonly frame: agents_filetree.Frame }
  /** Tag `78`. See a volume's tree, once. */
  | { readonly kind: "volumes_filetree"; readonly frame: volumes_filetree.Frame }
  /** Tag `79`. Read which database the daemon serves. */
  | { readonly kind: "postgres_get"; readonly frame: postgres_get.Frame }
  /** Tag `80`. List the container connections open through the database. */
  | { readonly kind: "postgres_list"; readonly frame: postgres_list.Frame }
  /** Tag `81`. Connect to a tool, as a client or as another daemon. */
  | { readonly kind: "tools_connect"; readonly frame: tools_connect.Frame }
  /** Tag `83`. Get one daemon. */
  | { readonly kind: "daemons_get"; readonly frame: daemons_get.Frame }
  /** Tag `84`. List the remote daemons, narrowed. */
  | { readonly kind: "daemons_list"; readonly frame: daemons_list.Frame }
  /** Tag `89`. List the daemon's tools, narrowed. */
  | { readonly kind: "tools_list"; readonly frame: tools_list.Frame }
  /** Tag `90`. Get one tool. */
  | { readonly kind: "tools_get"; readonly frame: tools_get.Frame }
  /** Tag `92`. Put tags on a tool. */
  | { readonly kind: "tools_tag"; readonly frame: tools_tag.Frame }
  /** Tag `93`. Take tags off a tool. */
  | { readonly kind: "tools_untag"; readonly frame: tools_untag.Frame }
  /** Tag `94`. Watch a running tool's container whole. */
  | { readonly kind: "tools_filetree"; readonly frame: tools_filetree.Frame }
  /** Tag `95`. Download out of a running tool's container. */
  | { readonly kind: "tools_download"; readonly frame: tools_download.Frame }
  /** Tag `96`. Upload into a running tool's container. */
  | { readonly kind: "tools_upload"; readonly frame: tools_upload.Frame }
  /** Tag `97`. Transfer out of a running tool's container. */
  | { readonly kind: "tools_transfer"; readonly frame: tools_transfer.Frame }
  /** Tag `109`. List the events, narrowed, and keep the list. */
  | { readonly kind: "events_list"; readonly frame: events_list.Frame }
  /** Tag `111`. Say what the daemon is: its version. */
  | { readonly kind: "info"; readonly frame: info.Frame }
  /** Tag `114`. Read an agent's or a tool's log, and perhaps watch it. */
  | { readonly kind: "logs"; readonly frame: logs.Frame }
  /** Tag `115`. Run one command in an agent's container, its output streamed. */
  | { readonly kind: "agents_exec"; readonly frame: agents_exec.Frame }
  /** Tag `117`. Run one command in a tool's container, its output streamed. */
  | { readonly kind: "tools_exec"; readonly frame: tools_exec.Frame }
  /** Tag `118`. An interactive shell in an agent's container, on a terminal. */
  | { readonly kind: "agents_terminal"; readonly frame: agents_terminal.Frame }
  /** Tag `120`. An interactive shell in a tool's container, on a terminal. */
  | { readonly kind: "tools_terminal"; readonly frame: tools_terminal.Frame }
  /** Tag `122`. One HTTP request to a tool's frontend. */
  | { readonly kind: "tools_frontend"; readonly frame: tools_frontend.Frame }
  /** Tag `124`. MCP exchanges as an agent's own. */
  | { readonly kind: "agents_connect"; readonly frame: agents_connect.Frame }
  /** Tag `125`. Every identity announced on the connected providers, kept. */
  | { readonly kind: "providers_daemons_list"; readonly frame: providers_daemons_list.Frame }
  /** Tag `126`. The host's identities, each with its tags. */
  | { readonly kind: "identities_list"; readonly frame: identities_list.Frame }
  /** Tag `127`. Tags put on one of the host's identities. */
  | { readonly kind: "identities_tag"; readonly frame: identities_tag.Frame }
  /** Tag `128`. An identity signed in on the daemon's host. */
  | { readonly kind: "identities_login"; readonly frame: identities_login.Frame }
  /** Tag `129`. Tags taken off one of the host's identities. */
  | { readonly kind: "identities_untag"; readonly frame: identities_untag.Frame }
  /** Tag `130`. A remote daemon recorded. */
  | { readonly kind: "daemons_add"; readonly frame: daemons_add.Frame }
  /** Tag `131`. A remote daemon's record changed. */
  | { readonly kind: "daemons_edit"; readonly frame: daemons_edit.Frame }
  /** Tag `132`. A remote daemon's record deleted. */
  | { readonly kind: "daemons_delete"; readonly frame: daemons_delete.Frame }
  /** Tag `133`. Tags put on a remote daemon's record. */
  | { readonly kind: "daemons_tag"; readonly frame: daemons_tag.Frame }
  /** Tag `134`. Tags taken off a remote daemon's record. */
  | { readonly kind: "daemons_untag"; readonly frame: daemons_untag.Frame }
  /** Tag `135`. Every connection a client has as an account closed. */
  | { readonly kind: "accounts_disconnect"; readonly frame: accounts_disconnect.Frame }
  /** Tag `136`. A provider's record kept, and an outgoing one dialled. */
  | { readonly kind: "providers_add"; readonly frame: providers_add.Frame }
  /** Tag `137`. A provider's record changed. */
  | { readonly kind: "providers_edit"; readonly frame: providers_edit.Frame }
  /** Tag `138`. A disabled provider's record forgotten. */
  | { readonly kind: "providers_delete"; readonly frame: providers_delete.Frame }
  /** Tag `139`. A provider worked with again. */
  | { readonly kind: "providers_enable"; readonly frame: providers_enable.Frame }
  /** Tag `140`. A provider no longer worked with, its runs taken down. */
  | { readonly kind: "providers_disable"; readonly frame: providers_disable.Frame }
  /** Tag `141`. Tags put on a provider's record. */
  | { readonly kind: "providers_tag"; readonly frame: providers_tag.Frame }
  /** Tag `142`. Tags taken off a provider's record. */
  | { readonly kind: "providers_untag"; readonly frame: providers_untag.Frame }
  /** Tag `143`. The messages sent to the daemon, as they come. */
  | { readonly kind: "providers_daemons_listen"; readonly frame: providers_daemons_listen.Frame }
  /** Tag `144`. One direct message, through a provider the daemon chooses. */
  | { readonly kind: "providers_daemons_message"; readonly frame: providers_daemons_message.Frame }
  /** Tag `145`. Whether the daemon can supply an image, and its parts. */
  | { readonly kind: "images_read"; readonly frame: images_read.Frame }
  /** Tag `157`. Build an image on a provider, from a Containerfile. */
  | { readonly kind: "images_build"; readonly frame: images_build.Frame }
  /** Tag `158`. Serve a volume over FUSE, through the daemon. */
  | { readonly kind: "volumes_fuse_serve"; readonly frame: volumes_fuse_serve.Frame }
  /** Tag `159`. List the images in the daemon's Stores. */
  | { readonly kind: "images_list"; readonly frame: images_list.Frame }
  /** Tag `160`. Push an image into the daemon's Store on a provider. */
  | { readonly kind: "images_push"; readonly frame: images_push.Frame }
  /** Tag `161`. Get one of the host's identities, with its tags. */
  | { readonly kind: "identities_get"; readonly frame: identities_get.Frame }
  /** Tag `162`. Get one image in a Store of the daemon's. */
  | { readonly kind: "images_get"; readonly frame: images_get.Frame }
  /** Tag `163`. Delete an image in a Store of the daemon's, or some of its platforms. */
  | { readonly kind: "images_delete"; readonly frame: images_delete.Frame }
  /** Tag `164`. Publish one or more images to a registry as one image. */
  | { readonly kind: "images_publish"; readonly frame: images_publish.Frame }
  /** Tag `165`. Hear the requests made of the caller, and answer them. */
  | { readonly kind: "requests_listen"; readonly frame: requests_listen.Frame }
  /** Tag `166`. Make a request of others, and wait for its answer. */
  | { readonly kind: "requests_create"; readonly frame: requests_create.Frame }
  /** Tag `167`. Make one image of one or more, in the daemon's Store on a provider. */
  | { readonly kind: "images_merge"; readonly frame: images_merge.Frame }
  /** Tag `168`. List the database's compartments, narrowed. */
  | { readonly kind: "postgres_compartments_list"; readonly frame: postgres_compartments_list.Frame }
  /** Tag `169`. Get one compartment. */
  | { readonly kind: "postgres_compartments_get"; readonly frame: postgres_compartments_get.Frame }
  /** Tag `170`. Put tags on a compartment. */
  | { readonly kind: "postgres_compartments_tag"; readonly frame: postgres_compartments_tag.Frame }
  /** Tag `171`. Take tags off a compartment. */
  | { readonly kind: "postgres_compartments_untag"; readonly frame: postgres_compartments_untag.Frame }
  /** Tag `172`. Delete a compartment. */
  | { readonly kind: "postgres_compartments_delete"; readonly frame: postgres_compartments_delete.Frame }
  /** Tag `175`. Make a compartment before any connection has. */
  | { readonly kind: "postgres_compartments_create"; readonly frame: postgres_compartments_create.Frame }
  /** Tag `176`. One Postgres connection into a compartment. */
  | { readonly kind: "postgres_compartments_connect"; readonly frame: postgres_compartments_connect.Frame }
  /** Tag `177`. How much memory an agent's container is using. */
  | { readonly kind: "agents_memory_usage"; readonly frame: agents_memory_usage.Frame }
  /** Tag `178`. How much of its own disk an agent's container is using. */
  | { readonly kind: "agents_disk_usage"; readonly frame: agents_disk_usage.Frame }
  /** Tag `181`. How much memory a tool's container is using. */
  | { readonly kind: "tools_memory_usage"; readonly frame: tools_memory_usage.Frame }
  /** Tag `182`. How much of its own disk a tool's container is using. */
  | { readonly kind: "tools_disk_usage"; readonly frame: tools_disk_usage.Frame }
  /** Tag `174`. One HTTP request to a tool's API. */
  | { readonly kind: "tools_api"; readonly frame: tools_api.Frame }
  /** No tag of its own: what a payload becomes when no other variant can be made of it, carried verbatim. */
  | { readonly kind: "invalid"; readonly bytes: Uint8Array };

/** One row of the table: the tag, the kind, the request's path, and its module. */
interface Row {
  readonly tag: number;
  readonly kind: ClientRequest["kind"];
  readonly path: string;
  readonly request: { readonly Frame: { parse(value: unknown): unknown }; encode(frame: never): Uint8Array };
}

/** The table, in tag order. */
const TABLE: readonly Row[] = [
  { tag: 0, kind: "agents_create", path: "agents/create", request: agents_create },
  { tag: 1, kind: "agents_get", path: "agents/get", request: agents_get },
  { tag: 2, kind: "agents_delete", path: "agents/delete", request: agents_delete },
  { tag: 3, kind: "agents_message", path: "agents/message", request: agents_message },
  { tag: 5, kind: "agents_list", path: "agents/list", request: agents_list },
  { tag: 6, kind: "agents_edit", path: "agents/edit", request: agents_edit },
  { tag: 7, kind: "agents_tag", path: "agents/tag", request: agents_tag },
  { tag: 8, kind: "agents_untag", path: "agents/untag", request: agents_untag },
  { tag: 9, kind: "agents_templates_create", path: "agents/templates/create", request: agents_templates_create },
  { tag: 10, kind: "agents_templates_get", path: "agents/templates/get", request: agents_templates_get },
  { tag: 11, kind: "agents_templates_list", path: "agents/templates/list", request: agents_templates_list },
  { tag: 12, kind: "agents_templates_delete", path: "agents/templates/delete", request: agents_templates_delete },
  { tag: 13, kind: "agents_templates_tag", path: "agents/templates/tag", request: agents_templates_tag },
  { tag: 14, kind: "agents_templates_untag", path: "agents/templates/untag", request: agents_templates_untag },
  { tag: 25, kind: "tools_templates_create", path: "tools/templates/create", request: tools_templates_create },
  { tag: 26, kind: "tools_templates_get", path: "tools/templates/get", request: tools_templates_get },
  { tag: 27, kind: "tools_templates_list", path: "tools/templates/list", request: tools_templates_list },
  { tag: 28, kind: "tools_templates_delete", path: "tools/templates/delete", request: tools_templates_delete },
  { tag: 29, kind: "tools_templates_tag", path: "tools/templates/tag", request: tools_templates_tag },
  { tag: 30, kind: "tools_templates_untag", path: "tools/templates/untag", request: tools_templates_untag },
  { tag: 32, kind: "providers_get", path: "providers/get", request: providers_get },
  { tag: 33, kind: "providers_list", path: "providers/list", request: providers_list },
  { tag: 45, kind: "accounts_create", path: "accounts/create", request: accounts_create },
  { tag: 46, kind: "accounts_get", path: "accounts/get", request: accounts_get },
  { tag: 47, kind: "accounts_list", path: "accounts/list", request: accounts_list },
  { tag: 48, kind: "accounts_delete", path: "accounts/delete", request: accounts_delete },
  { tag: 49, kind: "accounts_edit", path: "accounts/edit", request: accounts_edit },
  { tag: 50, kind: "accounts_tag", path: "accounts/tag", request: accounts_tag },
  { tag: 51, kind: "accounts_untag", path: "accounts/untag", request: accounts_untag },
  { tag: 52, kind: "roles_create", path: "roles/create", request: roles_create },
  { tag: 53, kind: "roles_get", path: "roles/get", request: roles_get },
  { tag: 54, kind: "roles_list", path: "roles/list", request: roles_list },
  { tag: 55, kind: "roles_delete", path: "roles/delete", request: roles_delete },
  { tag: 56, kind: "roles_edit", path: "roles/edit", request: roles_edit },
  { tag: 57, kind: "roles_tag", path: "roles/tag", request: roles_tag },
  { tag: 58, kind: "roles_untag", path: "roles/untag", request: roles_untag },
  { tag: 59, kind: "agents_download", path: "agents/download", request: agents_download },
  { tag: 60, kind: "agents_upload", path: "agents/upload", request: agents_upload },
  { tag: 61, kind: "agents_transfer", path: "agents/transfer", request: agents_transfer },
  { tag: 65, kind: "volumes_create", path: "volumes/create", request: volumes_create },
  { tag: 66, kind: "volumes_get", path: "volumes/get", request: volumes_get },
  { tag: 67, kind: "volumes_list", path: "volumes/list", request: volumes_list },
  { tag: 68, kind: "volumes_delete", path: "volumes/delete", request: volumes_delete },
  { tag: 69, kind: "volumes_edit", path: "volumes/edit", request: volumes_edit },
  { tag: 70, kind: "volumes_tag", path: "volumes/tag", request: volumes_tag },
  { tag: 71, kind: "volumes_untag", path: "volumes/untag", request: volumes_untag },
  { tag: 72, kind: "volumes_stat", path: "volumes/stat", request: volumes_stat },
  { tag: 73, kind: "volumes_download", path: "volumes/download", request: volumes_download },
  { tag: 74, kind: "volumes_upload", path: "volumes/upload", request: volumes_upload },
  { tag: 75, kind: "volumes_transfer", path: "volumes/transfer", request: volumes_transfer },
  { tag: 76, kind: "agents_filetree", path: "agents/filetree", request: agents_filetree },
  { tag: 78, kind: "volumes_filetree", path: "volumes/filetree", request: volumes_filetree },
  { tag: 79, kind: "postgres_get", path: "postgres/get", request: postgres_get },
  { tag: 80, kind: "postgres_list", path: "postgres/list", request: postgres_list },
  { tag: 81, kind: "tools_connect", path: "tools/connect", request: tools_connect },
  { tag: 83, kind: "daemons_get", path: "daemons/get", request: daemons_get },
  { tag: 84, kind: "daemons_list", path: "daemons/list", request: daemons_list },
  { tag: 89, kind: "tools_list", path: "tools/list", request: tools_list },
  { tag: 90, kind: "tools_get", path: "tools/get", request: tools_get },
  { tag: 92, kind: "tools_tag", path: "tools/tag", request: tools_tag },
  { tag: 93, kind: "tools_untag", path: "tools/untag", request: tools_untag },
  { tag: 94, kind: "tools_filetree", path: "tools/filetree", request: tools_filetree },
  { tag: 95, kind: "tools_download", path: "tools/download", request: tools_download },
  { tag: 96, kind: "tools_upload", path: "tools/upload", request: tools_upload },
  { tag: 97, kind: "tools_transfer", path: "tools/transfer", request: tools_transfer },
  { tag: 109, kind: "events_list", path: "events/list", request: events_list },
  { tag: 111, kind: "info", path: "info", request: info },
  { tag: 114, kind: "logs", path: "logs", request: logs },
  { tag: 115, kind: "agents_exec", path: "agents/exec", request: agents_exec },
  { tag: 117, kind: "tools_exec", path: "tools/exec", request: tools_exec },
  { tag: 118, kind: "agents_terminal", path: "agents/terminal", request: agents_terminal },
  { tag: 120, kind: "tools_terminal", path: "tools/terminal", request: tools_terminal },
  { tag: 122, kind: "tools_frontend", path: "tools/frontend", request: tools_frontend },
  { tag: 124, kind: "agents_connect", path: "agents/connect", request: agents_connect },
  { tag: 125, kind: "providers_daemons_list", path: "providers/daemons/list", request: providers_daemons_list },
  { tag: 126, kind: "identities_list", path: "identities/list", request: identities_list },
  { tag: 127, kind: "identities_tag", path: "identities/tag", request: identities_tag },
  { tag: 128, kind: "identities_login", path: "identities/login", request: identities_login },
  { tag: 129, kind: "identities_untag", path: "identities/untag", request: identities_untag },
  { tag: 130, kind: "daemons_add", path: "daemons/add", request: daemons_add },
  { tag: 131, kind: "daemons_edit", path: "daemons/edit", request: daemons_edit },
  { tag: 132, kind: "daemons_delete", path: "daemons/delete", request: daemons_delete },
  { tag: 133, kind: "daemons_tag", path: "daemons/tag", request: daemons_tag },
  { tag: 134, kind: "daemons_untag", path: "daemons/untag", request: daemons_untag },
  { tag: 135, kind: "accounts_disconnect", path: "accounts/disconnect", request: accounts_disconnect },
  { tag: 136, kind: "providers_add", path: "providers/add", request: providers_add },
  { tag: 137, kind: "providers_edit", path: "providers/edit", request: providers_edit },
  { tag: 138, kind: "providers_delete", path: "providers/delete", request: providers_delete },
  { tag: 139, kind: "providers_enable", path: "providers/enable", request: providers_enable },
  { tag: 140, kind: "providers_disable", path: "providers/disable", request: providers_disable },
  { tag: 141, kind: "providers_tag", path: "providers/tag", request: providers_tag },
  { tag: 142, kind: "providers_untag", path: "providers/untag", request: providers_untag },
  { tag: 143, kind: "providers_daemons_listen", path: "providers/daemons/listen", request: providers_daemons_listen },
  { tag: 144, kind: "providers_daemons_message", path: "providers/daemons/message", request: providers_daemons_message },
  { tag: 145, kind: "images_read", path: "images/read", request: images_read },
  { tag: 157, kind: "images_build", path: "images/build", request: images_build },
  { tag: 158, kind: "volumes_fuse_serve", path: "volumes/fuse_serve", request: volumes_fuse_serve },
  { tag: 159, kind: "images_list", path: "images/list", request: images_list },
  { tag: 160, kind: "images_push", path: "images/push", request: images_push },
  { tag: 161, kind: "identities_get", path: "identities/get", request: identities_get },
  { tag: 162, kind: "images_get", path: "images/get", request: images_get },
  { tag: 163, kind: "images_delete", path: "images/delete", request: images_delete },
  { tag: 164, kind: "images_publish", path: "images/publish", request: images_publish },
  { tag: 165, kind: "requests_listen", path: "requests/listen", request: requests_listen },
  { tag: 166, kind: "requests_create", path: "requests/create", request: requests_create },
  { tag: 167, kind: "images_merge", path: "images/merge", request: images_merge },
  { tag: 168, kind: "postgres_compartments_list", path: "postgres/compartments/list", request: postgres_compartments_list },
  { tag: 169, kind: "postgres_compartments_get", path: "postgres/compartments/get", request: postgres_compartments_get },
  { tag: 170, kind: "postgres_compartments_tag", path: "postgres/compartments/tag", request: postgres_compartments_tag },
  { tag: 171, kind: "postgres_compartments_untag", path: "postgres/compartments/untag", request: postgres_compartments_untag },
  { tag: 172, kind: "postgres_compartments_delete", path: "postgres/compartments/delete", request: postgres_compartments_delete },
  { tag: 175, kind: "postgres_compartments_create", path: "postgres/compartments/create", request: postgres_compartments_create },
  { tag: 176, kind: "postgres_compartments_connect", path: "postgres/compartments/connect", request: postgres_compartments_connect },
  { tag: 177, kind: "agents_memory_usage", path: "agents/memory_usage", request: agents_memory_usage },
  { tag: 178, kind: "agents_disk_usage", path: "agents/disk_usage", request: agents_disk_usage },
  { tag: 181, kind: "tools_memory_usage", path: "tools/memory_usage", request: tools_memory_usage },
  { tag: 182, kind: "tools_disk_usage", path: "tools/disk_usage", request: tools_disk_usage },
  { tag: 174, kind: "tools_api", path: "tools/api", request: tools_api },
];

const BY_TAG = new Map(TABLE.map((row) => [row.tag, row]));
const BY_KIND = new Map(TABLE.map((row) => [row.kind, row]));
const BY_PATH = new Map(TABLE.map((row) => [row.path, row]));

/**
 * The request a payload is: its tag picks the variant, and the rest
 * parses as that request's JSON. Never throws: anything else is
 * `invalid`.
 */
export function decode(bytes: Uint8Array): ClientRequest {
  const row = bytes.length === 0 ? undefined : BY_TAG.get(bytes[0] as number);
  if (row === undefined) {
    return { kind: "invalid", bytes };
  }
  try {
    return { kind: row.kind, frame: row.request.Frame.parse(jsonOf(bytes.subarray(1))) } as ClientRequest;
  } catch {
    return { kind: "invalid", bytes };
  }
}

/** The payload a request is: its tag and its JSON, or, for `invalid`, the bytes it carries. */
export function encode(request: ClientRequest): Uint8Array {
  if (request.kind === "invalid") {
    return request.bytes;
  }
  return (BY_KIND.get(request.kind) as Row).request.encode(request.frame as never);
}

/**
 * The tag of the request `path` names: the request's name as a client
 * writes it on a command line, the family and the endpoint joined by
 * `/` — `agents/create`, `tools/templates/list`, `daemons/add` — which
 * is the module path of the endpoint, slashed. `undefined` for a name
 * that is no request.
 */
export function tag(path: string): number | undefined {
  return BY_PATH.get(path)?.tag;
}

/** The request's name, as `tag` reads it; an invalid request has none and is the empty string. */
export function path(request: ClientRequest): string {
  return request.kind === "invalid" ? "" : (BY_KIND.get(request.kind) as Row).path;
}
