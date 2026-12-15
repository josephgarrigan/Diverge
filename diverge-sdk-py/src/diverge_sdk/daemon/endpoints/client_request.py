"""Every request a client can open a scope with."""

from __future__ import annotations

import importlib
from dataclasses import dataclass, field
from types import ModuleType
from typing import Any, Literal

from diverge_sdk.shared import error as shared_error

__all__ = ["ClientRequest", "Kind", "decode", "encode", "tag", "request_module"]

Kind = Literal[
    "agents_create",
    "agents_get",
    "agents_delete",
    "agents_message",
    "agents_list",
    "agents_edit",
    "agents_tag",
    "agents_untag",
    "agents_templates_create",
    "agents_templates_get",
    "agents_templates_list",
    "agents_templates_delete",
    "agents_templates_tag",
    "agents_templates_untag",
    "tools_templates_create",
    "tools_templates_get",
    "tools_templates_list",
    "tools_templates_delete",
    "tools_templates_tag",
    "tools_templates_untag",
    "providers_get",
    "providers_list",
    "accounts_create",
    "accounts_get",
    "accounts_list",
    "accounts_delete",
    "accounts_edit",
    "accounts_tag",
    "accounts_untag",
    "roles_create",
    "roles_get",
    "roles_list",
    "roles_delete",
    "roles_edit",
    "roles_tag",
    "roles_untag",
    "agents_download",
    "agents_upload",
    "agents_transfer",
    "volumes_create",
    "volumes_get",
    "volumes_list",
    "volumes_delete",
    "volumes_edit",
    "volumes_tag",
    "volumes_untag",
    "volumes_stat",
    "volumes_download",
    "volumes_upload",
    "volumes_transfer",
    "agents_filetree",
    "volumes_filetree",
    "postgres_get",
    "postgres_list",
    "tools_connect",
    "daemons_get",
    "daemons_list",
    "tools_list",
    "tools_get",
    "tools_tag",
    "tools_untag",
    "tools_filetree",
    "tools_download",
    "tools_upload",
    "tools_transfer",
    "events_list",
    "info",
    "logs",
    "agents_exec",
    "tools_exec",
    "agents_terminal",
    "tools_terminal",
    "tools_frontend",
    "agents_connect",
    "providers_daemons_list",
    "identities_list",
    "identities_tag",
    "identities_login",
    "identities_untag",
    "daemons_add",
    "daemons_edit",
    "daemons_delete",
    "daemons_tag",
    "daemons_untag",
    "accounts_disconnect",
    "providers_add",
    "providers_edit",
    "providers_delete",
    "providers_enable",
    "providers_disable",
    "providers_tag",
    "providers_untag",
    "providers_daemons_listen",
    "providers_daemons_message",
    "images_read",
    "images_build",
    "volumes_fuse_serve",
    "images_list",
    "images_push",
    "identities_get",
    "images_get",
    "images_delete",
    "images_publish",
    "requests_listen",
    "requests_create",
    "images_merge",
    "postgres_compartments_list",
    "postgres_compartments_get",
    "postgres_compartments_tag",
    "postgres_compartments_untag",
    "postgres_compartments_delete",
    "postgres_compartments_create",
    "postgres_compartments_connect",
    "agents_memory_usage",
    "agents_disk_usage",
    "tools_memory_usage",
    "tools_disk_usage",
    "tools_api",
    "invalid",
]
"""Which request a `ClientRequest` is: the Rust's variant, snake case.

- `agents_create`: Tag `0`. Create an agent under a name.
- `agents_get`: Tag `1`. Get one agent.
- `agents_delete`: Tag `2`. Delete an agent.
- `agents_message`: Tag `3`. Ask an agent something: a chat message, or a structured decision.
- `agents_list`: Tag `5`. List the caller's agents, narrowed, and keep the list.
- `agents_edit`: Tag `6`. Change an agent.
- `agents_tag`: Tag `7`. Put tags on an agent.
- `agents_untag`: Tag `8`. Take tags off an agent.
- `agents_templates_create`: Tag `9`. Make a template.
- `agents_templates_get`: Tag `10`. Get one template by id.
- `agents_templates_list`: Tag `11`. List the caller's templates, narrowed, and keep the list.
- `agents_templates_delete`: Tag `12`. Delete a template by id.
- `agents_templates_tag`: Tag `13`. Put tags on a template.
- `agents_templates_untag`: Tag `14`. Take tags off a template.
- `tools_templates_create`: Tag `25`. Make a tool template.
- `tools_templates_get`: Tag `26`. Get one tool template by id.
- `tools_templates_list`: Tag `27`. List the caller's tool templates, narrowed, and keep the list.
- `tools_templates_delete`: Tag `28`. Delete a tool template by id.
- `tools_templates_tag`: Tag `29`. Put tags on a tool template.
- `tools_templates_untag`: Tag `30`. Take tags off a tool template.
- `providers_get`: Tag `32`. Get one provider.
- `providers_list`: Tag `33`. List the providers, narrowed.
- `accounts_create`: Tag `45`. Create an account.
- `accounts_get`: Tag `46`. Get one account.
- `accounts_list`: Tag `47`. List the accounts, narrowed, and keep the list.
- `accounts_delete`: Tag `48`. Delete an account.
- `accounts_edit`: Tag `49`. Change an account.
- `accounts_tag`: Tag `50`. Put tags on an account.
- `accounts_untag`: Tag `51`. Take tags off an account.
- `roles_create`: Tag `52`. Create a role.
- `roles_get`: Tag `53`. Get one role.
- `roles_list`: Tag `54`. List the roles, narrowed, and keep the list.
- `roles_delete`: Tag `55`. Delete a role.
- `roles_edit`: Tag `56`. Change a role.
- `roles_tag`: Tag `57`. Put tags on a role.
- `roles_untag`: Tag `58`. Take tags off a role.
- `agents_download`: Tag `59`. Send the client files out of an agent's container.
- `agents_upload`: Tag `60`. Put files into an agent's container.
- `agents_transfer`: Tag `61`. Copy files out of an agent's container elsewhere.
- `volumes_create`: Tag `65`. Create a volume on a provider.
- `volumes_get`: Tag `66`. Get one volume.
- `volumes_list`: Tag `67`. List the volumes, narrowed.
- `volumes_delete`: Tag `68`. Delete a volume.
- `volumes_edit`: Tag `69`. Change a volume's size or mode.
- `volumes_tag`: Tag `70`. Put tags on a volume.
- `volumes_untag`: Tag `71`. Take tags off a volume.
- `volumes_stat`: Tag `72`. Walk a volume for its use and its hash.
- `volumes_download`: Tag `73`. Send the client files out of a volume.
- `volumes_upload`: Tag `74`. Put files into a volume.
- `volumes_transfer`: Tag `75`. Copy files out of a volume elsewhere.
- `agents_filetree`: Tag `76`. Watch an agent's container whole.
- `volumes_filetree`: Tag `78`. See a volume's tree, once.
- `postgres_get`: Tag `79`. Read which database the daemon serves.
- `postgres_list`: Tag `80`. List the container connections open through the database.
- `tools_connect`: Tag `81`. Connect to a tool, as a client or as another daemon.
- `daemons_get`: Tag `83`. Get one daemon.
- `daemons_list`: Tag `84`. List the remote daemons, narrowed.
- `tools_list`: Tag `89`. List the daemon's tools, narrowed.
- `tools_get`: Tag `90`. Get one tool.
- `tools_tag`: Tag `92`. Put tags on a tool.
- `tools_untag`: Tag `93`. Take tags off a tool.
- `tools_filetree`: Tag `94`. Watch a running tool's container whole.
- `tools_download`: Tag `95`. Download out of a running tool's container.
- `tools_upload`: Tag `96`. Upload into a running tool's container.
- `tools_transfer`: Tag `97`. Transfer out of a running tool's container.
- `events_list`: Tag `109`. List the events, narrowed, and keep the list.
- `info`: Tag `111`. Say what the daemon is: its version.
- `logs`: Tag `114`. Read an agent's or a tool's log, and perhaps watch it.
- `agents_exec`: Tag `115`. Run one command in an agent's container, its output streamed.
- `tools_exec`: Tag `117`. Run one command in a tool's container, its output streamed.
- `agents_terminal`: Tag `118`. An interactive shell in an agent's container, on a terminal.
- `tools_terminal`: Tag `120`. An interactive shell in a tool's container, on a terminal.
- `tools_frontend`: Tag `122`. One HTTP request to a tool's frontend.
- `agents_connect`: Tag `124`. MCP exchanges as an agent's own.
- `providers_daemons_list`: Tag `125`. Every identity announced on the connected providers, kept.
- `identities_list`: Tag `126`. The host's identities, each with its tags.
- `identities_tag`: Tag `127`. Tags put on one of the host's identities.
- `identities_login`: Tag `128`. An identity signed in on the daemon's host.
- `identities_untag`: Tag `129`. Tags taken off one of the host's identities.
- `daemons_add`: Tag `130`. A remote daemon recorded.
- `daemons_edit`: Tag `131`. A remote daemon's record changed.
- `daemons_delete`: Tag `132`. A remote daemon's record deleted.
- `daemons_tag`: Tag `133`. Tags put on a remote daemon's record.
- `daemons_untag`: Tag `134`. Tags taken off a remote daemon's record.
- `accounts_disconnect`: Tag `135`. Every connection a client has as an account closed.
- `providers_add`: Tag `136`. A provider's record kept, and an outgoing one dialled.
- `providers_edit`: Tag `137`. A provider's record changed.
- `providers_delete`: Tag `138`. A disabled provider's record forgotten.
- `providers_enable`: Tag `139`. A provider worked with again.
- `providers_disable`: Tag `140`. A provider no longer worked with, its runs taken down.
- `providers_tag`: Tag `141`. Tags put on a provider's record.
- `providers_untag`: Tag `142`. Tags taken off a provider's record.
- `providers_daemons_listen`: Tag `143`. The messages sent to the daemon, as they come.
- `providers_daemons_message`: Tag `144`. One direct message, through a provider the daemon chooses.
- `images_read`: Tag `145`. Whether the daemon can supply an image, and its parts.
- `images_build`: Tag `157`. Build an image on a provider, from a Containerfile.
- `volumes_fuse_serve`: Tag `158`. Serve a volume over FUSE, through the daemon.
- `images_list`: Tag `159`. List the images in the daemon's Stores.
- `images_push`: Tag `160`. Push an image into the daemon's Store on a provider.
- `identities_get`: Tag `161`. Get one of the host's identities, with its tags.
- `images_get`: Tag `162`. Get one image in a Store of the daemon's.
- `images_delete`: Tag `163`. Delete an image in a Store of the daemon's, or some of its platforms.
- `images_publish`: Tag `164`. Publish one or more images to a registry as one image.
- `requests_listen`: Tag `165`. Hear the requests made of the caller, and answer them.
- `requests_create`: Tag `166`. Make a request of others, and wait for its answer.
- `images_merge`: Tag `167`. Make one image of one or more, in the daemon's Store on a provider.
- `postgres_compartments_list`: Tag `168`. List the database's compartments, narrowed.
- `postgres_compartments_get`: Tag `169`. Get one compartment.
- `postgres_compartments_tag`: Tag `170`. Put tags on a compartment.
- `postgres_compartments_untag`: Tag `171`. Take tags off a compartment.
- `postgres_compartments_delete`: Tag `172`. Delete a compartment.
- `postgres_compartments_create`: Tag `175`. Make a compartment before any connection has.
- `postgres_compartments_connect`: Tag `176`. One Postgres connection into a compartment.
- `agents_memory_usage`: Tag `177`. How much memory an agent's container is using.
- `agents_disk_usage`: Tag `178`. How much of its own disk an agent's container is using.
- `tools_memory_usage`: Tag `181`. How much memory a tool's container is using.
- `tools_disk_usage`: Tag `182`. How much of its own disk a tool's container is using.
- `tools_api`: Tag `174`. One HTTP request to a tool's API.
- `invalid`: no tag of its own. It is not a request a client sends; it
  is what a request BECOMES when the daemon cannot make one of the
  others out of it, so it carries the payload verbatim and encodes back
  to exactly those bytes. The daemon finishes the scope over it with
  nothing in front."""


