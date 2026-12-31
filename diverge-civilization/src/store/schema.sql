-- The civilization's own schema, in the database it serves. Every statement
-- is idempotent, so this runs at every start.

CREATE SCHEMA IF NOT EXISTS diverge;

-- Nothing that is not the civilization reads these tables: no role but the
-- civilization's has any business in this schema.
REVOKE ALL ON SCHEMA diverge FROM PUBLIC;

-- A database that calls a civilization a daemon, brought forward: the
-- names alone, before anything below asks for one of them. The rules:
--
-- 1. **Asked by one name.** `daemons` is a table this schema never makes:
--    where it is not there, nothing below is run.
-- 2. **The table is `civilizations`**, with every row.
-- 3. **Every column that says `daemon` says `civilization`**, in every
--    table; the keys and the checks that read it follow it by themselves.
-- 4. **In one statement.** The block is one transaction of its own: a
--    start cut short leaves the database as it was, and the next start
--    does all of it.
DO $named$
DECLARE
    held RECORD;
BEGIN
    -- Rule 1.
    IF to_regclass('diverge.daemons') IS NULL THEN
        RETURN;
    END IF;
    -- Rule 2.
    ALTER TABLE diverge.daemons RENAME TO civilizations;
    -- Rule 3.
    FOR held IN
        SELECT table_name, column_name FROM information_schema.columns
         WHERE table_schema = 'diverge' AND column_name LIKE '%daemon%'
    LOOP
        EXECUTE format('ALTER TABLE diverge.%I RENAME COLUMN %I TO %I',
            held.table_name, held.column_name, replace(held.column_name, 'daemon', 'civilization'));
    END LOOP;
END
$named$;

-- A database a 1.0.3 civilization made, brought forward: once, and for good.
-- A 1.0.3 civilization kept tools in three families of records — standalone
-- tools, attached to agents and to agent templates by request;
-- dependency tools, declared by agents' programs; and connected tools,
-- other civilizations' held here. This civilization keeps one, a tool being a tool
-- template and an owner, and reads no record of the three. The rules:
--
-- 1. **Asked once, by one name.** `dependency_attachments` is a table
--    1.0.3 made and this schema never does: where it is not there, the
--    database is this schema's own and nothing below is run. That is
--    the whole of what a start pays for this block from then on.
-- 2. **What survives is made readable.** An agent, an account,
--    a provider's record and a remote civilization's are kept. What of them
--    names a 1.0.3 tool is rewritten, since this civilization reads every
--    record strictly:
--    - a creator that is a 1.0.3 tool is the tool as this civilization names
--      one, by its template and its owner — a standalone tool's owner
--      nobody in particular, its index and its name let go — which
--      names a tool that is no longer there, as a creator may;
--    - a compartment of a tool's own, or of a tool template, is taken
--      off record, its database left where it is and read by nothing;
--      a tool image's compartment is kept, as a tool's.
-- 3. **Every tool record is dropped**, and the graph of events, whose
--    rows held tools by their rows. Nothing of them can be read by this
--    civilization, and two of the tables would refuse the delete of a remote
--    civilization's record and of an agent template for good.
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

