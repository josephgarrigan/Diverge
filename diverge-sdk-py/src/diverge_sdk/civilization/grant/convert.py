"""A container's declared grants, as grants of the civilization's."""

from __future__ import annotations

import importlib
from collections.abc import Callable, Sequence
from dataclasses import dataclass, field
from typing import TYPE_CHECKING, Any, Literal, cast

from pydantic import BaseModel
from pydantic_core import to_jsonable_python

from diverge_sdk.shared import permission
from diverge_sdk.shared.permission.tagging import Tagging
from diverge_sdk.shared.permission.tags import Tags
from diverge_sdk.shared.permission.tools_templates.attach import Attach
from diverge_sdk.shared.permission.tools_templates.permission import AttachVariant as DeclaredAttach
from diverge_sdk.shared.permission.within import Within

from . import grant as civilization_grant
from .providers.reach import Reach

if TYPE_CHECKING:
    from diverge_sdk.civilization.endpoints.agents.list.client.request.filter import Filter as AgentsFilter
    from diverge_sdk.civilization.endpoints.tools.templates.list.client.request.filter import Filter as ToolsTemplatesFilter

__all__ = [
    "Converted",
    "Own",
    "Attached",
    "Attaching",
    "AttachingTemplates",
    "AttachingTemplatesWithin",
    "AttachingAgents",
    "AttachingAgentsWithin",
    "Tagged",
    "convert",
]


@dataclass
class Tagged:
    """One tagging grant held within a reach no civilization grant can say:
    the tagging actions, and the tags they may touch. Whether a record is
    within the reach is the civilization's to read; whether a tag may be
    touched is `covers`."""

    actions: list[Tagging]
    """`tag`, `untag`, or both."""
    tags: Within[list[str]]
    """Which tags: `"any"`, or only these."""

    def covers(self, action: Tagging, tags: Sequence[str]) -> bool:
        """Whether the grant holds `action` and may touch every one of
        `tags`."""
        return action in self.actions and (self.tags == "any" or all(tag in self.tags for tag in tags))


@dataclass
class Own:
    """The actions a container's declaration holds within `self`, one
    list for each kind a container can be. The rules:

    1. **The container's own record.** The word reaches the one record
       the container is of: an agent's container its agent, a tool's its
       tool.
    2. **Nothing of another kind.** An agent that declares `self` over
       tools, and a tool that declares it over agents, holds actions that
       reach nothing: the lists are kept as declared, and which record
       the container is of is the civilization's to know.
    3. **Tagging the same way**, kept with the tags it may touch: see
       `Tagged`."""

    agents: list[str] = field(default_factory=list[str])
    """Over agents."""
    tools: list[str] = field(default_factory=list[str])
    """Over tools."""
    agents_tagging: list[Tagged] = field(default_factory=list[Tagged])
    """Tagging agents."""
    tools_tagging: list[Tagged] = field(default_factory=list[Tagged])
    """Tagging tools."""


@dataclass
class Attached:
    """The actions a container's declaration holds within `attached`,
    one list for each kind the word is of. The rules:

    1. **The other side.** The word reaches the records on the other
       side from the container that holds the grant: for a tool, the
       agents that have it, declared or listed; for an agent, the tools
       it has, either way.
    2. **Nothing on its own side.** A tool that declares `attached` over
       tools, and an agent that declares it over agents, holds actions
       that reach nothing: the lists are kept as declared, and who has
       what is the civilization's to read.
    3. **Tagging the same way.** A tagging grant within `attached`
       reaches what an ordinary one does, and is kept with the tags it
       may touch: see `Tagged`.
    4. **The templates of the other side.** Over agent templates, the
       word reaches the template of every agent that has the tool; over
       tool templates, the template of every tool of this civilization the
       agent has. On its own side it reaches nothing, as rule 2
       states."""

    agents: list[str] = field(default_factory=list[str])
    """Over agents."""
    agents_templates: list[str] = field(default_factory=list[str])
    """Over agent templates."""
    tools_templates: list[str] = field(default_factory=list[str])
    """Over tool templates."""
    tools: list[str] = field(default_factory=list[str])
    """Over tools."""
    agents_tagging: list[Tagged] = field(default_factory=list[Tagged])
    """Tagging agents."""
    agents_templates_tagging: list[Tagged] = field(default_factory=list[Tagged])
    """Tagging agent templates."""
    tools_templates_tagging: list[Tagged] = field(default_factory=list[Tagged])
    """Tagging tool templates."""
    tools_tagging: list[Tagged] = field(default_factory=list[Tagged])
    """Tagging tools."""


@dataclass
class AttachingTemplatesWithin:
    """What a civilization grant says: every one, or the filter's. The Rust's
    `AttachingTemplates::Within`."""

    within: Within[ToolsTemplatesFilter]