@dataclass(frozen=True)
class _Row:
    """One row of the table in `daemon.endpoints`."""

    tag: int
    kind: str
    path: str
    display: str
    module: str


_TABLE: tuple[_Row, ...] = (
    _Row(0, "agents_create", "agents/create", "agents create", "diverge_sdk.daemon.endpoints.agents.create"),
    _Row(1, "agents_get", "agents/get", "agents get", "diverge_sdk.daemon.endpoints.agents.get"),
    _Row(2, "agents_delete", "agents/delete", "agents delete", "diverge_sdk.daemon.endpoints.agents.delete"),
    _Row(3, "agents_message", "agents/message", "agents message", "diverge_sdk.daemon.endpoints.agents.message"),
    _Row(5, "agents_list", "agents/list", "agents list", "diverge_sdk.daemon.endpoints.agents.list"),
    _Row(6, "agents_edit", "agents/edit", "agents edit", "diverge_sdk.daemon.endpoints.agents.edit"),
    _Row(7, "agents_tag", "agents/tag", "agents tag", "diverge_sdk.daemon.endpoints.agents.tag"),
    _Row(8, "agents_untag", "agents/untag", "agents untag", "diverge_sdk.daemon.endpoints.agents.untag"),
    _Row(9, "agents_templates_create", "agents/templates/create", "agents templates create", "diverge_sdk.daemon.endpoints.agents.templates.create"),
    _Row(10, "agents_templates_get", "agents/templates/get", "agents templates get", "diverge_sdk.daemon.endpoints.agents.templates.get"),
    _Row(11, "agents_templates_list", "agents/templates/list", "agents templates list", "diverge_sdk.daemon.endpoints.agents.templates.list"),
    _Row(12, "agents_templates_delete", "agents/templates/delete", "agents templates delete", "diverge_sdk.daemon.endpoints.agents.templates.delete"),
    _Row(13, "agents_templates_tag", "agents/templates/tag", "agents templates tag", "diverge_sdk.daemon.endpoints.agents.templates.tag"),
    _Row(14, "agents_templates_untag", "agents/templates/untag", "agents templates untag", "diverge_sdk.daemon.endpoints.agents.templates.untag"),
    _Row(25, "tools_templates_create", "tools/templates/create", "tools templates create", "diverge_sdk.daemon.endpoints.tools.templates.create"),
    _Row(26, "tools_templates_get", "tools/templates/get", "tools templates get", "diverge_sdk.daemon.endpoints.tools.templates.get"),
    _Row(27, "tools_templates_list", "tools/templates/list", "tools templates list", "diverge_sdk.daemon.endpoints.tools.templates.list"),
    _Row(28, "tools_templates_delete", "tools/templates/delete", "tools templates delete", "diverge_sdk.daemon.endpoints.tools.templates.delete"),
    _Row(29, "tools_templates_tag", "tools/templates/tag", "tools templates tag", "diverge_sdk.daemon.endpoints.tools.templates.tag"),
    _Row(30, "tools_templates_untag", "tools/templates/untag", "tools templates untag", "diverge_sdk.daemon.endpoints.tools.templates.untag"),
    _Row(32, "providers_get", "providers/get", "providers get", "diverge_sdk.daemon.endpoints.providers.get"),
    _Row(33, "providers_list", "providers/list", "providers list", "diverge_sdk.daemon.endpoints.providers.list"),
    _Row(45, "accounts_create", "accounts/create", "accounts create", "diverge_sdk.daemon.endpoints.accounts.create"),
    _Row(46, "accounts_get", "accounts/get", "accounts get", "diverge_sdk.daemon.endpoints.accounts.get"),
    _Row(47, "accounts_list", "accounts/list", "accounts list", "diverge_sdk.daemon.endpoints.accounts.list"),
    _Row(48, "accounts_delete", "accounts/delete", "accounts delete", "diverge_sdk.daemon.endpoints.accounts.delete"),
    _Row(49, "accounts_edit", "accounts/edit", "accounts edit", "diverge_sdk.daemon.endpoints.accounts.edit"),
    _Row(50, "accounts_tag", "accounts/tag", "accounts tag", "diverge_sdk.daemon.endpoints.accounts.tag"),
    _Row(51, "accounts_untag", "accounts/untag", "accounts untag", "diverge_sdk.daemon.endpoints.accounts.untag"),
    _Row(52, "roles_create", "roles/create", "roles create", "diverge_sdk.daemon.endpoints.roles.create"),
    _Row(53, "roles_get", "roles/get", "roles get", "diverge_sdk.daemon.endpoints.roles.get"),
    _Row(54, "roles_list", "roles/list", "roles list", "diverge_sdk.daemon.endpoints.roles.list"),
    _Row(55, "roles_delete", "roles/delete", "roles delete", "diverge_sdk.daemon.endpoints.roles.delete"),
    _Row(56, "roles_edit", "roles/edit", "roles edit", "diverge_sdk.daemon.endpoints.roles.edit"),
    _Row(57, "roles_tag", "roles/tag", "roles tag", "diverge_sdk.daemon.endpoints.roles.tag"),
    _Row(58, "roles_untag", "roles/untag", "roles untag", "diverge_sdk.daemon.endpoints.roles.untag"),
    _Row(59, "agents_download", "agents/download", "agents download", "diverge_sdk.daemon.endpoints.agents.download"),
    _Row(60, "agents_upload", "agents/upload", "agents upload", "diverge_sdk.daemon.endpoints.agents.upload"),
    _Row(61, "agents_transfer", "agents/transfer", "agents transfer", "diverge_sdk.daemon.endpoints.agents.transfer"),
    _Row(65, "volumes_create", "volumes/create", "volumes create", "diverge_sdk.daemon.endpoints.volumes.create"),
    _Row(66, "volumes_get", "volumes/get", "volumes get", "diverge_sdk.daemon.endpoints.volumes.get"),
    _Row(67, "volumes_list", "volumes/list", "volumes list", "diverge_sdk.daemon.endpoints.volumes.list"),
    _Row(68, "volumes_delete", "volumes/delete", "volumes delete", "diverge_sdk.daemon.endpoints.volumes.delete"),
    _Row(69, "volumes_edit", "volumes/edit", "volumes edit", "diverge_sdk.daemon.endpoints.volumes.edit"),
    _Row(70, "volumes_tag", "volumes/tag", "volumes tag", "diverge_sdk.daemon.endpoints.volumes.tag"),
    _Row(71, "volumes_untag", "volumes/untag", "volumes untag", "diverge_sdk.daemon.endpoints.volumes.untag"),
    _Row(72, "volumes_stat", "volumes/stat", "volumes stat", "diverge_sdk.daemon.endpoints.volumes.stat"),
    _Row(73, "volumes_download", "volumes/download", "volumes download", "diverge_sdk.daemon.endpoints.volumes.download"),
    _Row(74, "volumes_upload", "volumes/upload", "volumes upload", "diverge_sdk.daemon.endpoints.volumes.upload"),
    _Row(75, "volumes_transfer", "volumes/transfer", "volumes transfer", "diverge_sdk.daemon.endpoints.volumes.transfer"),
    _Row(76, "agents_filetree", "agents/filetree", "agents filetree", "diverge_sdk.daemon.endpoints.agents.filetree"),
    _Row(78, "volumes_filetree", "volumes/filetree", "volumes filetree", "diverge_sdk.daemon.endpoints.volumes.filetree"),
    _Row(79, "postgres_get", "postgres/get", "postgres get", "diverge_sdk.daemon.endpoints.postgres.get"),
    _Row(80, "postgres_list", "postgres/list", "postgres list", "diverge_sdk.daemon.endpoints.postgres.list"),
    _Row(81, "tools_connect", "tools/connect", "tools connect", "diverge_sdk.daemon.endpoints.tools.connect"),
    _Row(83, "daemons_get", "daemons/get", "daemons get", "diverge_sdk.daemon.endpoints.daemons.get"),
    _Row(84, "daemons_list", "daemons/list", "daemons list", "diverge_sdk.daemon.endpoints.daemons.list"),
    _Row(89, "tools_list", "tools/list", "tools list", "diverge_sdk.daemon.endpoints.tools.list"),
    _Row(90, "tools_get", "tools/get", "tools get", "diverge_sdk.daemon.endpoints.tools.get"),
    _Row(92, "tools_tag", "tools/tag", "tools tag", "diverge_sdk.daemon.endpoints.tools.tag"),
    _Row(93, "tools_untag", "tools/untag", "tools untag", "diverge_sdk.daemon.endpoints.tools.untag"),
    _Row(94, "tools_filetree", "tools/filetree", "tools filetree", "diverge_sdk.daemon.endpoints.tools.filetree"),
    _Row(95, "tools_download", "tools/download", "tools download", "diverge_sdk.daemon.endpoints.tools.download"),
    _Row(96, "tools_upload", "tools/upload", "tools upload", "diverge_sdk.daemon.endpoints.tools.upload"),
    _Row(97, "tools_transfer", "tools/transfer", "tools transfer", "diverge_sdk.daemon.endpoints.tools.transfer"),
    _Row(109, "events_list", "events/list", "events list", "diverge_sdk.daemon.endpoints.events.list"),
    _Row(111, "info", "info", "info", "diverge_sdk.daemon.endpoints.info"),
    _Row(114, "logs", "logs", "logs", "diverge_sdk.daemon.endpoints.logs"),
    _Row(115, "agents_exec", "agents/exec", "agents exec", "diverge_sdk.daemon.endpoints.agents.exec"),
    _Row(117, "tools_exec", "tools/exec", "tools exec", "diverge_sdk.daemon.endpoints.tools.exec"),
    _Row(118, "agents_terminal", "agents/terminal", "agents terminal", "diverge_sdk.daemon.endpoints.agents.terminal"),
    _Row(120, "tools_terminal", "tools/terminal", "tools terminal", "diverge_sdk.daemon.endpoints.tools.terminal"),
    _Row(122, "tools_frontend", "tools/frontend", "tools frontend", "diverge_sdk.daemon.endpoints.tools.frontend"),
    _Row(124, "agents_connect", "agents/connect", "agents connect", "diverge_sdk.daemon.endpoints.agents.connect"),
    _Row(125, "providers_daemons_list", "providers/daemons/list", "providers daemons list", "diverge_sdk.daemon.endpoints.providers.daemons.list"),
    _Row(126, "identities_list", "identities/list", "identities list", "diverge_sdk.daemon.endpoints.identities.list"),
    _Row(127, "identities_tag", "identities/tag", "identities tag", "diverge_sdk.daemon.endpoints.identities.tag"),
    _Row(128, "identities_login", "identities/login", "identities login", "diverge_sdk.daemon.endpoints.identities.login"),
    _Row(129, "identities_untag", "identities/untag", "identities untag", "diverge_sdk.daemon.endpoints.identities.untag"),
    _Row(130, "daemons_add", "daemons/add", "daemons add", "diverge_sdk.daemon.endpoints.daemons.add"),
    _Row(131, "daemons_edit", "daemons/edit", "daemons edit", "diverge_sdk.daemon.endpoints.daemons.edit"),
    _Row(132, "daemons_delete", "daemons/delete", "daemons delete", "diverge_sdk.daemon.endpoints.daemons.delete"),
    _Row(133, "daemons_tag", "daemons/tag", "daemons tag", "diverge_sdk.daemon.endpoints.daemons.tag"),
    _Row(134, "daemons_untag", "daemons/untag", "daemons untag", "diverge_sdk.daemon.endpoints.daemons.untag"),
    _Row(135, "accounts_disconnect", "accounts/disconnect", "accounts disconnect", "diverge_sdk.daemon.endpoints.accounts.disconnect"),
    _Row(136, "providers_add", "providers/add", "providers add", "diverge_sdk.daemon.endpoints.providers.add"),
    _Row(137, "providers_edit", "providers/edit", "providers edit", "diverge_sdk.daemon.endpoints.providers.edit"),
    _Row(138, "providers_delete", "providers/delete", "providers delete", "diverge_sdk.daemon.endpoints.providers.delete"),
    _Row(139, "providers_enable", "providers/enable", "providers enable", "diverge_sdk.daemon.endpoints.providers.enable"),
    _Row(140, "providers_disable", "providers/disable", "providers disable", "diverge_sdk.daemon.endpoints.providers.disable"),
    _Row(141, "providers_tag", "providers/tag", "providers tag", "diverge_sdk.daemon.endpoints.providers.tag"),
    _Row(142, "providers_untag", "providers/untag", "providers untag", "diverge_sdk.daemon.endpoints.providers.untag"),
    _Row(143, "providers_daemons_listen", "providers/daemons/listen", "providers daemons listen", "diverge_sdk.daemon.endpoints.providers.daemons.listen"),
    _Row(144, "providers_daemons_message", "providers/daemons/message", "providers daemons message", "diverge_sdk.daemon.endpoints.providers.daemons.message"),
    _Row(145, "images_read", "images/read", "images read", "diverge_sdk.daemon.endpoints.images.read"),
    _Row(157, "images_build", "images/build", "images build", "diverge_sdk.daemon.endpoints.images.build"),
    _Row(158, "volumes_fuse_serve", "volumes/fuse_serve", "volumes fuse serve", "diverge_sdk.daemon.endpoints.volumes.fuse_serve"),
    _Row(159, "images_list", "images/list", "images list", "diverge_sdk.daemon.endpoints.images.list"),
    _Row(160, "images_push", "images/push", "images push", "diverge_sdk.daemon.endpoints.images.push"),
    _Row(161, "identities_get", "identities/get", "identities get", "diverge_sdk.daemon.endpoints.identities.get"),
    _Row(162, "images_get", "images/get", "images get", "diverge_sdk.daemon.endpoints.images.get"),
    _Row(163, "images_delete", "images/delete", "images delete", "diverge_sdk.daemon.endpoints.images.delete"),
    _Row(164, "images_publish", "images/publish", "images publish", "diverge_sdk.daemon.endpoints.images.publish"),
    _Row(165, "requests_listen", "requests/listen", "requests listen", "diverge_sdk.daemon.endpoints.requests.listen"),
    _Row(166, "requests_create", "requests/create", "requests create", "diverge_sdk.daemon.endpoints.requests.create"),
    _Row(167, "images_merge", "images/merge", "images merge", "diverge_sdk.daemon.endpoints.images.merge"),
    _Row(168, "postgres_compartments_list", "postgres/compartments/list", "postgres compartments list", "diverge_sdk.daemon.endpoints.postgres.compartments.list"),
    _Row(169, "postgres_compartments_get", "postgres/compartments/get", "postgres compartments get", "diverge_sdk.daemon.endpoints.postgres.compartments.get"),
    _Row(170, "postgres_compartments_tag", "postgres/compartments/tag", "postgres compartments tag", "diverge_sdk.daemon.endpoints.postgres.compartments.tag"),
    _Row(171, "postgres_compartments_untag", "postgres/compartments/untag", "postgres compartments untag", "diverge_sdk.daemon.endpoints.postgres.compartments.untag"),
    _Row(172, "postgres_compartments_delete", "postgres/compartments/delete", "postgres compartments delete", "diverge_sdk.daemon.endpoints.postgres.compartments.delete"),
    _Row(175, "postgres_compartments_create", "postgres/compartments/create", "postgres compartments create", "diverge_sdk.daemon.endpoints.postgres.compartments.create"),
    _Row(176, "postgres_compartments_connect", "postgres/compartments/connect", "postgres compartments connect", "diverge_sdk.daemon.endpoints.postgres.compartments.connect"),
    _Row(177, "agents_memory_usage", "agents/memory_usage", "agents memory usage", "diverge_sdk.daemon.endpoints.agents.memory_usage"),
    _Row(178, "agents_disk_usage", "agents/disk_usage", "agents disk usage", "diverge_sdk.daemon.endpoints.agents.disk_usage"),
    _Row(181, "tools_memory_usage", "tools/memory_usage", "tools memory usage", "diverge_sdk.daemon.endpoints.tools.memory_usage"),
    _Row(182, "tools_disk_usage", "tools/disk_usage", "tools disk usage", "diverge_sdk.daemon.endpoints.tools.disk_usage"),
    _Row(174, "tools_api", "tools/api", "tools api", "diverge_sdk.daemon.endpoints.tools.api"),
)
"""The table, as a type: one row per request, in the Rust's variant
order. This is the only place the tag values meet."""