-- A database a 1.0.7 civilization made, brought forward: once, and for good.
-- A 1.0.7 civilization reached another civilization through a provider both were
-- connected to, by a record that named the routes it might be reached
-- by; and it kept, on each provider's record, what it announced itself
-- with there and whether it accepted civilizations and heard messages
-- through it. This civilization dials another civilization at the address its
-- record names, and a provider carries nothing between civilizations. The
-- rules:
--
-- 1. **Asked once, by one name.** `providers` is a column of `civilizations`
--    that 1.0.7 made and this schema never does: where it is not there
--    — the table not made yet, or brought forward already — nothing
--    below is run.
-- 2. **Every remote civilization's record is deleted.** A 1.0.7 record has
--    no address to be dialled at, and its ID was the hash of its route
--    filters with the two identities, so none of them is a record this
--    civilization would have made. A record added again for the same remote,
--    as the same account, has the ID the 1.0.7 record had where that
--    one named no filter.
-- 3. **What named a record goes with it, where it can be taken out.**
--    - Every tool that is another civilization's is deleted, and with its
--      row every agent's listing of it and every edge of the events it
--      was an end of. No agent has one after, until an edit lists it
--      again.
--    - A FUSE mount of an agent's own that names a volume on another
--      civilization is taken out of the agent's mounts.
-- 4. **What cannot be rewritten is left as it is.** A template is the
--    hash of its content and is never changed: one whose mount names a
--    volume on another civilization names it still, and a container made of
--    it does not start until a record of that ID is there again.
-- 5. **The columns.** `civilizations` loses its three route filters and
--    gains `address`; `providers` loses `announcement`,
--    `accept_civilizations` and `messageable`.
-- 6. **After the block above, and able to follow it.** A database
--    1.0.3 made is brought forward by both, in this order, and has no
--    `tools` table when this one runs: what is done to `tools` is done
--    only where it is there.
-- 7. **In one statement.** The block is one transaction of its own: a
--    start cut short leaves the database as 1.0.7 left it, and the
--    next start does all of it.
DO $dialled$
BEGIN
    -- Rule 1.
    IF NOT EXISTS (
        SELECT 1 FROM information_schema.columns
         WHERE table_schema = 'diverge' AND table_name = 'civilizations' AND column_name = 'providers'
    ) THEN
        RETURN;
    END IF;
    -- Rules 3 and 6.
    IF to_regclass('diverge.tools') IS NOT NULL THEN
        DELETE FROM diverge.tools WHERE scope = 'remote';
    END IF;
    -- Rule 3: a mount names another civilization by its `civilization` member, and
    -- one of this civilization's own has none, or a null.
    UPDATE diverge.agents AS agent SET
        fuse_file_mounts = COALESCE((
            SELECT jsonb_agg(given.mount ORDER BY given.place)
              FROM jsonb_array_elements(agent.fuse_file_mounts) WITH ORDINALITY AS given(mount, place)
             WHERE COALESCE(given.mount -> 'civilization', 'null'::jsonb) = 'null'::jsonb
        ), '[]'::jsonb),
        fuse_directory_mounts = COALESCE((
            SELECT jsonb_agg(given.mount ORDER BY given.place)
              FROM jsonb_array_elements(agent.fuse_directory_mounts) WITH ORDINALITY AS given(mount, place)
             WHERE COALESCE(given.mount -> 'civilization', 'null'::jsonb) = 'null'::jsonb
        ), '[]'::jsonb);
    -- Rule 2: after the tools that held them by their rows.
    DELETE FROM diverge.civilizations;
    -- Rule 5. The table is empty, so the new column needs no default.
    ALTER TABLE diverge.civilizations
        DROP COLUMN providers,
        DROP COLUMN IF EXISTS ips,
        DROP COLUMN IF EXISTS addresses,
        ADD COLUMN address TEXT NOT NULL;
    ALTER TABLE diverge.providers
        DROP COLUMN IF EXISTS announcement,
        DROP COLUMN IF EXISTS accept_civilizations,
        DROP COLUMN IF EXISTS messageable;
END
$dialled$;

CREATE TABLE IF NOT EXISTS diverge.accounts (
    id          BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    -- The identity the account is: the issuer and the subject of the
    -- token a client presents, one account per identity.
    issuer      TEXT NOT NULL,
    subject     TEXT NOT NULL,
    description TEXT,
    -- The wire's Authorizer, as JSON. Which tool it is, where it is
    -- one, is in `tools_named`.
    authorizer  JSONB NOT NULL,
    -- Sorted bytewise, deduplicated, rewritten whole.
    tags        TEXT[] NOT NULL DEFAULT '{}',
    -- When a client's first connection as it last began, or its last
    -- one ended.
    last_connected TIMESTAMPTZ,
    created     TIMESTAMPTZ NOT NULL DEFAULT now(),
    -- The wire's Creator, as JSON. Null for an account the civilization
    -- made itself, for an administrator its configuration names.
    creator     JSONB,
    -- Whether it is an administrator, whose authorizer is asked nothing:
    -- settled at every start, from the configuration.
    admin       BOOLEAN NOT NULL DEFAULT false,
    -- The last number of its log that was deleted: rule 2 of the logs.
    logs_index  INTEGER NOT NULL DEFAULT 0,
    UNIQUE (issuer, subject)
);
ALTER TABLE diverge.accounts ADD COLUMN IF NOT EXISTS logs_index INTEGER NOT NULL DEFAULT 0;
ALTER TABLE diverge.accounts ADD COLUMN IF NOT EXISTS admin BOOLEAN NOT NULL DEFAULT false;
ALTER TABLE diverge.accounts ALTER COLUMN creator DROP NOT NULL;

-- A database of a civilization that kept no account for an administrator,
-- only its tags: each becomes the account it is, carrying them. One
-- whose identity has an account already is that account, as it stands.
-- Which of them the configuration still names is settled right after.
DO $administrators$
BEGIN
    IF to_regclass('diverge.admin_tags') IS NULL THEN
        RETURN;
    END IF;
    INSERT INTO diverge.accounts (issuer, subject, tags, admin)
        SELECT issuer, subject, tags, true FROM diverge.admin_tags
        ON CONFLICT (issuer, subject) DO NOTHING;
    DROP TABLE diverge.admin_tags;
END
$administrators$;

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

-- A tool template: made by a create. Its own delete removes it, which is
-- refused while a tool is made from it or an agent template lists it, and
-- so does the delete of an agent where the template names a tool of that
-- agent's its authorizer and is that agent's alone.
CREATE TABLE IF NOT EXISTS diverge.tools_templates (
    id       TEXT PRIMARY KEY,
    template JSONB NOT NULL,
    tags     TEXT[] NOT NULL DEFAULT '{}',
    created  TIMESTAMPTZ NOT NULL DEFAULT now(),
    creator  JSONB NOT NULL,
    deleted  BOOLEAN NOT NULL DEFAULT false
);

