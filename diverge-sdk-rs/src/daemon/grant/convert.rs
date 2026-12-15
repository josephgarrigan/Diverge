//! A container's declared grants, as grants of the daemon's.

use super::{Grant, accounts, agents, agents_templates, daemons, identities, images, postgres_compartments, providers, providers_daemons, roles, tools, tools_templates, volumes};
use crate::shared::permission::{self, Tags, Within};

/// A container's grants — a tool's or an agent's — as its program
/// declared them at registration and as the daemon judges them: the
/// daemon's grants, each the same actions reaching as the declared
/// reach says — every one, the kind's own filter naming exactly the
/// records listed, or the filter carrying the tags alone — and, apart
/// from them, since no grant of the daemon's own can say it, the
/// actions held within `attached`, kind by kind, ordinary and
/// tagging, which the daemon
/// judges by what has the container, or what it has: see [`Attached`];
/// and the actions held within `self`, which it judges by which
/// record the container is of: see [`Own`].
/// `never_active` is a daemon grant of its own, its filter
/// `{"active": "never"}`. Nothing is widened: a filter naming records
/// reaches those records and nothing else, a filter of tags alone
/// what the tags test reaches and nothing else, `attached` the agents
/// that have the tool, or the tools the agent has, and nothing else,
/// and `never_active` the
/// agents that have never run and nothing else.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Converted {
    /// The grants a role could hold, judged as a role's are.
    pub grants: Vec<Grant>,
    /// The actions held within `attached`, kind by kind.
    pub attached: Attached,
    /// The actions held within `self`, kind by kind.
    pub own: Own,
    /// The attach grants one of whose reaches is a word no grant of
    /// the daemon's own can say: see [`Attaching`].
    pub attaching: Vec<Attaching>,
}

/// The actions a container's declaration holds within `self`, one
/// list for each kind a container can be. The rules:
///
/// 1. **The container's own record.** The word reaches the one record
///    the container is of: an agent's container its agent, a
///    tool's its tool.
/// 2. **Nothing of another kind.** An agent that declares `self` over
///    tools, and a tool that declares it over agents, holds actions that reach nothing: the lists are
///    kept as declared, and which record the container is of is the
///    daemon's to know.
/// 3. **Tagging the same way**, kept with the tags it may touch: see
///    [`Tagged`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Own {
    /// Over agents.
    pub agents: Vec<agents::Over>,
    /// Over tools.
    pub tools: Vec<tools::Over>,
    /// Tagging agents.
    pub agents_tagging: Vec<Tagged>,
    /// Tagging tools.
    pub tools_tagging: Vec<Tagged>,
}

/// The actions a container's declaration holds within `attached`, one
/// list for each kind the word is of. The rules:
///
/// 1. **The other side.** The word reaches the
///    records on the other side from the container that holds the
///    grant: for a
///    tool, the agents that have it, declared or listed; for an
///    agent, the tools it has, either way, another daemon's among
///    them.
/// 2. **Nothing on its own side.** A tool that declares `attached`
///    over tools, and an agent that declares it over agents,
///    holds actions that reach nothing: the lists are kept as
///    declared, and who has what is the daemon's to read.
/// 3. **Tagging the same way.** A tagging grant within `attached`
///    reaches what an ordinary one does, and is kept with the tags it
///    may touch: see [`Tagged`].
/// 4. **The templates of the other side.** Over agent templates,
///    the word reaches the template of every agent that has the
///    tool; over tool templates, the template of every tool of this
///    daemon the agent has. On its own side it reaches nothing,
///    as rule 2 states.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Attached {
    /// Over agents.
    pub agents: Vec<agents::Over>,
    /// Over agent templates.
    pub agents_templates: Vec<agents_templates::Over>,
    /// Over tool templates.
    pub tools_templates: Vec<tools_templates::Over>,
    /// Over tools.
    pub tools: Vec<tools::Over>,
    /// Tagging agents.
    pub agents_tagging: Vec<Tagged>,
    /// Tagging agent templates.
    pub agents_templates_tagging: Vec<Tagged>,
    /// Tagging tool templates.
    pub tools_templates_tagging: Vec<Tagged>,
    /// Tagging tools.
    pub tools_tagging: Vec<Tagged>,
}