_BY_TAG = {row.tag: row for row in _TABLE}
_BY_KIND = {row.kind: row for row in _TABLE}
_BY_PATH = {row.path: row for row in _TABLE}


def request_module(kind: str) -> ModuleType:
    """The `client.request` module of the request `kind` names: its
    `Frame`, `TAG`, `encode` and `decode`."""
    return importlib.import_module(_BY_KIND[kind].module + ".client.request")


@dataclass(frozen=True)
class ClientRequest:
    """The payload of a client's `Request` frame: one request, by
    `kind`, with its decoded `frame`; or `invalid`, with the payload
    verbatim in `data`.

    # Decoding cannot fail

    There is no error. A payload this does not understand (an unknown
    tag, a body that will not parse, no bytes at all) becomes `invalid`
    rather than a failure, so the daemon always has a request to answer
    and a malformed one is a scope like any other."""

    kind: Kind
    """Which request: see `Kind`."""
    frame: Any = None
    """The request's own `client.request.Frame`; `None` for `invalid`."""
    data: bytes = field(default=b"")
    """For `invalid`, the payload as it came; empty otherwise."""

    def path(self) -> str:
        """The request's name, as `tag` reads it; an invalid request has
        none and is the empty string."""
        return "" if self.kind == "invalid" else _BY_KIND[self.kind].path

    def __str__(self) -> str:
        return "an invalid request" if self.kind == "invalid" else _BY_KIND[self.kind].display

    def forbidden(self) -> bytes | None:
        """The request's own `forbidden` answer, encoded: the one answer
        every endpoint has, as the response frame of whichever request
        this is. For a daemon that will not serve the request as asked
        (a relay it may not make) before any handler. `None` for an
        invalid request, which has no vocabulary."""
        from .refusal import forbidden

        return forbidden(self)

    def error(self, error: shared_error.Error) -> bytes | None:
        """The request's own `error` answer, encoded, carrying `error`:
        likewise, for a failure before any handler. `None` for an invalid
        request."""
        from .refusal import error as refused

        return refused(self, error)


