-- The daemon's own schema, in the database it serves. Every statement
-- is idempotent, so this runs at every start.

CREATE SCHEMA IF NOT EXISTS diverge;

-- Nothing that is not the daemon reads these tables: no role but the
-- daemon's has any business in this schema.
REVOKE ALL ON SCHEMA diverge FROM PUBLIC;

-- A database a 1.0.3 daemon made, brought forward: once, and for good.
-- A 1.0.3 daemon kept tools in three families of records — standalone
-- tools, attached to agents and to agent templates by request;
-- dependency tools, declared by agents' programs; and connected tools,
-- other daemons' held here. This daemon keeps one, a tool being a tool
-- template and an owner, and reads no record of the three. The rules:
--
-- 1. **Asked once, by one name.** `dependency_attachments` is a table
--    1.0.3 made and this schema never does: where it is not there, the
--    database is this schema's own and nothing below is run. That is
--    the whole of what a start pays for this block from then on.
-- 2. **What survives is made readable.** An agent, an account, a role,
--    a provider's record and a remote daemon's are kept. What of them
--    names a 1.0.3 tool is rewritten, since this daemon reads every
--    record strictly:
--    - a role's grants lose every grant of the four tool kinds 1.0.3
--      had, and the `attach` action over agent templates, which
--      attached a tool to every agent of one; a grant over agents that
--      reached by the dependency templates they declared reaches by the
--      tool templates they have;
--    - a grant over compartments that reached by the two tool kinds
--      1.0.3 had reaches by the one kind, `tool`; and one that named
--      compartments one by one names those of them that are no 1.0.3
--      tool's and no 1.0.3 tool template's — a grant left naming none
--      is taken out whole, since a grant that names none reaches all;
--    - an agent's declared permissions are emptied: its next start
--      declares them anew;
--    - a creator that is a 1.0.3 tool is the tool as this daemon names
--      one, by its template and its owner — a standalone tool's owner
--      nobody in particular, its index and its name let go — which
--      names a tool that is no longer there, as a creator may;
--    - a compartment of a tool's own, or of a tool template, is taken
--      off record, its database left where it is and read by nothing;
--      a tool image's compartment is kept, as a tool's.
-- 3. **Every tool record is dropped**, and the graph of events, whose
--    rows held tools by their rows. Nothing of them can be read by this
--    daemon, and two of the tables would refuse the delete of a remote
--    daemon's record and of an agent template for good. An agent's
--    program declares its tools again at its next start; a tool an
--    account attached is listed on the agent again by an edit.
-- 4. **In one statement.** The block is one transaction of its own: a
--    start cut short leaves the database as 1.0.3 left it, and the
--    next start does all of it.
DO $forward$
DECLARE
    held RECORD;