AttachingTemplates = Literal["attached"] | AttachingTemplatesWithin
"""The tool templates an `Attaching` reaches: `"attached"`, the template
of every tool the container has, where it is an agent's, and none where
it is a tool's; or what a civilization grant says, every one, or the
filter's."""


@dataclass
class AttachingAgentsWithin:
    """What a civilization grant says: every one, or the filter's. The Rust's
    `AttachingAgents::Within`."""

    within: Within[AgentsFilter]


AttachingAgents = Literal["attached", "self"] | AttachingAgentsWithin
"""The agents an `Attaching` reaches: `"attached"`, the agents that have
the tool, where the container is a tool's, and none where it is an
agent's; `"self"`, the agent the container is of, and none where it is a
tool's; or what a civilization grant says, every one, or the filter's."""


@dataclass
class Attaching:
    """One attach grant a container's declaration holds, one of whose
    two reaches is a word no grant of the civilization's own can say: the
    actions, the tool templates they reach, and the agents they reach. An
    attach grant both of whose reaches a civilization grant can say is one of
    the `Converted.grants`, and is not kept here. The rule is a civilization
    attach grant's: it allows giving an agent a tool, or taking one, only
    where it reaches both the template and the agent."""

    actions: list[Attach]
    """`attach`, `detach`, or both."""
    templates: AttachingTemplates
    """The tool templates it reaches."""
    agents: AttachingAgents
    """The agents it reaches."""


@dataclass
class Converted:
    """A container's grants (a tool's or an agent's) as its program
    declared them at registration and as the civilization judges them: the
    civilization's grants, each the same actions reaching as the declared reach
    says (every one, the kind's own filter naming exactly the records
    listed, or the filter carrying the tags alone) and, apart from them,
    since no grant of the civilization's own can say it, the actions held
    within `attached`, kind by kind, ordinary and tagging, which the
    civilization judges by what has the container, or what it has (see
    `Attached`), and the actions held within `self`, which it judges by
    which record the container is of (see `Own`). `never_active` is a
    civilization grant of its own, its filter `{"active":"never"}`. Nothing is
    widened: a filter naming records reaches those records and nothing
    else, a filter of tags alone what the tags test reaches and nothing
    else, `attached` the agents that have the tool, or the tools the
    agent has, and nothing else, and `never_active` the agents that have
    never run and nothing else."""

    grants: list[civilization_grant.Grant] = field(default_factory=list[civilization_grant.Grant])
    """The grants a role could hold, judged as a role's are."""
    attached: Attached = field(default_factory=Attached)
    """The actions held within `attached`, kind by kind."""
    own: Own = field(default_factory=Own)
    """The actions held within `self`, kind by kind."""
    attaching: list[Attaching] = field(default_factory=list[Attaching])
    """The attach grants one of whose reaches is a word no grant of the
    civilization's own can say: see `Attaching`."""


_Judged = Literal["attached", "self"] | tuple[Any]
"""Where a declared `within` goes: apart, to `attached` or to `own`;
or, in a one-tuple, the civilization's own `within`."""

_FILTERS = {
    "agents": ("diverge_sdk.civilization.endpoints.agents.list.client.request.filter", "agents"),
    "agents_templates": ("diverge_sdk.civilization.endpoints.agents.templates.list.client.request.filter", "ids"),
    "tools_templates": ("diverge_sdk.civilization.endpoints.tools.templates.list.client.request.filter", "ids"),
    "tools": ("diverge_sdk.civilization.endpoints.tools.list.client.request.filter", "tools"),
    "accounts": ("diverge_sdk.civilization.endpoints.accounts.list.client.request.filter", "identities"),
    "roles": ("diverge_sdk.civilization.endpoints.roles.list.client.request.filter", "names"),
    "civilizations": ("diverge_sdk.civilization.endpoints.civilizations.list.client.request.filter", "ids"),
    "identities": ("diverge_sdk.civilization.endpoints.identities.list.client.request.filter", "identities"),
    "postgres_compartments": ("diverge_sdk.civilization.endpoints.postgres.compartments.list.client.request.filter", "compartments"),
}
"""Each kind's civilization list filter, by module, and the member its list
names records by. The grants over providers and over images reach by
`providers.Reach` instead, by `identities`."""

_REACHED = {"providers", "images"}


def _filter(kind: str) -> type[BaseModel]:
    """The kind's civilization `Filter`, or `providers.Reach`."""
    if kind in _REACHED:
        return Reach
    module, _ = _FILTERS[kind]
    made: type[BaseModel] = importlib.import_module(module).Filter
    return made


