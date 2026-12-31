//! What an agent's delete takes with it, and what keeps it from that.

use diverge_sdk::civilization::authorizer::Named;
use sqlx::PgConnection;

use crate::store::tools::{self, Tool};
use crate::store::{self, AgentId, ToolId, agents_templates};

/// What is deleted with an agent.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Going {
    /// The tools: every one the agent owns, and every one made from
    /// `templates`, which may be nobody's in particular.
    pub tools: Vec<Tool>,
    /// The tool templates, by id.
    pub templates: Vec<String>,
}

/// What `agent`'s delete takes with it; or what names a tool that would
/// go its authorizer, and stays, which refuses the delete. The rules:
///
/// 1. **Every tool the agent owns goes.**
/// 2. **A tool template that names one that goes, goes too, where it is
///    the agent's alone**: a tool was made from it, and every tool made
///    from it is one the agent owns, or one that is nobody's in
///    particular and that the agent has and no other agent does; and no
///    agent template lists it. The template's tools go with it, and so on for what names
///    those. It could not stay: the tool it names is never there again.
/// 3. **Anything else that names one that goes refuses the delete**: an
///    account, an agent template, or a tool template that is not the
///    agent's alone. Each can be edited, deleted or let go of first.
///
/// It ends: each round takes in a template it had not. The caller holds
/// the [lock](tools::lock) of the template of every tool the agent has or
/// owns. Every template rule 2 takes in is among those, so none of them
/// comes to have another tool or an agent template that lists it, nor any
/// tool that goes another agent or another that names it, before the caller's transaction ends.
pub async fn going(conn: &mut PgConnection, agent: AgentId) -> Result<Result<Going, Named>, store::Error> {
    // Rule 1.
    let mut going = Going { tools: tools::of_owner_agent(conn, agent).await?, templates: Vec::new() };
    loop {
        let ids: Vec<ToolId> = going.tools.iter().map(|tool| tool.id).collect();
        let mut named = tools::named::of(conn, &ids).await?;
        named.tool_templates.retain(|template| !going.templates.contains(template));
        // Rule 2.
        let mut found = false;
        for template in &named.tool_templates {
            let made = tools::of_template(conn, template, false).await?;
            if agents_templates::lists(conn, template).await? || !alone(conn, &made, agent).await? {
                continue;
            }
            found = true;
            going.templates.push(template.clone());
            for tool in made {
                if !going.tools.iter().any(|one| one.id == tool.id) {
                    going.tools.push(tool);
                }
            }
        }
        if found {
            continue;
        }
        // Rule 3.
        return Ok(if named.is_empty() { Ok(going) } else { Err(named) });
    }
}

/// Whether `made`, every tool of one template, is `agent`'s alone, of
/// rule 2 of [`going`].
async fn alone(conn: &mut PgConnection, made: &[Tool], agent: AgentId) -> Result<bool, store::Error> {
    for tool in made {
        let own = match tool.owner_agent {
            Some(owner) => owner == agent,
            None => {
                let holds = tools::holds::of_tool(conn, tool.id).await?;
                !holds.is_empty() && holds.iter().all(|hold| hold.agent == agent)
            }
        };
        if !own {
            return Ok(false);
        }
    }
    Ok(!made.is_empty())
}