-- The tools an agent template lists, by their templates, `place` the
-- order it lists them in: what every agent of it has for as long as the
-- agent is. The rows are written with the template and removed with its
-- delete, so a tool template with a row here is one an agent template
-- that is not deleted lists, and is not deleted itself.
CREATE TABLE IF NOT EXISTS diverge.agents_templates_tools (
    agents_template TEXT NOT NULL REFERENCES diverge.agents_templates(id) ON DELETE CASCADE,
    tools_template  TEXT NOT NULL REFERENCES diverge.tools_templates(id) ON DELETE RESTRICT,
    place           BIGINT NOT NULL,
    PRIMARY KEY (agents_template, tools_template)
);
CREATE INDEX IF NOT EXISTS agents_templates_tools_template ON diverge.agents_templates_tools (tools_template);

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

-- An agent: a template, and the name its create gave it, if it gave
-- one. No account: an agent holds none. The container is
-- work made from the row, never the row.
CREATE TABLE IF NOT EXISTS diverge.agents (
    id                    BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    template              TEXT NOT NULL,
    index                 BIGINT NOT NULL,
    name                  TEXT UNIQUE,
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
    -- The last number of its log that was deleted: rule 2 of the logs.
    logs_index            INTEGER NOT NULL DEFAULT 0,
    -- The number of the last `inactive` or `undeployed` of its log that
    -- was deleted: how a watch that had not read it knows it is gone.
    logs_ended            INTEGER NOT NULL DEFAULT 0,
    -- The highest id of a structured decision, or of answers to one,
    -- deleted from its log, where any was: no id is given twice.
    logs_decision         BIGINT,
    UNIQUE (template, index)
);
ALTER TABLE diverge.agents ADD COLUMN IF NOT EXISTS logs_index INTEGER NOT NULL DEFAULT 0;
ALTER TABLE diverge.agents ADD COLUMN IF NOT EXISTS logs_ended INTEGER NOT NULL DEFAULT 0;
ALTER TABLE diverge.agents ADD COLUMN IF NOT EXISTS logs_decision BIGINT;

-- The providers the civilization works with: one record per provider
-- identity, with the direction its connection is made in — the
-- provider's dialling in from the addresses it may, or the address the
-- civilization dials — and whether it is enabled.
CREATE TABLE IF NOT EXISTS diverge.providers (
    issuer      TEXT NOT NULL,
    subject     TEXT NOT NULL,
    direction   JSONB NOT NULL,
    enabled     BOOLEAN NOT NULL DEFAULT TRUE,
    description TEXT NOT NULL DEFAULT '',
    tags        TEXT[] NOT NULL DEFAULT '{}',
    created     TIMESTAMPTZ NOT NULL,
    creator     JSONB NOT NULL,
    PRIMARY KEY (issuer, subject),
    CONSTRAINT providers_direction CHECK (direction->>'direction' IN ('incoming', 'outgoing'))
);