def _within(kind: str, declared: Any) -> Any:
    """A declared reach as the civilization's `within`: `"any"` as it is, a
    list as the filter naming exactly those records, tags as the filter
    carrying them alone, and `never_active` as `{"active":"never"}`. The
    two filters are never one: a reach is a list or tags and not both, so
    no filter made here names records and tags together."""
    if declared == "any":
        return "any"
    made = _filter(kind)
    if declared == "never_active":
        return made.model_validate({"active": "never"})
    if isinstance(declared, Tags):
        members: dict[str, Any] = {}
        if declared.all_tags:
            members["all_tags"] = list(declared.all_tags)
        if declared.any_tags:
            members["any_tags"] = list(declared.any_tags)
        return made.model_validate(members)
    member = "identities" if kind in _REACHED else _FILTERS[kind][1]
    listed = to_jsonable_python(getattr(declared, member), by_alias=True)
    return made.model_validate({member: listed})


def _judge(kind: str, declared: Any) -> _Judged:
    """Where a declared `within` of `kind` goes."""
    if declared in ("attached", "self"):
        return "attached" if declared == "attached" else "self"
    return (_within(kind, declared),)


def _shaped(kind: str, declared: Any, attached: tuple[list[Any], list[Tagged]] | None, own: tuple[list[Any], list[Tagged]] | None) -> Any:
    """The civilization's permission a declared one is, or `None` where its
    actions went apart, to `attached` or to `own`."""
    if isinstance(declared, list):
        return list(cast("list[Any]", declared))
    civilization_kind = importlib.import_module(f"diverge_sdk.civilization.grant.{kind}")
    judged = _judge(kind, declared.within)
    tags: Within[list[str]] | None = getattr(declared, "tags", None)
    if judged == "attached" or judged == "self":
        sink = attached if judged == "attached" else own
        if sink is not None:
            if tags is not None:
                sink[1].append(Tagged(actions=list(declared.actions), tags=tags))
            else:
                sink[0].extend(declared.actions)
        return None
    if tags is not None:
        return civilization_kind.TagsVariant(actions=list(declared.actions), within=judged[0], tags=tags)
    return civilization_kind.OverVariant(actions=list(declared.actions), within=judged[0])


def _attach(declared: DeclaredAttach, attaching: list[Attaching]) -> Any:
    """The civilization's attach grant a declared one is, where both its
    reaches are ones a civilization grant can say; or `None`, the grant kept
    whole in `attaching`, where either is a word none can."""
    templates: AttachingTemplates = (
        "attached" if declared.within == "attached" else AttachingTemplatesWithin(within=_within("tools_templates", declared.within))
    )
    agents: AttachingAgents
    if declared.agents == "attached":
        agents = "attached"
    elif declared.agents == "self":
        agents = "self"
    else:
        agents = AttachingAgentsWithin(within=_within("agents", declared.agents))
    if isinstance(templates, AttachingTemplatesWithin) and isinstance(agents, AttachingAgentsWithin):
        civilization_kind = importlib.import_module("diverge_sdk.civilization.grant.tools_templates")
        return civilization_kind.AttachVariant(actions=list(declared.actions), within=templates.within, agents=agents.within)
    attaching.append(Attaching(actions=list(declared.actions), templates=templates, agents=agents))
    return None


def _civilization_grant(declared: permission.Grant, attached: Attached, own: Own, attaching: list[Attaching]) -> civilization_grant.Grant | None:
    """The civilization's grant a shared grant is, or `None` for a grant
    within `attached` or within `self`, which no civilization grant can say,
    the actions it holds added to `attached` or to `own` to be judged
    apart, an attach grant one of whose reaches is such a word kept whole
    in `attaching`."""
    kind = next(iter(type(declared).model_fields))
    value: Any = getattr(declared, kind)
    if kind in ("postgres", "events"):
        made: Any = value
    elif isinstance(value, DeclaredAttach):
        made = _attach(value, attaching)
        if made is None:
            return None
    else:
        sinks: dict[str, tuple[tuple[list[Any], list[Tagged]] | None, tuple[list[Any], list[Tagged]] | None]] = {
            "agents": ((attached.agents, attached.agents_tagging), (own.agents, own.agents_tagging)),
            "agents_templates": ((attached.agents_templates, attached.agents_templates_tagging), None),
            "tools_templates": ((attached.tools_templates, attached.tools_templates_tagging), None),
            "tools": ((attached.tools, attached.tools_tagging), (own.tools, own.tools_tagging)),
        }
        into_attached, into_own = sinks.get(kind, (None, None))
        made = _shaped(kind, value, into_attached, into_own)
        if made is None:
            return None
    wrapper: Callable[..., civilization_grant.Grant] = getattr(civilization_grant, "".join(part.title() for part in kind.split("_")))
    return wrapper(**{kind: made})


def convert(grants: Sequence[permission.Grant]) -> Converted:
    """A container's declared grants as the civilization judges them: the
    Rust's `From<Vec<shared::permission::Grant>> for Converted`."""
    converted = Converted()
    for declared in grants:
        made = _civilization_grant(declared, converted.attached, converted.own, converted.attaching)
        if made is not None:
            converted.grants.append(made)
    return converted
