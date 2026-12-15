//! One end of an edge, as the store holds it.

use diverge_sdk::daemon::creator::Creator;
use diverge_sdk::daemon::endpoints::events::Party;
use diverge_sdk::daemon::key::{self, Owner};
use sqlx::postgres::PgRow;
use sqlx::{PgConnection, Row as _};

use crate::store::Error;

/// One end's columns, as an events row holds them: its kind, and the
/// identity or the one row that kind names, the rest absent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Columns {
    /// `account`, `agent` or `tool`.
    pub kind: &'static str,
    /// An account's issuer.
    pub issuer: Option<String>,
    /// An account's subject.
    pub subject: Option<String>,
    /// An agent's row.
    pub agent: Option<i64>,
    /// A tool's row.
    pub tool: Option<i64>,
}

impl Columns {
    /// Nothing set, of `kind`: what each variant fills one member of.
    fn of(kind: &'static str) -> Columns {
        Columns { kind, issuer: None, subject: None, agent: None, tool: None }
    }
}

/// The columns the seam's `creator` is, by the rows it names: the
/// client by its identity; an agent by its template and its index; a
/// tool by its
/// template and its owner, an owning agent read by its template and
/// its index. `None` when the row is gone — deleted between the
/// exchange and its recording — so there is no edge to record; and
/// for another daemon's tool, which is no party.
pub async fn resolve(conn: &mut PgConnection, creator: &Creator) -> Result<Option<Columns>, Error> {
    let found: Option<i64> = match creator {
        Creator::Client(client) => {
            return Ok(Some(Columns {
                issuer: Some(client.identity.issuer.clone()),
                subject: Some(client.identity.subject.clone()),
                ..Columns::of("account")
            }));
        }
        Creator::Agent(agent) => {
            let found = sqlx::query_scalar("SELECT id FROM diverge.agents WHERE template = $1 AND index = $2")
                .bind(&agent.template)
                .bind(i64::try_from(agent.index).unwrap_or(i64::MAX))
                .fetch_optional(&mut *conn)
                .await?;
            return Ok(found.map(|id| Columns { agent: Some(id), ..Columns::of("agent") }));
        }
        Creator::Tool(tool) => match &tool.owner {
            Owner::Agent(agent) => {
                sqlx::query_scalar(
                    "SELECT t.id FROM diverge.tools t JOIN diverge.agents a ON a.id = t.owner_agent \
                     WHERE t.template = $1 AND t.scope = 'instance' AND a.template = $2 AND a.index = $3",
                )
                .bind(&tool.template)
                .bind(&agent.template)
                .bind(i64::try_from(agent.index).unwrap_or(i64::MAX))
                .fetch_optional(&mut *conn)
                .await?
            }
            Owner::Template => {
                sqlx::query_scalar("SELECT id FROM diverge.tools WHERE template = $1 AND scope = 'template'")
                    .bind(&tool.template)
                    .fetch_optional(&mut *conn)
                    .await?
            }
            Owner::Daemon(_) => None,
        },
    };
    Ok(found.map(|id| Columns { tool: Some(id), ..Columns::of("tool") }))
}

/// The party one end of a row of [`all`](super::all) is, `side` being
/// `sender` or `receiver`: its kind, and the identity or what names
/// the row it is — an agent's template and index, joined in as
/// `<side>_template` and `<side>_index`; a tool's template, and its
/// owning agent's template and index where it has one, joined in as
/// `<side>_owner_template` and `<side>_owner_index`.
pub(super) fn party(row: &PgRow, side: &str) -> Result<Party, Error> {
    let kind: String = row.try_get(format!("{side}_kind").as_str())?;
    if kind == "account" {
        return Ok(Party::Account {
            issuer: row.try_get(format!("{side}_issuer").as_str())?,
            subject: row.try_get(format!("{side}_subject").as_str())?,
        });
    }
    let template: String = row.try_get(format!("{side}_template").as_str())?;
    match kind.as_str() {
        "agent" => {
            let index: i64 = row.try_get(format!("{side}_index").as_str())?;
            Ok(Party::Agent { template, index: u64::try_from(index).unwrap_or(0) })
        }
        "tool" => {
            let owner_template: Option<String> = row.try_get(format!("{side}_owner_template").as_str())?;
            let owner_index: Option<i64> = row.try_get(format!("{side}_owner_index").as_str())?;
            let owner = match (owner_template, owner_index) {
                (Some(template), Some(index)) => Owner::Agent(key::Agent { template, index: u64::try_from(index).unwrap_or(0), name: None }),
                _ => Owner::Template,
            };
            Ok(Party::Tool { template, owner })
        }
        _ => Err(Error::Json(serde::de::Error::custom(format!("`{kind}` is not an event party's kind")))),
    }
}