/// One attach grant a container's declaration holds, one of whose two
/// reaches is a word no grant of the daemon's own can say: the
/// actions, the tool templates they reach, and the agents they reach.
/// An attach grant both of whose reaches a daemon grant can say is
/// one of the [`Converted::grants`], and is not kept here. The rule is
/// a daemon attach grant's: it allows giving an agent a tool, or
/// taking one, only where it reaches both the template and the agent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Attaching {
    /// `attach`, `detach`, or both.
    pub actions: Vec<tools_templates::Attach>,
    /// The tool templates it reaches.
    pub templates: AttachingTemplates,
    /// The agents it reaches.
    pub agents: AttachingAgents,
}

/// The tool templates an [`Attaching`] reaches.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AttachingTemplates {
    /// `attached`: the template of every tool the container has, where
    /// it is an agent's; none where it is a tool's.
    Attached,
    /// What a daemon grant says: every one, or the filter's.
    Within(Within<crate::daemon::endpoints::tools::templates::list::client::request::Filter>),
}

/// The agents an [`Attaching`] reaches.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AttachingAgents {
    /// `attached`: the agents that have the tool, where the container
    /// is a tool's; none where it is an agent's.
    Attached,
    /// `self`: the agent the container is of; none where it is a
    /// tool's.
    Itself,
    /// What a daemon grant says: every one, or the filter's.
    Within(Within<crate::daemon::endpoints::agents::list::client::request::Filter>),
}

/// One tagging grant held within a reach no daemon grant can say:
/// the tagging actions, and the tags they may touch. Whether a
/// record is within the reach is the daemon's to read; whether a tag
/// may be touched is [`covers`](Self::covers).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tagged {
    /// `tag`, `untag`, or both.
    pub actions: Vec<permission::Tagging>,
    /// Which tags: `"any"`, or only these.
    pub tags: Within<Vec<String>>,
}

impl Tagged {
    /// Whether the grant holds `action` and may touch every one of
    /// `tags`.
    pub fn covers(&self, action: permission::Tagging, tags: &[String]) -> bool {
        self.actions.contains(&action)
            && match &self.tags {
                Within::Any => true,
                Within::Only(allowed) => tags.iter().all(|tag| allowed.contains(tag)),
            }
    }
}

impl From<Vec<permission::Grant>> for Converted {
    fn from(grants: Vec<permission::Grant>) -> Self {
        let mut converted = Converted::default();
        for grant in grants {
            if let Some(grant) = daemon_grant(grant, &mut converted.attached, &mut converted.own, &mut converted.attaching) {
                converted.grants.push(grant);
            }
        }
        converted
    }
}