def decode(data: bytes) -> ClientRequest:
    """The request a payload is: its tag picks the request, and that
    request's own `decode` reads the WHOLE payload, tag included, since
    each checks its own tag. Never raises: anything else is
    `invalid`."""
    row = _BY_TAG.get(data[0]) if data else None
    if row is None:
        return ClientRequest("invalid", data=bytes(data))
    try:
        frame = request_module(row.kind).decode(data)
    except Exception:  # noqa: BLE001 - a payload that cannot be read is a request all the same
        return ClientRequest("invalid", data=bytes(data))
    return ClientRequest(row.kind, frame)  # type: ignore[arg-type]


def encode(request: ClientRequest) -> bytes:
    """The payload a request is: its tag and its JSON, or, for
    `invalid`, the bytes it carries."""
    if request.kind == "invalid":
        return request.data
    encoded: bytes = request_module(request.kind).encode(request.frame)
    return encoded


def tag(path: str) -> int | None:
    """The tag of the request `path` names: the request's name as a
    client writes it on a command line, the family and the endpoint
    joined by `/` (`agents/create`, `tools/templates/list`,
    `daemons/add`), which is the module path of the endpoint, slashed.
    `None` for a name that is no request."""
    row = _BY_PATH.get(path)
    return None if row is None else row.tag