BEGIN
    IF to_regclass('diverge.dependency_attachments') IS NULL THEN
        RETURN;
    END IF;
    DROP TABLE IF EXISTS
        diverge.events,
        diverge.connected_template_attachments,
        diverge.connected_attachments,
        diverge.connected_standalone_tools,
        diverge.template_attachments,
        diverge.attachments,
        diverge.tools,
        diverge.tools_templates,
        diverge.dependencies,
        diverge.dependency_tools,
        diverge.dependency_attachments
        CASCADE;
    DELETE FROM diverge.counters WHERE key LIKE 'tools:%' OR key LIKE 'dependency_tools:%';
    UPDATE diverge.roles AS role SET grants = COALESCE((
        SELECT jsonb_agg(reached.granted ORDER BY given.place)
          FROM jsonb_array_elements(role.grants) WITH ORDINALITY AS given(granted, place)
         CROSS JOIN LATERAL (
            SELECT CASE
                WHEN jsonb_typeof(given.granted #> '{agents_templates,actions}') = 'array'
                THEN jsonb_set(given.granted, '{agents_templates,actions}', (given.granted #> '{agents_templates,actions}') - 'attach')
                ELSE given.granted
            END AS granted
         ) AS unattached
         CROSS JOIN LATERAL (
            SELECT CASE
                WHEN jsonb_typeof(unattached.granted #> '{agents,within}') = 'object'
                     AND (unattached.granted #> '{agents,within}') ? 'dependency_tool_templates'
                THEN jsonb_set(
                    unattached.granted #- '{agents,within,dependency_tool_templates}',
                    '{agents,within,tool_templates}',
                    unattached.granted #> '{agents,within,dependency_tool_templates}')
                ELSE unattached.granted
            END AS granted
         ) AS reached
         WHERE NOT (given.granted ?| ARRAY['standalone_tools', 'standalone_tools_templates', 'connected_standalone_tools', 'dependency_tools'])
    ), '[]'::jsonb);
    -- A grant over compartments, narrowed to what this daemon names.
    UPDATE diverge.roles AS role SET grants = COALESCE((
        SELECT jsonb_agg(
                   CASE
                       WHEN fixed.kinds IS NOT NULL AND fixed.kept IS NOT NULL
                       THEN jsonb_set(jsonb_set(given.granted, '{postgres_compartments,within,kinds}', fixed.kinds),
                                      '{postgres_compartments,within,compartments}', fixed.kept)
                       WHEN fixed.kinds IS NOT NULL
                       THEN jsonb_set(given.granted, '{postgres_compartments,within,kinds}', fixed.kinds)
                       WHEN fixed.kept IS NOT NULL
                       THEN jsonb_set(given.granted, '{postgres_compartments,within,compartments}', fixed.kept)
                       ELSE given.granted
                   END ORDER BY given.place)
          FROM jsonb_array_elements(role.grants) WITH ORDINALITY AS given(granted, place)
         CROSS JOIN LATERAL (
            SELECT CASE
                WHEN jsonb_typeof(given.granted #> '{postgres_compartments,within}') = 'object'
                THEN given.granted #> '{postgres_compartments,within}'
            END AS within
         ) AS had
         CROSS JOIN LATERAL (
            SELECT
                (SELECT jsonb_agg(DISTINCT CASE
                            WHEN kind.named IN ('"standalone_tool"'::jsonb, '"dependency_tool"'::jsonb) THEN '"tool"'::jsonb
                            ELSE kind.named
                        END)
                   FROM jsonb_array_elements(had.within -> 'kinds') AS kind(named)) AS kinds,
                (SELECT jsonb_agg(listed.named ORDER BY listed.place)
                   FROM jsonb_array_elements(had.within -> 'compartments') WITH ORDINALITY AS listed(named, place)
                  WHERE NOT COALESCE((listed.named -> 'instance') ?| ARRAY['tool', 'dependency'], false)
                    AND COALESCE(listed.named #>> '{template,kind}', 'agent') NOT IN ('standalone_tool', 'dependency_tool')) AS kept,
                COALESCE(jsonb_array_length(had.within -> 'compartments'), 0) AS listed
         ) AS fixed
         WHERE fixed.listed = 0 OR fixed.kept IS NOT NULL
    ), '[]'::jsonb);
    UPDATE diverge.agents SET permissions = '[]';
    FOR held IN
        SELECT table_name FROM information_schema.columns
         WHERE table_schema = 'diverge' AND column_name = 'creator'
    LOOP
        EXECUTE format($sql$
            UPDATE diverge.%I
               SET creator = jsonb_build_object('type', 'tool', 'template', creator #> '{dependency,template}', 'owner', creator #> '{dependency,owner}')
             WHERE creator ->> 'type' = 'tool' AND creator ? 'dependency'
        $sql$, held.table_name);
        EXECUTE format($sql$
            UPDATE diverge.%I
               SET creator = jsonb_build_object('type', 'tool', 'template', creator #> '{record,template}', 'owner', '"template"'::jsonb)
             WHERE creator ->> 'type' = 'tool' AND creator ? 'record'
        $sql$, held.table_name);
    END LOOP;
    DELETE FROM diverge.postgres_compartments
     WHERE kind IN ('standalone_tool', 'dependency_tool') AND NOT (compartment ? 'image');
    UPDATE diverge.postgres_compartments SET kind = 'tool'
     WHERE kind IN ('standalone_tool', 'dependency_tool');
END
$forward$;

CREATE TABLE IF NOT EXISTS diverge.accounts (
    id          BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    -- The identity the account is: the issuer and the subject of the
    -- token a client presents, one account per identity.
    issuer      TEXT NOT NULL,
    subject     TEXT NOT NULL,
    description TEXT,
    -- Sorted bytewise, deduplicated, rewritten whole.
    tags        TEXT[] NOT NULL DEFAULT '{}',
    -- When a client's first connection as it last began, or its last
    -- one ended.
    last_connected TIMESTAMPTZ,
    created     TIMESTAMPTZ NOT NULL DEFAULT now(),
    -- The wire's Creator, as JSON.
    creator     JSONB NOT NULL,
    UNIQUE (issuer, subject)
);

CREATE TABLE IF NOT EXISTS diverge.roles (
    id          BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    -- One role per name, and the name never changes.
    name        TEXT NOT NULL UNIQUE,
    description TEXT,
    -- The wire's grants, as JSON, in the order they were given.
    grants      JSONB NOT NULL DEFAULT '[]',
    tags        TEXT[] NOT NULL DEFAULT '{}',
    created     TIMESTAMPTZ NOT NULL DEFAULT now(),
    creator     JSONB NOT NULL
);

-- Which account holds which role. An account deleted takes its
-- holdings with it; a role held by any account is not deleted, which
-- is the roles delete's InUse.
CREATE TABLE IF NOT EXISTS diverge.account_roles (
    account BIGINT NOT NULL REFERENCES diverge.accounts (id) ON DELETE CASCADE,
    role    BIGINT NOT NULL REFERENCES diverge.roles (id) ON DELETE RESTRICT,
    PRIMARY KEY (account, role)
);

CREATE INDEX IF NOT EXISTS account_roles_role ON diverge.account_roles (role);

-- A template is held by the hash of its own JSON; a deleted one keeps
-- its row, so that one made anew is the one that was deleted, with the
-- first create's creator and time.
CREATE TABLE IF NOT EXISTS diverge.agents_templates (
    id       TEXT PRIMARY KEY,
    template JSONB NOT NULL,
    tags     TEXT[] NOT NULL DEFAULT '{}',
    created  TIMESTAMPTZ NOT NULL DEFAULT now(),
    creator  JSONB NOT NULL,
    deleted  BOOLEAN NOT NULL DEFAULT false
);

-- A tool template: made by a create, or by an agent's registration
-- that declares one the daemon has none of, and the same template
-- either way. Nothing removes one but its own delete, which is refused
-- while a tool is made from it.
CREATE TABLE IF NOT EXISTS diverge.tools_templates (
    id       TEXT PRIMARY KEY,
    template JSONB NOT NULL,
    tags     TEXT[] NOT NULL DEFAULT '{}',
    created  TIMESTAMPTZ NOT NULL DEFAULT now(),
    creator  JSONB NOT NULL,
    deleted  BOOLEAN NOT NULL DEFAULT false
);

-- The once-and-for-all index of a container among those made the same
-- way: one row per way, advanced in the transaction that makes the
-- container, so a crash mid-create never hands one number to two.
CREATE TABLE IF NOT EXISTS diverge.counters (
    key         TEXT PRIMARY KEY,
    next        BIGINT NOT NULL
);

-- A compartment of the database a container reaches: one login role
-- and one database of the same name, which `role` is. On record from
-- the moment what it is of is made — an agent or a tool — whether or
-- not its role has been made yet, which the first
-- connection that names it does. `compartment` is it whole, as the
-- wire names it, an agent in it by its template and index; `kind` is
-- what kind of container it is of: `agent` or `tool`.
CREATE TABLE IF NOT EXISTS diverge.postgres_compartments (
    role        TEXT PRIMARY KEY,
    compartment JSONB NOT NULL,
    kind        TEXT NOT NULL,
    tags        TEXT[] NOT NULL DEFAULT '{}',
    created     TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- A compartment taken off record whose database and role are still
-- to be dropped: put here in the transaction that takes it off
-- record, since a database cannot be dropped inside one, and taken
-- out once both are gone. What a crash left here is dropped at the
-- next start.
CREATE TABLE IF NOT EXISTS diverge.postgres_compartments_dropping (
    role        TEXT PRIMARY KEY
);

-- A compartment whose database was made whole: made, its `PUBLIC`
-- given nothing on it or on its `public`, and opened. A database that
-- is there with no row here was cut short by a crash, and its making
-- is finished; one with a row is the owner's, as the owner has left
-- it. Taken out with the compartment's drop.
CREATE TABLE IF NOT EXISTS diverge.postgres_compartments_made (
    role        TEXT PRIMARY KEY
);

-- An agent: a template plus what its create added. The container is
-- work made from the row, never the row.
CREATE TABLE IF NOT EXISTS diverge.agents (
    id                    BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    template              TEXT NOT NULL,
    index                 BIGINT NOT NULL,
    name                  TEXT UNIQUE,
    -- What the agent has beside its template: its own provider, an
    -- identity, where the template names none; volume mounts on the
    -- provider in effect; FUSE mounts. The template's own are the
    -- template's, and are never copied here. No account: an agent
    -- holds none.
    provider              JSONB,
    volume_mounts         JSONB NOT NULL DEFAULT '[]',
    fuse_file_mounts      JSONB NOT NULL DEFAULT '[]',
    fuse_directory_mounts JSONB NOT NULL DEFAULT '[]',
    -- What its container declared it may ask of the daemon at its
    -- registration when it last started; empty for none.
    permissions           JSONB NOT NULL DEFAULT '[]',
    -- The provider it was last deployed on.
    last_provider         JSONB,
    -- When its container last came up or went down.
    last_deployed         TIMESTAMPTZ,
    -- When it last began or ceased working: an agent's loop, a tool's
    -- calls and reads in flight.
    last_active           TIMESTAMPTZ,
    tags                  TEXT[] NOT NULL DEFAULT '{}',
    created               TIMESTAMPTZ NOT NULL DEFAULT now(),
    creator               JSONB NOT NULL,
    UNIQUE (template, index)
);

-- The tags on a volume: the one thing the daemon keeps of one, which
-- is its provider's and listed by it. One row per tagged volume; a
-- volume whose tags are all taken off has none.
CREATE TABLE IF NOT EXISTS diverge.volume_tags (
    provider    JSONB NOT NULL,
    name        TEXT NOT NULL,
    tags        TEXT[] NOT NULL DEFAULT '{}',
    PRIMARY KEY (provider, name)
);

-- The providers the daemon works with: one record per provider
-- identity, with the direction its connection is made in — the
-- provider's dialling in from the addresses it may, or the address the
-- daemon dials — what the daemon announces itself with on it, when it
-- does, whether the daemon accepts other daemons and listens for
-- messages through it, and whether it is enabled.
CREATE TABLE IF NOT EXISTS diverge.providers (
    issuer      TEXT NOT NULL,
    subject     TEXT NOT NULL,
    direction   JSONB NOT NULL,
    announcement   TEXT,
    accept_daemons BOOLEAN NOT NULL DEFAULT TRUE,
    messageable    BOOLEAN NOT NULL DEFAULT FALSE,
    enabled     BOOLEAN NOT NULL DEFAULT TRUE,
    description TEXT NOT NULL DEFAULT '',
    tags        TEXT[] NOT NULL DEFAULT '{}',
    created     TIMESTAMPTZ NOT NULL,
    creator     JSONB NOT NULL,
    PRIMARY KEY (issuer, subject),
    CONSTRAINT providers_direction CHECK (direction->>'direction' IN ('incoming', 'outgoing'))
);

-- The remote daemons this daemon reaches: one record per account of
-- ours on one of them. Several records may name the same remote. Keyed
-- by the ID, the hash of the remote, our identity and the route filters
-- — the u64 bit-cast to a BIGINT — so none of those is ever changed.
CREATE TABLE IF NOT EXISTS diverge.daemons (
    id               BIGINT PRIMARY KEY,
    description      TEXT NOT NULL DEFAULT '',
    daemon_issuer    TEXT NOT NULL,
    daemon_subject   TEXT NOT NULL,
    identity_issuer  TEXT NOT NULL,
    identity_subject TEXT NOT NULL,
    -- The route filters: the providers, the IPs and the addresses a
    -- route to the remote must be among; NULL or empty, no filter.
    providers        JSONB,
    ips              JSONB,
    addresses        JSONB,
    tags             TEXT[] NOT NULL DEFAULT '{}',
    created          TIMESTAMPTZ NOT NULL,
    creator          JSONB NOT NULL
);

-- A tool: a tool template under one owner. The container is work
-- made from the row, never the row. `scope` says whose it is:
--
-- - `instance`: one agent's, `owner_agent`, as its template's image's
--   scope says; one per template and agent, gone with the agent.
-- - `template`: nobody's in particular, as the image's scope says; one
--   per template, lazy or eager alike.
-- - `remote`: another daemon's, which runs it: `daemon` the record of
--   it, `route` the records the connect is relayed along beyond it,
--   and `remote_agent` the agent the tool is for there, as the listing
--   named it, or null for one that is nobody's in particular there.
--   One per template and place. Its template is no row of
--   `tools_templates`: this daemon knows only its id.
--
-- No request makes a row or removes one. A row is made by the first
-- agent that has the tool — see `tools_holds` — and removed once
-- nothing has it: no hold, and no connect open on it, which the daemon
-- counts while it runs and so finds none of after a start.
CREATE TABLE IF NOT EXISTS diverge.tools (
    id             BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    template       TEXT NOT NULL,
    -- `instance`, `template` or `remote`.
    scope          TEXT NOT NULL,
    owner_agent    BIGINT REFERENCES diverge.agents(id) ON DELETE CASCADE,
    daemon         BIGINT REFERENCES diverge.daemons (id) ON DELETE RESTRICT,
    route          BIGINT[] NOT NULL DEFAULT '{}',
    -- The wire's agent reference, as JSON.
    remote_agent   JSONB,
    tags           TEXT[] NOT NULL DEFAULT '{}',
    -- What its container declared it may ask of the daemon at its
    -- registration when it last started; empty for none.
    permissions    JSONB NOT NULL DEFAULT '[]',
    -- When its container last came up or went down; a remote tool's,
    -- when this daemon's connect to it last opened or closed.
    last_deployed  TIMESTAMPTZ,
    -- When its calls and reads in flight last began or ceased.
    last_active    TIMESTAMPTZ,
    created        TIMESTAMPTZ NOT NULL DEFAULT now(),
    creator        JSONB NOT NULL,
    CONSTRAINT tools_scope CHECK (
        (scope = 'instance' AND owner_agent IS NOT NULL AND daemon IS NULL AND remote_agent IS NULL)
        OR (scope = 'template' AND owner_agent IS NULL AND daemon IS NULL AND remote_agent IS NULL)
        OR (scope = 'remote' AND owner_agent IS NULL AND daemon IS NOT NULL)
    )
);
CREATE UNIQUE INDEX IF NOT EXISTS tools_per_agent
    ON diverge.tools (template, owner_agent) WHERE scope = 'instance';
CREATE UNIQUE INDEX IF NOT EXISTS tools_per_template
    ON diverge.tools (template) WHERE scope = 'template';
CREATE UNIQUE INDEX IF NOT EXISTS tools_per_place
    ON diverge.tools (template, daemon, route, remote_agent) NULLS NOT DISTINCT WHERE scope = 'remote';
CREATE INDEX IF NOT EXISTS tools_template ON diverge.tools (template);
CREATE INDEX IF NOT EXISTS tools_owner_agent ON diverge.tools (owner_agent);
CREATE INDEX IF NOT EXISTS tools_daemon ON diverge.tools (daemon);

-- An agent that has a tool, and how. `declared`: its last registration
-- declared the tool's template, at that time — a registration that
-- declares it again moves it forward, and one that does not sets it
-- null. `listed`: its record lists the template, which an edit of the
-- agent's `tools` sets and clears. A row is there while either holds,
-- and removed when neither does. `seq` is the order the agent first
-- came to have the tool, which is the order it is served its tools in.
CREATE TABLE IF NOT EXISTS diverge.tools_holds (
    tool        BIGINT NOT NULL REFERENCES diverge.tools(id) ON DELETE CASCADE,
    agent       BIGINT NOT NULL REFERENCES diverge.agents(id) ON DELETE CASCADE,
    seq         BIGINT GENERATED ALWAYS AS IDENTITY,
    declared    TIMESTAMPTZ,
    listed      BOOLEAN NOT NULL DEFAULT false,
    PRIMARY KEY (tool, agent),
    CONSTRAINT tools_holds_held CHECK (declared IS NOT NULL OR listed)
);
CREATE INDEX IF NOT EXISTS tools_holds_agent ON diverge.tools_holds (agent);

-- The tags on the host's identities: an identity is a file under the
-- root's identities/, never a record, so its tags are kept here by its
-- issuer and its subject, one row per tagged identity.
CREATE TABLE IF NOT EXISTS diverge.identity_tags (
    issuer      TEXT NOT NULL,
    subject     TEXT NOT NULL,
    tags        TEXT[] NOT NULL DEFAULT '{}',
    PRIMARY KEY (issuer, subject)
);

-- What the daemon has learnt of an image's /.diverge/DIVERGE.md, by digest: a
-- digest is the image, so an answer found once is the answer for good.
-- `document` is the document parsed. Only a document is recorded: an
-- image that ships none, or one that does not parse, has no row.
CREATE TABLE IF NOT EXISTS diverge.image_info (
    digest   TEXT PRIMARY KEY,
    document JSONB NOT NULL
);

-- The icons the daemon has read of an image, by digest and by which of
-- the three: `icon` is 'svg', '512' or '64', for the image's icon.svg,
-- icon-512.png or icon-64.png, and `bytes` the file, at most 1048576
-- bytes and a valid image of its kind. Only an icon is recorded: an image that ships none, one too
-- large, and a failure have no row.
CREATE TABLE IF NOT EXISTS diverge.image_icons (
    digest TEXT NOT NULL,
    icon   TEXT NOT NULL,
    bytes  BYTEA NOT NULL,
    PRIMARY KEY (digest, icon)
);

-- The graph of who sent to whom through the daemon: one row per
-- sender and receiver, with a count raised at every occurrence since
-- the first, and never timed: the id orders the edges by when each
-- was added. Each end is its kind and the columns that kind uses: an
-- account by its identity, compared by value since an administrator
-- has no account row, its edges deleted by the account's delete; an
-- agent or a tool by its row, so its
-- delete — or the delete of what it went with — takes its edges.
CREATE TABLE IF NOT EXISTS diverge.events (
    id                  BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    -- `account`, `agent` or `tool`.
    sender_kind         TEXT NOT NULL,
    sender_issuer       TEXT,
    sender_subject      TEXT,
    sender_agent        BIGINT REFERENCES diverge.agents(id) ON DELETE CASCADE,
    sender_tool         BIGINT REFERENCES diverge.tools(id) ON DELETE CASCADE,
    -- `account`, `agent` or `tool`.
    receiver_kind       TEXT NOT NULL,
    receiver_issuer     TEXT,
    receiver_subject    TEXT,
    receiver_agent      BIGINT REFERENCES diverge.agents(id) ON DELETE CASCADE,
    receiver_tool       BIGINT REFERENCES diverge.tools(id) ON DELETE CASCADE,
    count               BIGINT NOT NULL DEFAULT 1,
    CONSTRAINT events_sender CHECK (
        (sender_kind = 'account' AND sender_issuer IS NOT NULL AND sender_subject IS NOT NULL
            AND sender_agent IS NULL AND sender_tool IS NULL)
        OR (sender_kind = 'agent' AND sender_agent IS NOT NULL AND sender_issuer IS NULL
            AND sender_subject IS NULL AND sender_tool IS NULL)
        OR (sender_kind = 'tool' AND sender_tool IS NOT NULL AND sender_issuer IS NULL
            AND sender_subject IS NULL AND sender_agent IS NULL)
    ),
    CONSTRAINT events_receiver CHECK (
        (receiver_kind = 'account' AND receiver_issuer IS NOT NULL AND receiver_subject IS NOT NULL
            AND receiver_agent IS NULL AND receiver_tool IS NULL)
        OR (receiver_kind = 'agent' AND receiver_agent IS NOT NULL AND receiver_issuer IS NULL
            AND receiver_subject IS NULL AND receiver_tool IS NULL)
        OR (receiver_kind = 'tool' AND receiver_tool IS NOT NULL AND receiver_issuer IS NULL
            AND receiver_subject IS NULL AND receiver_agent IS NULL)
    ),
    CONSTRAINT events_edge UNIQUE NULLS NOT DISTINCT (sender_kind, sender_issuer, sender_subject, sender_agent, sender_tool,
        receiver_kind, receiver_issuer, receiver_subject, receiver_agent, receiver_tool)
);
CREATE INDEX IF NOT EXISTS events_sender_agent ON diverge.events (sender_agent);
CREATE INDEX IF NOT EXISTS events_receiver_agent ON diverge.events (receiver_agent);
CREATE INDEX IF NOT EXISTS events_sender_tool ON diverge.events (sender_tool);
CREATE INDEX IF NOT EXISTS events_receiver_tool ON diverge.events (receiver_tool);

-- The tags of an administrator: an identity the daemon's configuration
-- names that is no account's. An administrator is an account that is
-- not stored, so this is all of it there is here, and a row is there
-- only once its tags were asked for to be changed. An identity that
-- has an account is that account, whose tags are its own row's, and a
-- row of it here is read by nothing.
CREATE TABLE IF NOT EXISTS diverge.admin_tags (
    issuer  TEXT NOT NULL,
    subject TEXT NOT NULL,
    -- Sorted bytewise, deduplicated, rewritten whole.
    tags    TEXT[] NOT NULL DEFAULT '{}',
    PRIMARY KEY (issuer, subject)
);