/// The daemon's grant a shared grant is, or — for a grant within
/// `attached` or within `self`, which no daemon grant can say —
/// `None`, the actions it holds added to `attached` or to `own` to be
/// judged apart.
fn daemon_grant(grant: permission::Grant, attached: &mut Attached, own: &mut Own, attaching: &mut Vec<Attaching>) -> Option<Grant> {
    Some(match grant {
        permission::Grant::Agents(permission) => Grant::Agents(match permission {
            permission::agents::Permission::Make(makes) => agents::Permission::Make(makes),
            permission::agents::Permission::Over { actions, within } => {
                let within = match within {
                    permission::agents::Within::Any => Within::Any,
                    permission::agents::Within::Attached => {
                        attached.agents.extend(actions);
                        return None;
                    }
                    permission::agents::Within::Itself => {
                        own.agents.extend(actions);
                        return None;
                    }
                    permission::agents::Within::Agents(agents) => agents_within(permission::Reach::Listed(permission::agents::Listed { agents })),
                    permission::agents::Within::NeverActive => Within::Only(never_active()),
                    permission::agents::Within::Only(tags) => agents_within(permission::Reach::Tags(tags)),
                };
                agents::Permission::Over { actions, within }
            }
            permission::agents::Permission::Tags { actions, within, tags } => {
                let within = match within {
                    permission::agents::Within::Any => Within::Any,
                    permission::agents::Within::Attached => {
                        attached.agents_tagging.push(Tagged { actions, tags });
                        return None;
                    }
                    permission::agents::Within::Itself => {
                        own.agents_tagging.push(Tagged { actions, tags });
                        return None;
                    }
                    permission::agents::Within::Agents(agents) => agents_within(permission::Reach::Listed(permission::agents::Listed { agents })),
                    permission::agents::Within::NeverActive => Within::Only(never_active()),
                    permission::agents::Within::Only(only) => agents_within(permission::Reach::Tags(only)),
                };
                agents::Permission::Tags { actions, within, tags }
            }
        }),
        permission::Grant::AgentsTemplates(permission) => Grant::AgentsTemplates(match permission {
            permission::agents_templates::Permission::Make(makes) => agents_templates::Permission::Make(makes),
            permission::agents_templates::Permission::Over { actions, within } => {
                let within = match within {
                    permission::agents_templates::Within::Any => Within::Any,
                    permission::agents_templates::Within::Attached => {
                        attached.agents_templates.extend(actions);
                        return None;
                    }
                    permission::agents_templates::Within::Listed(listed) => agents_templates_within(permission::Reach::Listed(listed)),
                    permission::agents_templates::Within::Only(tags) => agents_templates_within(permission::Reach::Tags(tags)),
                };
                agents_templates::Permission::Over { actions, within }
            }
            permission::agents_templates::Permission::Tags { actions, within, tags } => {
                let within = match within {
                    permission::agents_templates::Within::Any => Within::Any,
                    permission::agents_templates::Within::Attached => {
                        attached.agents_templates_tagging.push(Tagged { actions, tags });
                        return None;
                    }
                    permission::agents_templates::Within::Listed(listed) => agents_templates_within(permission::Reach::Listed(listed)),
                    permission::agents_templates::Within::Only(only) => agents_templates_within(permission::Reach::Tags(only)),
                };
                agents_templates::Permission::Tags { actions, within, tags }
            }
        }),
        permission::Grant::ToolsTemplates(permission) => Grant::ToolsTemplates(match permission {
            permission::tools_templates::Permission::Make(makes) => tools_templates::Permission::Make(makes),
            permission::tools_templates::Permission::Over { actions, within } => {
                let within = match within {
                    permission::tools_templates::Within::Any => Within::Any,
                    permission::tools_templates::Within::Attached => {
                        attached.tools_templates.extend(actions);
                        return None;
                    }
                    permission::tools_templates::Within::Listed(listed) => tools_templates_within(permission::Reach::Listed(listed)),
                    permission::tools_templates::Within::Only(tags) => tools_templates_within(permission::Reach::Tags(tags)),
                };
                tools_templates::Permission::Over { actions, within }
            }
            permission::tools_templates::Permission::Attach { actions, within, agents } => {
                let templates = match within {
                    permission::tools_templates::Within::Any => AttachingTemplates::Within(Within::Any),
                    permission::tools_templates::Within::Attached => AttachingTemplates::Attached,
                    permission::tools_templates::Within::Listed(listed) => AttachingTemplates::Within(tools_templates_within(permission::Reach::Listed(listed))),
                    permission::tools_templates::Within::Only(tags) => AttachingTemplates::Within(tools_templates_within(permission::Reach::Tags(tags))),
                };
                let agents = match agents {
                    permission::agents::Within::Any => AttachingAgents::Within(Within::Any),
                    permission::agents::Within::Attached => AttachingAgents::Attached,
                    permission::agents::Within::Itself => AttachingAgents::Itself,
                    permission::agents::Within::Agents(agents) => AttachingAgents::Within(agents_within(permission::Reach::Listed(permission::agents::Listed { agents }))),
                    permission::agents::Within::NeverActive => AttachingAgents::Within(Within::Only(never_active())),
                    permission::agents::Within::Only(tags) => AttachingAgents::Within(agents_within(permission::Reach::Tags(tags))),
                };
                match (templates, agents) {
                    (AttachingTemplates::Within(within), AttachingAgents::Within(agents)) => tools_templates::Permission::Attach { actions, within, agents },
                    (templates, agents) => {
                        attaching.push(Attaching { actions, templates, agents });
                        return None;
                    }
                }
            }
            permission::tools_templates::Permission::Tags { actions, within, tags } => {
                let within = match within {
                    permission::tools_templates::Within::Any => Within::Any,
                    permission::tools_templates::Within::Attached => {
                        attached.tools_templates_tagging.push(Tagged { actions, tags });
                        return None;
                    }
                    permission::tools_templates::Within::Listed(listed) => tools_templates_within(permission::Reach::Listed(listed)),
                    permission::tools_templates::Within::Only(only) => tools_templates_within(permission::Reach::Tags(only)),
                };
                tools_templates::Permission::Tags { actions, within, tags }
            }
        }),
        permission::Grant::PostgresCompartments(permission) => Grant::PostgresCompartments(match permission {
            permission::postgres_compartments::Permission::Over { actions, within } => postgres_compartments::Permission::Over {
                actions,
                within: postgres_compartments_within(within),
            },
            permission::postgres_compartments::Permission::Tags { actions, within, tags } => postgres_compartments::Permission::Tags {
                actions,
                within: postgres_compartments_within(within),
                tags,
            },
        }),
        permission::Grant::Tools(permission) => Grant::Tools(match permission {
            permission::tools::Permission::Over { actions, within } => {
                let within = match within {
                    permission::tools::Within::Any => Within::Any,
                    permission::tools::Within::Attached => {
                        attached.tools.extend(actions);
                        return None;
                    }
                    permission::tools::Within::Itself => {
                        own.tools.extend(actions);
                        return None;
                    }
                    permission::tools::Within::Tools(tools) => tools_within(permission::Reach::Listed(permission::tools::Listed { tools })),
                    permission::tools::Within::Only(tags) => tools_within(permission::Reach::Tags(tags)),
                };
                tools::Permission::Over { actions, within }
            }
            permission::tools::Permission::Tags { actions, within, tags } => {
                let within = match within {
                    permission::tools::Within::Any => Within::Any,
                    permission::tools::Within::Attached => {
                        attached.tools_tagging.push(Tagged { actions, tags });
                        return None;
                    }
                    permission::tools::Within::Itself => {
                        own.tools_tagging.push(Tagged { actions, tags });
                        return None;
                    }
                    permission::tools::Within::Tools(tools) => tools_within(permission::Reach::Listed(permission::tools::Listed { tools })),
                    permission::tools::Within::Only(only) => tools_within(permission::Reach::Tags(only)),
                };
                tools::Permission::Tags { actions, within, tags }
            }
        }),
        permission::Grant::Providers(permission) => Grant::Providers(match permission {
            permission::providers::Permission::Make(makes) => providers::Permission::Make(makes),
            permission::providers::Permission::Over { actions, within } => providers::Permission::Over {
                actions,
                within: providers_within(within),
            },
            permission::providers::Permission::Tags { actions, within, tags } => providers::Permission::Tags {
                actions,
                within: providers_within(within),
                tags,
            },
        }),
        permission::Grant::ProvidersDaemons(permission) => Grant::ProvidersDaemons(match permission {
            permission::providers_daemons::Permission::Over { actions, within } => providers_daemons::Permission::Over {
                actions,
                within: providers_daemons_within(within),
            },
        }),
        permission::Grant::Daemons(permission) => Grant::Daemons(match permission {
            permission::daemons::Permission::Make(makes) => daemons::Permission::Make(makes),
            permission::daemons::Permission::Over { actions, within } => daemons::Permission::Over {
                actions,
                within: daemons_within(within),
            },
            permission::daemons::Permission::Tags { actions, within, tags } => daemons::Permission::Tags {
                actions,
                within: daemons_within(within),
                tags,
            },
        }),
        permission::Grant::Accounts(permission) => Grant::Accounts(match permission {
            permission::accounts::Permission::Make(makes) => accounts::Permission::Make(makes),
            permission::accounts::Permission::Over { actions, within } => accounts::Permission::Over {
                actions,
                within: accounts_within(within),
            },
            permission::accounts::Permission::Tags { actions, within, tags } => accounts::Permission::Tags {
                actions,
                within: accounts_within(within),
                tags,
            },
        }),
        permission::Grant::Roles(permission) => Grant::Roles(match permission {
            permission::roles::Permission::Make(makes) => roles::Permission::Make(makes),
            permission::roles::Permission::Over { actions, within } => roles::Permission::Over {
                actions,
                within: roles_within(within),
            },
            permission::roles::Permission::Tags { actions, within, tags } => roles::Permission::Tags {
                actions,
                within: roles_within(within),
                tags,
            },
        }),
        permission::Grant::Volumes(permission) => Grant::Volumes(match permission {
            permission::volumes::Permission::Make(makes) => volumes::Permission::Make(makes),
            permission::volumes::Permission::Over { actions, within } => volumes::Permission::Over {
                actions,
                within: volumes_within(within),
            },
            permission::volumes::Permission::Tags { actions, within, tags } => volumes::Permission::Tags {
                actions,
                within: volumes_within(within),
                tags,
            },
        }),
        permission::Grant::Postgres(permission) => Grant::Postgres(permission),
        permission::Grant::Events(permission) => Grant::Events(permission),
        permission::Grant::Images(permission) => Grant::Images(match permission {
            permission::images::Permission::Over { actions, within } => images::Permission::Over {
                actions,
                within: images_within(within),
            },
        }),
        permission::Grant::Identities(permission) => Grant::Identities(match permission {
            permission::identities::Permission::Make(makes) => identities::Permission::Make(makes),
            permission::identities::Permission::Over { actions, within } => identities::Permission::Over {
                actions,
                within: identities_within(within),
            },
            permission::identities::Permission::Tags { actions, within, tags } => identities::Permission::Tags {
                actions,
                within: identities_within(within),
                tags,
            },
        }),
    })
}

