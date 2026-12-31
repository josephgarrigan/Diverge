//! Which entries of a log a delete may not part.

/// How far each entry of a log reaches: the number of the last entry it
/// may not be parted from, as the logs of one kind say it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reach {
    /// Every entry stands alone: an account's log.
    None,
    /// An ask reaches its finisher, and one with none reaches past the
    /// log's end: a tool's log, in which every ask is finished in the
    /// end. An ask is a `call` or a `read`.
    Asks,
    /// Every entry of a block reaches the block's last: an agent's log.
    /// A block is what the viewer draws as one thing. The rules:
    ///
    /// 1. **A tool call** is every fragment of it and its responses,
    ///    by the call's id, in one stretch of the agent's work: with no
    ///    `inactive` and no `undeployed` between. A call of an id that
    ///    has had its response is another call: a program may number its
    ///    calls anew at each turn.
    /// 2. **A structured decision** is it and its answers, by the log's
    ///    id, in one stretch as well.
    /// 3. **A text** is a run of `assistant_text_content`, with nothing
    ///    else drawn between; so are a reasoning and a refusal, each of
    ///    its own kind.
    /// 4. **What a sender said** is a run of user parts of one sender,
    ///    with nothing else drawn between: parts of no sender are all of
    ///    one.
    /// 5. **What draws nothing where it is ends no run**: `active`,
    ///    `inactive`, and a response or answers to an ask of their
    ///    stretch, which are drawn where the ask is. Anything else ends it.
    /// 6. **Any other entry is a block alone**, a response or answers to
    ///    no ask of their stretch among them.
    /// 7. **A block that may yet grow reaches past the log's end.** It is
    ///    one with no `inactive` and no `undeployed` after its last
    ///    entry, and is an ask of rule 1 or 2 with no answer; or a run
    ///    of rule 3 or 4 with nothing drawn after it. Once the agent has
    ///    ceased, it is taken to be whole.
    Blocks,
}

impl Reach {
    /// The SQL of it: common table expressions, each ending with a
    /// comma, the last of them `reach (index, last)`, which holds every
    /// entry that may reach further than itself. `last` is a `BIGINT`,
    /// `2147483648` past any log's end. The log's `owner` is the
    /// statement's `$1` and its `owner_type` the statement's `$2`;
    /// `span` holds the entries within the limits.
    ///
    /// No two entries are joined: they are sorted and grouped. A log
    /// just written has no statistics, and a join of it with itself may
    /// then be planned as every entry against every other.
    pub fn sql(self) -> &'static str {
        match self {
            Reach::None => "reach AS (SELECT NULL::INTEGER AS index, NULL::BIGINT AS last WHERE FALSE),",
            Reach::Asks => {
                "reach AS (
                     SELECT COALESCE(answers, index) AS index, COALESCE(MAX(index) FILTER (WHERE answers IS NOT NULL), 2147483648)::BIGINT AS last
                       FROM span WHERE type IN ('call', 'read') OR answers IS NOT NULL
                      GROUP BY COALESCE(answers, index)
                 ),"
            }
            // Looked at past the limits: to the end of the stretch they
            // fall in, where every ask of it is settled, and on to the
            // next entry that is drawn, which says whether a run goes on
            // past them. How far one does makes no difference.
            Reach::Blocks => {
                "settled AS MATERIALIZED (
                     -- As the index `logs_ends` is said, which this is read by.
                     SELECT index FROM diverge.logs
                      WHERE owner = $1 AND owner_type = 'agent'
                        AND index >= (SELECT COALESCE(MAX(index), 0) FROM span) AND type IN ('inactive', 'undeployed')
                      ORDER BY index LIMIT 1
                 ),
                 looked AS MATERIALIZED (
                     SELECT index FROM diverge.logs
                      WHERE owner = $1 AND owner_type = $2::TEXT::diverge.log_owner_type
                        AND index > (SELECT index FROM settled) AND type NOT IN ('active', 'inactive')
                      ORDER BY index LIMIT 1
                 ),
                 whole AS MATERIALIZED (
                     SELECT index, type, joins, COUNT(*) FILTER (WHERE type IN ('inactive', 'undeployed')) OVER (ORDER BY index) AS stretch
                       FROM diverge.logs
                      WHERE owner = $1 AND owner_type = $2::TEXT::diverge.log_owner_type
                        AND index <= COALESCE((SELECT index FROM looked), 2147483647)
                 ),
                 ceased AS MATERIALIZED (SELECT COALESCE(MAX(index), 0) AS last FROM whole WHERE type IN ('inactive', 'undeployed')),
                 -- Rules 1 and 2: each ask's and answer's thread, which an
                 -- ask of an id already answered begins anew.
                 said AS (
                     SELECT index, stretch, joins,
                            type IN ('assistant_tool_call', 'tool_response') AS call,
                            type IN ('assistant_tool_call', 'user_structured_decisions') AS ask,
                            LAG(type) OVER (PARTITION BY stretch, type IN ('assistant_tool_call', 'tool_response'), joins ORDER BY index) AS before
                       FROM whole WHERE type IN ('assistant_tool_call', 'tool_response', 'user_structured_decisions', 'structured_decisions_response')
                 ),
                 turned AS (
                     SELECT index, stretch, joins, call, ask,
                            COUNT(*) FILTER (WHERE ask AND before IN ('tool_response', 'structured_decisions_response')) OVER (PARTITION BY stretch, call, joins ORDER BY index) AS turn
                       FROM said
                 ),
                 threads AS MATERIALIZED (
                     SELECT index, ask,
                            MAX(index) OVER thread AS last,
                            BOOL_OR(ask) OVER thread AS asked,
                            BOOL_OR(NOT ask) OVER thread AS answered
                       FROM turned WINDOW thread AS (PARTITION BY stretch, call, joins, turn)
                 ),
                 -- Rules 3 to 5: what is drawn where it is, and which run
                 -- it may be of.
                 drawn AS (
                     SELECT index,
                            CASE WHEN type IN ('assistant_text_content', 'assistant_reasoning', 'assistant_refusal') THEN type::TEXT
                                 WHEN type IN ('user_text_content', 'user_image_content', 'user_audio_content', 'user_resource', 'user_resource_link') THEN 'user:' || COALESCE(joins, '')
                            END AS run
                       FROM whole
                      WHERE type NOT IN ('active', 'inactive', 'assistant_tool_call', 'tool_response', 'user_structured_decisions', 'structured_decisions_response')
                     UNION ALL
                     SELECT index, NULL AS run FROM threads WHERE ask OR NOT asked
                 ),
                 begun AS (
                     SELECT index, run, run IS NULL OR run IS DISTINCT FROM LAG(run) OVER (ORDER BY index) AS begins FROM drawn
                 ),
                 numbered AS (
                     SELECT index, run, COUNT(*) FILTER (WHERE begins) OVER (ORDER BY index) AS number FROM begun
                 ),
                 runs AS (
                     SELECT index, run, MAX(index) OVER (PARTITION BY number) AS last, MAX(index) OVER () AS latest FROM numbered
                 ),
                 -- Rules 6 and 7.
                 reach AS (
                     SELECT index, CASE WHEN asked AND NOT answered AND last > (SELECT last FROM ceased) THEN 2147483648 ELSE last::BIGINT END AS last
                       FROM threads WHERE asked
                     UNION ALL
                     SELECT index, CASE WHEN last = latest AND last > (SELECT last FROM ceased) THEN 2147483648 ELSE last::BIGINT END AS last
                       FROM runs WHERE run IS NOT NULL
                 ),"
            }
        }
    }
}