-- The remote civilizations this civilization reaches: one record per account of
-- ours on one of them. Several records may name the same remote. Keyed
-- by the ID, the hash of the remote and our identity — the u64
-- bit-cast to a BIGINT — so neither of those is ever changed.
CREATE TABLE IF NOT EXISTS diverge.civilizations (
    id               BIGINT PRIMARY KEY,
    description      TEXT NOT NULL DEFAULT '',
    civilization_issuer    TEXT NOT NULL,
    civilization_subject   TEXT NOT NULL,
    identity_issuer  TEXT NOT NULL,
    identity_subject TEXT NOT NULL,
    -- Where the remote is dialled: a `host:port`, or a URL. No part
    -- of the ID, and changed by an edit.
    address          TEXT NOT NULL,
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
--
-- One is made by the first agent that has the tool — see `tools_holds` —
-- or the first naming of it as an authorizer, and stays, whether anything has the tool or
-- not, until the tool or the agent that owns it is deleted.
CREATE TABLE IF NOT EXISTS diverge.tools (
    id             BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    template       TEXT NOT NULL,
    -- `instance` or `template`.
    scope          TEXT NOT NULL,
    owner_agent    BIGINT REFERENCES diverge.agents(id) ON DELETE CASCADE,
    tags           TEXT[] NOT NULL DEFAULT '{}',
    -- When its container last came up or went down.
    last_deployed  TIMESTAMPTZ,
    -- When its calls and reads in flight last began or ceased.
    last_active    TIMESTAMPTZ,
    created        TIMESTAMPTZ NOT NULL DEFAULT now(),
    creator        JSONB NOT NULL,
    -- The last number of its log that was deleted: rule 2 of the logs.
    logs_index     INTEGER NOT NULL DEFAULT 0,
    CONSTRAINT tools_scope CHECK (
        (scope = 'instance' AND owner_agent IS NOT NULL)
        OR (scope = 'template' AND owner_agent IS NULL)
    )
);
ALTER TABLE diverge.tools ADD COLUMN IF NOT EXISTS logs_index INTEGER NOT NULL DEFAULT 0;
-- A table an earlier shape of this schema made, brought forward: it
-- kept, for a remote tool, the agent the tool was for on the civilization
-- that runs it. The rules:
--
-- 1. **Asked by one name.** `remote_agent` is a column this schema
--    never makes: where it is not there, nothing below is run.
-- 2. **A tool one agent owned there is deleted**, with every agent's
--    listing of it: such a tool is reached from no other civilization.
-- 3. **The column goes**, and with it the check and the index that
--    read it, which the database drops with a column they name. The
--    check is made again here; the index by the statement below,
--    which makes it where it is not there.
DO $owned$
BEGIN
    IF NOT EXISTS (
        SELECT 1 FROM information_schema.columns
         WHERE table_schema = 'diverge' AND table_name = 'tools' AND column_name = 'remote_agent'
    ) THEN
        RETURN;
    END IF;
    DELETE FROM diverge.tools WHERE scope = 'remote' AND remote_agent IS NOT NULL;
    ALTER TABLE diverge.tools DROP COLUMN remote_agent;
    ALTER TABLE diverge.tools DROP CONSTRAINT IF EXISTS tools_scope;
    ALTER TABLE diverge.tools ADD CONSTRAINT tools_scope CHECK (
        (scope = 'instance' AND owner_agent IS NOT NULL AND civilization IS NULL)
        OR (scope = 'template' AND owner_agent IS NULL AND civilization IS NULL)
        OR (scope = 'remote' AND owner_agent IS NULL AND civilization IS NOT NULL)
    );
END
$owned$;
-- A table an earlier shape of this schema made, brought forward: it
-- kept other civilizations' tools that agents here listed, and the
-- agents accounts held here and this civilization's agents as other
-- civilizations held them. This civilization keeps none of them. The
-- rules:
--
-- 1. **Asked by one name.** `civilization` is a column of `tools` this
--    schema never makes: where it is not there, nothing below is run.
-- 2. **The tables go**: `agents_external`, `accounts_agents_tools` and
--    `accounts_agents`, with every row.
-- 3. **Every other civilization's tool is deleted**, with every
--    agent's listing of it and every event it is a party to.
-- 4. **The columns go**: `civilization` and `route`, and with them the
--    check and the indexes that read them, which the database drops
--    with a column they name. The check is made again here.
-- 5. **In one statement.** The block is one transaction of its own: a
--    start cut short leaves the database as it was, and the next start
--    does all of it.
DO $local$
BEGIN
    -- Rule 1.
    IF NOT EXISTS (
        SELECT 1 FROM information_schema.columns
         WHERE table_schema = 'diverge' AND table_name = 'tools' AND column_name = 'civilization'
    ) THEN
        RETURN;
    END IF;
    -- Rule 2.
    DROP TABLE IF EXISTS diverge.agents_external, diverge.accounts_agents_tools, diverge.accounts_agents;
    -- Rule 3.
    DELETE FROM diverge.tools WHERE scope = 'remote';
    -- Rule 4.
    ALTER TABLE diverge.tools DROP CONSTRAINT IF EXISTS tools_scope;
    ALTER TABLE diverge.tools DROP COLUMN civilization, DROP COLUMN route;
    ALTER TABLE diverge.tools ADD CONSTRAINT tools_scope CHECK (
        (scope = 'instance' AND owner_agent IS NOT NULL)
        OR (scope = 'template' AND owner_agent IS NULL)
    );
END
$local$;
CREATE UNIQUE INDEX IF NOT EXISTS tools_per_agent
    ON diverge.tools (template, owner_agent) WHERE scope = 'instance';
CREATE UNIQUE INDEX IF NOT EXISTS tools_per_template
    ON diverge.tools (template) WHERE scope = 'template';
CREATE INDEX IF NOT EXISTS tools_template ON diverge.tools (template);
CREATE INDEX IF NOT EXISTS tools_owner_agent ON diverge.tools (owner_agent);

-- An agent that has a tool: by its template, which lists the tool's —
-- see `agents_templates_tools` — or attached to it. Those of its template
-- are written with the agent, and removed only with it; one attached is
-- written by the attach and removed by a detach. `seq` is the order the
-- agent came to have the tool, which is the order it is served its tools
-- in: its template's first, as the template lists them.
CREATE TABLE IF NOT EXISTS diverge.tools_holds (
    tool        BIGINT NOT NULL REFERENCES diverge.tools(id) ON DELETE CASCADE,
    agent       BIGINT NOT NULL REFERENCES diverge.agents(id) ON DELETE CASCADE,
    seq         BIGINT GENERATED ALWAYS AS IDENTITY,
    PRIMARY KEY (tool, agent)
);
CREATE INDEX IF NOT EXISTS tools_holds_agent ON diverge.tools_holds (agent);

-- An account, an agent template or a tool template that names a tool its
-- authorizer: one row for each that names one, and none for one whose
-- authorizer is `admin` or `none`. A tool named is not deleted, nor is the agent
-- that owns it, which the row's reference holds the database to as well.
-- `seq` is the order they came to name them in.
CREATE TABLE IF NOT EXISTS diverge.tools_named (
    seq             BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    tool            BIGINT NOT NULL REFERENCES diverge.tools(id) ON DELETE RESTRICT,
    account         BIGINT UNIQUE REFERENCES diverge.accounts(id) ON DELETE CASCADE,
    agents_template TEXT UNIQUE REFERENCES diverge.agents_templates(id) ON DELETE CASCADE,
    tools_template  TEXT UNIQUE REFERENCES diverge.tools_templates(id) ON DELETE CASCADE,
    CONSTRAINT tools_named_namer CHECK (num_nonnulls(account, agents_template, tools_template) = 1)
);
CREATE INDEX IF NOT EXISTS tools_named_tool ON diverge.tools_named (tool);

-- The identities the civilization is signed in with, one row each, whole:
-- how it refreshes, its tokens, and the 32-byte seed of the ML-DSA-87 key
-- they are bound to. Both times are seconds since the Unix epoch.
-- THIS TABLE HOLDS SECRETS. Nothing but the civilization reads it: whatever
-- is ever given to read this schema is not given this table.
CREATE TABLE IF NOT EXISTS diverge.identities (
    issuer         TEXT NOT NULL,
    subject        TEXT NOT NULL,
    client_id      TEXT NOT NULL,
    token_endpoint TEXT NOT NULL,
    scope          TEXT NOT NULL,
    resource       TEXT,
    refresh_token  TEXT NOT NULL,
    access_token   TEXT NOT NULL,
    access_expires BIGINT NOT NULL,
    id_token       TEXT,
    id_expires     BIGINT,
    key            BYTEA NOT NULL,
    PRIMARY KEY (issuer, subject)
);

-- The tags on the civilization's identities, one row per tagged identity,
-- by its issuer and its subject: apart from diverge.identities, since an
-- identity that is a file of the root's is tagged too. A row whose identity
-- is in neither place is one that is missing, and is listed so; deleting an
-- identity deletes its row here with it.
CREATE TABLE IF NOT EXISTS diverge.identity_tags (
    issuer      TEXT NOT NULL,
    subject     TEXT NOT NULL,
    tags        TEXT[] NOT NULL DEFAULT '{}',
    PRIMARY KEY (issuer, subject)
);

-- What the civilization has learnt of an image's /.diverge/DIVERGE.md, by digest: a
-- digest is the image, so an answer found once is the answer for good.
-- `document` is the document parsed. Only a document is recorded: an
-- image that ships none, or one that does not parse, has no row.
CREATE TABLE IF NOT EXISTS diverge.image_info (
    digest   TEXT PRIMARY KEY,
    document JSONB NOT NULL
);

-- The icons the civilization has read of an image, by digest and by which of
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

-- The graph of who sent to whom through the civilization: one row per
-- sender and receiver, with a count raised at every occurrence since
-- the first, and never timed: the id orders the edges by when each
-- was added. Each end is its kind and the columns that kind uses: an
-- account by its identity, compared by value, its edges deleted by
-- the account's delete; an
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

-- The requests pending: a question one party put to others that no
-- answer has ended. A row lives exactly as long as its creator's
-- `requests create` scope: the scope inserts it, and the first answer
-- taken or the scope's end deletes it; the civilization deletes every row at
-- its start, since no scope outlives the civilization that served it. Whom
-- it addresses is `addressed`, the create's `to` as JSON; a row whose creator's scope is gone is listed to nobody.
CREATE TABLE IF NOT EXISTS diverge.requests (
    -- Drawn at random by the civilization: a uuid.
    id          TEXT PRIMARY KEY,
    request     JSONB NOT NULL,
    respondable BOOLEAN NOT NULL,
    addressed   JSONB NOT NULL,
    creator     JSONB NOT NULL,
    created     TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- The logs: every agent's, every tool's, and every account's command
-- log, one row per entry. The rules:
--
-- 1. **Whose** log an entry is in is `owner`, the row's id, in the table
--    `owner_type` says: `agents`, `tools` or `accounts`.
-- 2. **`index`** is the entry's `logs_index`: from 1 in each log, and
--    never given again. What a request deletes of a log is always the
--    oldest of it, and the last number so deleted is kept on the owner's
--    own row, as its `logs_index`, in the same transaction; so a log's
--    last number is the greater of its latest entry's and that one.
--    Appends to one log are made one at a time, under its live lock,
--    each numbered one past it. An append made again, since it seemed
--    to fail, is given the same number, so it is kept once.
-- 3. **`type` and `item`** are the entry's item: its type, and its other
--    members as JSON. `item` never carries `type` itself, nor the
--    entry's `logs_index` and `created`, which are columns.
--    It is JSON and not JSONB: the text as it was written, which takes
--    no more room than it had. A JSONB of the same value may take
--    several times as much, and past 255 MiB is refused.
-- 4. **No U+0000 in `item`**, which no operator of the database reads:
--    each one an item carries is kept as U+FFFD.
-- 5. **`answers`, `joins` and `latest` are read from `item`**, for a log
--    to be told about without its items, which may be 64 MiB each.
--    `answers` is the `index` of the call or the read that a tool's
--    entry finishes, whose result, error or interruption it is. `joins`
--    is what an agent's entry is one with others by: a tool call's and
--    its response's id, hashed; a structured decision's and its answers'
--    id, in digits; a user part's sender, hashed. `latest` is
--    when an error was last counted, written with its `count`. Each is
--    null in every other entry.
-- 6. **No foreign key.** `owner` names a row of one of three tables. A
--    log goes once its owner has, nothing is kept for an owner that is
--    gone, and what a crash leaves is deleted at the next start.
-- 7. **One index of every entry**, the primary key: each more is work at
--    every append. One more holds only where an agent's stretches of work
--    end, which a delete looks for however long the log is.
--
-- The types read as their names in a query, and take four bytes. Every
-- item type of the wire's three logs is one of `log_type`. One the wire
-- comes to have is added both to the list below and after it, as
-- ALTER TYPE diverge.log_type ADD VALUE IF NOT EXISTS '...', for the
-- databases that have the type already.
DO $types$
BEGIN
    IF to_regtype('diverge.log_owner_type') IS NULL THEN
        CREATE TYPE diverge.log_owner_type AS ENUM ('agent', 'tool', 'account');
    END IF;
    IF to_regtype('diverge.log_type') IS NULL THEN
        CREATE TYPE diverge.log_type AS ENUM (
            -- A run's life.
            'deployed', 'active', 'inactive', 'undeployed',
            -- What an agent was told, and what it said and did.
            'user_text_content', 'user_image_content', 'user_audio_content', 'user_resource', 'user_resource_link',
            'user_structured_decisions', 'structured_decisions_response',
            'assistant_reasoning', 'assistant_text_content', 'assistant_image_content', 'assistant_audio_content',
            'assistant_tool_call', 'assistant_refusal', 'tool_response',
            -- What was asked of a tool, and what it answered.
            'call', 'call_result', 'call_error', 'call_interrupted',
            'read', 'read_result', 'read_error', 'read_interrupted',
            -- What more than one kind of log holds.
            'notification', 'error', 'command'
        );
    END IF;
END
$types$;
CREATE TABLE IF NOT EXISTS diverge.logs (
    index      INTEGER NOT NULL,
    created    TIMESTAMPTZ NOT NULL,
    owner      BIGINT NOT NULL,
    owner_type diverge.log_owner_type NOT NULL,
    type       diverge.log_type NOT NULL,
    item       JSON NOT NULL,
    answers    INTEGER,
    joins      TEXT,
    latest     TIMESTAMPTZ,
    PRIMARY KEY (owner, owner_type, index)
);
CREATE INDEX IF NOT EXISTS logs_ends ON diverge.logs (owner, index) WHERE owner_type = 'agent' AND type IN ('inactive', 'undeployed');

-- A database a 1.1.2 civilization made, brought forward: once, and for
-- good. A 1.1.2 civilization mounted providers' volumes, and files served
-- live, into what it ran; built images on a provider; and ran an agent
-- or a tool on the one provider it named. This civilization does none of
-- it. The rules:
--
-- 1. **Asked by one name.** `volume_tags` is a table this schema never
--    makes: where it is not there, nothing below is run.
-- 2. **A template that names a provider, or any mount, is deleted**, one
--    marked deleted already included. A template is the hash of its
--    content and is never changed, so it cannot be made one that names
--    none. `expose`, whose entries may name a provider, is no part of
--    this.
-- 3. **What was made from such a template goes with it**: every agent,
--    and every tool. So does an agent with a mount of its own, and
--    every tool it owns. Their holds and their events go with their
--    rows; their logs are deleted at this start, as any log no row owns
--    is; a tool nothing has any more is removed at this start too.
-- 4. **What only named a provider, or had such a tool, is kept.** An
--    agent whose own record named a provider runs from then on where the
--    civilization chooses, and one that listed a tool deleted here lists
--    it no more.
-- 5. **The compartments go**: each deleted agent's and tool's own, and
--    each deleted template's, taken off record here, and its database
--    dropped once this has committed. An image's stays, as it does when
--    the last thing made from the image is deleted.
-- 6. **Two words a log could hold are gone**: an `undeployed` whose
--    reason is `mount_lost`, and a `deployed` whose cause is
--    `dependency_tool`. Those entries are deleted, and the entries
--    after them keep their `index`: a log that held one has that
--    number left out.
-- 7. **The columns and the table go**, last, and with the table what
--    rule 1 asks by.
-- 8. **In one statement.** The block is one transaction of its own: a
--    start cut short leaves the database as 1.1.2 left it, and the next
--    start does all of it.
DO $unmounted$
DECLARE
    gone_agents_templates TEXT[];
    gone_tools_templates  TEXT[];
    gone_agents           BIGINT[];
BEGIN
    -- Rule 1.
    IF to_regclass('diverge.volume_tags') IS NULL THEN
        RETURN;
    END IF;
    -- Rule 2. A member that is absent, null or an empty list names
    -- nothing.
    CREATE FUNCTION pg_temp.diverge_unmounted_names(template JSONB) RETURNS BOOLEAN LANGUAGE sql AS $names$
        SELECT EXISTS (
            SELECT 1 FROM jsonb_each(template) AS member(name, value)
             WHERE member.name IN ('provider', 'volume_mounts', 'fuse_file_mounts', 'fuse_directory_mounts',
                                   'agent_fuse_file_mounts', 'agent_fuse_directory_mounts')
               AND member.value NOT IN ('null'::jsonb, '[]'::jsonb)
        )
    $names$;
    SELECT COALESCE(array_agg(id), '{}') INTO gone_agents_templates
      FROM diverge.agents_templates WHERE pg_temp.diverge_unmounted_names(template);
    SELECT COALESCE(array_agg(id), '{}') INTO gone_tools_templates
      FROM diverge.tools_templates WHERE pg_temp.diverge_unmounted_names(template);
    DROP FUNCTION pg_temp.diverge_unmounted_names(JSONB);
    -- Rule 3: whose they are, before any row goes.
    SELECT COALESCE(array_agg(id), '{}') INTO gone_agents
      FROM diverge.agents
     WHERE template = ANY(gone_agents_templates)
        OR volume_mounts <> '[]'::jsonb
        OR fuse_file_mounts <> '[]'::jsonb
        OR fuse_directory_mounts <> '[]'::jsonb;
    -- Rule 5: before the agents they are named by.
    WITH gone AS (
        DELETE FROM diverge.postgres_compartments AS held
         WHERE held.compartment #>> '{instance,tool,template}' = ANY(gone_tools_templates)
            OR (held.compartment #>> '{template,kind}' = 'agent'
                AND held.compartment #>> '{template,template}' = ANY(gone_agents_templates))
            OR (held.compartment #>> '{template,kind}' = 'tool'
                AND held.compartment #>> '{template,template}' = ANY(gone_tools_templates))
            OR EXISTS (
                SELECT 1 FROM diverge.agents AS agent
                 WHERE agent.id = ANY(gone_agents)
                   AND ((held.compartment #>> '{instance,agent,template}' = agent.template
                         AND held.compartment #>> '{instance,agent,index}' = agent.index::text)
                     OR (held.compartment #>> '{instance,tool,owner,agent,template}' = agent.template
                         AND held.compartment #>> '{instance,tool,owner,agent,index}' = agent.index::text))
            )
        RETURNING held.role
    )
    INSERT INTO diverge.postgres_compartments_dropping (role)
    SELECT role FROM gone ON CONFLICT (role) DO NOTHING;
    -- Rules 2 and 3. A tool an agent owns goes with the agent's row.
    DELETE FROM diverge.tools WHERE template = ANY(gone_tools_templates);
    DELETE FROM diverge.agents WHERE id = ANY(gone_agents);
    DELETE FROM diverge.tools_templates WHERE id = ANY(gone_tools_templates);
    DELETE FROM diverge.agents_templates WHERE id = ANY(gone_agents_templates);
    -- Rule 6.
    DELETE FROM diverge.logs
     WHERE (type = 'undeployed' AND item ->> 'reason' = 'mount_lost')
        OR (type = 'deployed' AND item ->> 'cause' = 'dependency_tool');
    -- Rules 4 and 7.
    ALTER TABLE diverge.agents
        DROP COLUMN provider,
        DROP COLUMN volume_mounts,
        DROP COLUMN fuse_file_mounts,
        DROP COLUMN fuse_directory_mounts;
    DROP TABLE diverge.volume_tags;
END
$unmounted$;

-- A tool that is one for each agent, and whose template names the path
-- of an exposure, deleted. Such a path is one address that each agent's
-- tool would be at, and this civilization makes no such tool. The rules:
--
-- 1. **Which.** A tool whose scope is `instance`, and whose template,
--    marked deleted or not, has an exposure that names a `path`. One
--    whose exposures name a provider alone is kept, and so is every
--    tool whose scope is `template`.
-- 2. **Its own compartment goes with it**, taken off record here, and
--    its database dropped once this has committed. Its template's and
--    its image's stay, since both do.
-- 3. **Its holds and its events go with its row**, and its logs are
--    deleted at this start, as any log no row owns is.
-- 4. **Its agent and its template are kept.** The agent lists it no
--    more.
-- 5. **Run at every start**, since no tool is made that it would find:
--    after the first there is nothing for it to delete.
DO $pathed$
DECLARE
    gone_tools BIGINT[];
BEGIN
    -- Rule 1.
    SELECT COALESCE(array_agg(tool.id), '{}') INTO gone_tools
      FROM diverge.tools AS tool
      JOIN diverge.tools_templates AS made ON made.id = tool.template
     WHERE tool.scope = 'instance'
       AND jsonb_path_exists(made.template, '$.expose[*].path ? (@ != null)');
    IF cardinality(gone_tools) = 0 THEN
        RETURN;
    END IF;
    -- Rule 2: before the tools they are named by.
    WITH gone AS (
        DELETE FROM diverge.postgres_compartments AS held
         USING diverge.tools AS tool, diverge.agents AS agent
         WHERE tool.id = ANY(gone_tools)
           AND agent.id = tool.owner_agent
           AND held.compartment #>> '{instance,tool,template}' = tool.template
           AND held.compartment #>> '{instance,tool,owner,agent,template}' = agent.template
           AND held.compartment #>> '{instance,tool,owner,agent,index}' = agent.index::text
        RETURNING held.role
    )
    INSERT INTO diverge.postgres_compartments_dropping (role)
    SELECT role FROM gone ON CONFLICT (role) DO NOTHING;
    -- Rule 3.
    DELETE FROM diverge.tools WHERE id = ANY(gone_tools);
END
$pathed$;

-- A database of a civilization that kept roles, brought forward: once,
-- and for good. Such a civilization gave each account roles, each a list
-- of grants, and let a container's program declare grants of its own.
-- Here every account and every template names one authorizer. The rules:
--
-- 1. **Asked by one name.** `roles` is a table this schema never makes:
--    where it is not there, nothing below is run.
-- 2. **Every account is kept.** The authorizer of one that somebody made
--    is `admin`, whatever its roles were. One the civilization made
--    itself, for an administrator, had none, and its authorizer is
--    `none`. The roles go.
-- 3. **Every agent template and every tool template is deleted**, marked
--    deleted or not. A template names its authorizer, is the hash of its
--    content and is never changed, so none of them can be made one that
--    names one.
-- 4. **What was made from them goes with them**: every agent and every
--    tool, with their holds, their events, and the numbers that agents
--    were counted by.
-- 5. **Their compartments go**: every agent's, every tool's and every
--    template's, taken off record here, and their databases dropped once
--    this has committed. An image's stay.
-- 6. **Every log goes.** The agents' and the tools' are of nothing now;
--    an account's is of commands, none of which says what authorizer
--    answered for it.
-- 7. **The columns go**: what an agent's and a tool's container declared
--    it may ask, and how an agent has a tool, which was by its program's
--    word or by its record. A database 1.0.3 made had its tools' tables
--    made by this schema, just now, without them.
-- 8. **In one statement.** The block is one transaction of its own: a
--    start cut short leaves the database as it was, and the next start
--    does all of it.
DO $authorized$
BEGIN
    -- Rule 1.
    IF to_regclass('diverge.roles') IS NULL THEN
        RETURN;
    END IF;
    -- Rule 2.
    ALTER TABLE diverge.accounts ADD COLUMN authorizer JSONB NOT NULL DEFAULT '"admin"'::jsonb;
    ALTER TABLE diverge.accounts ALTER COLUMN authorizer DROP DEFAULT;
    UPDATE diverge.accounts SET authorizer = '"none"'::jsonb WHERE creator IS NULL;
    DROP TABLE IF EXISTS diverge.account_roles;
    DROP TABLE diverge.roles;
    -- Rule 5.
    WITH gone AS (
        DELETE FROM diverge.postgres_compartments
         WHERE NOT (compartment ? 'image')
        RETURNING role
    )
    INSERT INTO diverge.postgres_compartments_dropping (role)
    SELECT role FROM gone ON CONFLICT (role) DO NOTHING;
    -- Rules 3 and 4.
    DELETE FROM diverge.tools;
    DELETE FROM diverge.agents;
    DELETE FROM diverge.tools_templates;
    DELETE FROM diverge.agents_templates;
    DELETE FROM diverge.counters;
    -- Rule 6.
    TRUNCATE diverge.logs;
    -- Rule 7.
    ALTER TABLE diverge.agents DROP COLUMN permissions;
    ALTER TABLE diverge.tools DROP COLUMN IF EXISTS permissions;
    ALTER TABLE diverge.tools_holds DROP COLUMN IF EXISTS declared, DROP COLUMN IF EXISTS listed;
END
$authorized$;