impl<T> Within<T> {
    /// `"any"` as it is, and what is named carried through `f`.
    pub fn map<U>(self, f: impl FnOnce(T) -> U) -> Within<U> {
        match self {
            Within::Any => Within::Any,
            Within::Only(only) => Within::Only(f(only)),
        }
    }
}

/// The agents that have never been active, as the daemon's own agents
/// filter states them: what `never_active` reaches.
fn never_active() -> crate::daemon::endpoints::agents::list::client::request::Filter {
    use crate::daemon::endpoints::agents::list::client::request::{Active, Filter, History};
    Filter {
        active: Some(Active::History(History::Never)),
        ..Default::default()
    }
}

/// A declared reach as the daemon's `within`: `"any"` as it is, a list
/// as the filter `listed` makes of it, and tags as the filter `tags`
/// makes of them. The two filters are never one: a reach is a list or
/// tags and not both, so no filter made here names records and tags
/// together.
fn reach<L, F>(within: permission::Reach<L>, listed: impl FnOnce(L) -> F, tags: impl FnOnce(Tags) -> F) -> Within<F> {
    match within {
        permission::Reach::Any => Within::Any,
        permission::Reach::Listed(list) => Within::Only(listed(list)),
        permission::Reach::Tags(test) => Within::Only(tags(test)),
    }
}

fn agents_within(within: permission::Reach<permission::agents::Listed>) -> Within<crate::daemon::endpoints::agents::list::client::request::Filter> {
    reach(
        within,
        |listed| crate::daemon::endpoints::agents::list::client::request::Filter {
            agents: listed.agents,
            ..Default::default()
        },
        |tags| crate::daemon::endpoints::agents::list::client::request::Filter {
            all_tags: tags.all_tags,
            any_tags: tags.any_tags,
            ..Default::default()
        },
    )
}

fn agents_templates_within(within: permission::Reach<permission::agents_templates::Listed>) -> Within<crate::daemon::endpoints::agents::templates::list::client::request::Filter> {
    reach(
        within,
        |listed| crate::daemon::endpoints::agents::templates::list::client::request::Filter {
            ids: listed.ids,
            ..Default::default()
        },
        |tags| crate::daemon::endpoints::agents::templates::list::client::request::Filter {
            all_tags: tags.all_tags,
            any_tags: tags.any_tags,
            ..Default::default()
        },
    )
}

fn tools_templates_within(within: permission::Reach<permission::tools_templates::Listed>) -> Within<crate::daemon::endpoints::tools::templates::list::client::request::Filter> {
    reach(
        within,
        |listed| crate::daemon::endpoints::tools::templates::list::client::request::Filter {
            ids: listed.ids,
            ..Default::default()
        },
        |tags| crate::daemon::endpoints::tools::templates::list::client::request::Filter {
            all_tags: tags.all_tags,
            any_tags: tags.any_tags,
            ..Default::default()
        },
    )
}

fn tools_within(within: permission::Reach<permission::tools::Listed>) -> Within<crate::daemon::endpoints::tools::list::client::request::Filter> {
    reach(
        within,
        |listed| crate::daemon::endpoints::tools::list::client::request::Filter {
            tools: listed.tools,
            ..Default::default()
        },
        |tags| crate::daemon::endpoints::tools::list::client::request::Filter {
            all_tags: tags.all_tags,
            any_tags: tags.any_tags,
            ..Default::default()
        },
    )
}

fn accounts_within(within: permission::Reach<permission::accounts::Listed>) -> Within<crate::daemon::endpoints::accounts::list::client::request::Filter> {
    reach(
        within,
        |listed| crate::daemon::endpoints::accounts::list::client::request::Filter {
            identities: listed.identities,
            ..Default::default()
        },
        |tags| crate::daemon::endpoints::accounts::list::client::request::Filter {
            all_tags: tags.all_tags,
            any_tags: tags.any_tags,
            ..Default::default()
        },
    )
}

fn roles_within(within: permission::Reach<permission::roles::Listed>) -> Within<crate::daemon::endpoints::roles::list::client::request::Filter> {
    reach(
        within,
        |listed| crate::daemon::endpoints::roles::list::client::request::Filter {
            names: listed.names,
            ..Default::default()
        },
        |tags| crate::daemon::endpoints::roles::list::client::request::Filter {
            all_tags: tags.all_tags,
            any_tags: tags.any_tags,
            ..Default::default()
        },
    )
}

fn daemons_within(within: permission::Reach<permission::daemons::Listed>) -> Within<crate::daemon::endpoints::daemons::list::client::request::Filter> {
    reach(
        within,
        |listed| crate::daemon::endpoints::daemons::list::client::request::Filter {
            ids: listed.ids,
            ..Default::default()
        },
        |tags| crate::daemon::endpoints::daemons::list::client::request::Filter {
            all_tags: tags.all_tags,
            any_tags: tags.any_tags,
            ..Default::default()
        },
    )
}

fn identities_within(within: permission::Reach<permission::identities::Listed>) -> Within<crate::daemon::endpoints::identities::list::client::request::Filter> {
    reach(
        within,
        |listed| crate::daemon::endpoints::identities::list::client::request::Filter {
            identities: listed.identities,
            ..Default::default()
        },
        |tags| crate::daemon::endpoints::identities::list::client::request::Filter {
            all_tags: tags.all_tags,
            any_tags: tags.any_tags,
            ..Default::default()
        },
    )
}

fn volumes_within(within: permission::Reach<permission::volumes::Listed>) -> Within<crate::daemon::endpoints::volumes::list::client::request::Filter> {
    reach(
        within,
        |listed| crate::daemon::endpoints::volumes::list::client::request::Filter {
            volumes: listed.volumes,
            ..Default::default()
        },
        |tags| crate::daemon::endpoints::volumes::list::client::request::Filter {
            all_tags: tags.all_tags,
            any_tags: tags.any_tags,
            ..Default::default()
        },
    )
}

fn postgres_compartments_within(within: permission::Reach<permission::postgres_compartments::Listed>) -> Within<crate::daemon::endpoints::postgres::compartments::list::client::request::Filter> {
    reach(
        within,
        |listed| crate::daemon::endpoints::postgres::compartments::list::client::request::Filter {
            compartments: listed.compartments,
            ..Default::default()
        },
        |tags| crate::daemon::endpoints::postgres::compartments::list::client::request::Filter {
            all_tags: tags.all_tags,
            any_tags: tags.any_tags,
            ..Default::default()
        },
    )
}

fn providers_within(within: permission::Reach<permission::providers::Listed>) -> Within<providers::Reach> {
    reach(
        within,
        |listed| providers::Reach {
            identities: listed.identities,
            ..Default::default()
        },
        |tags| providers::Reach {
            all_tags: tags.all_tags,
            any_tags: tags.any_tags,
            ..Default::default()
        },
    )
}

fn providers_daemons_within(within: permission::Reach<permission::providers_daemons::Listed>) -> Within<providers::Reach> {
    reach(
        within,
        |listed| providers::Reach {
            identities: listed.identities,
            ..Default::default()
        },
        |tags| providers::Reach {
            all_tags: tags.all_tags,
            any_tags: tags.any_tags,
            ..Default::default()
        },
    )
}

fn images_within(within: permission::Reach<permission::images::Listed>) -> Within<providers::Reach> {
    reach(
        within,
        |listed| providers::Reach {
            identities: listed.identities,
            ..Default::default()
        },
        |tags| providers::Reach {
            all_tags: tags.all_tags,
            any_tags: tags.any_tags,
            ..Default::default()
        },
    )
}
