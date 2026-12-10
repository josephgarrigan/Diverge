-- The daemon's own schema, in the database it serves. Every statement
-- is idempotent, so this runs at every start.

CREATE SCHEMA IF NOT EXISTS diverge;

-- Nothing that is not the daemon reads these tables: no role but the
-- daemon's has any business in this schema.
REVOKE ALL ON SCHEMA diverge FROM PUBLIC;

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
-- the moment what it is of is made — an agent, a tool, a dependency
-- tool — whether or not its role has been made yet, which the first
-- connection that names it does. `compartment` is it whole, as the
-- wire names it, an agent in it by its template and index; `kind` is
-- what kind of container it is of: `agent`, `standalone_tool` or
-- `dependency_tool`.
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

-- A standalone tool: made from a template, with what its create
-- added. The container is work made from the row, never the row. Its
-- name shares one namespace with the connected standalone tools',
-- which no constraint can say across two tables: every create and
-- rename of either takes the names lock and looks in both — see
-- `store::tool_names`.
CREATE TABLE IF NOT EXISTS diverge.tools (
    id                    BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    template              TEXT NOT NULL,
    -- What the tool has beside its template, as an agent's row has
    -- it: its own provider, an identity, where the template names
    -- none; volume mounts on the provider in effect; FUSE mounts.
    provider              JSONB,
    index                 BIGINT NOT NULL,
    name                  TEXT UNIQUE,
    volume_mounts         JSONB NOT NULL DEFAULT '[]',
    fuse_file_mounts      JSONB NOT NULL DEFAULT '[]',
    fuse_directory_mounts JSONB NOT NULL DEFAULT '[]',
    -- What of it is reached at a public URL beside what its template
    -- exposes: the tool's own.
    expose                JSONB NOT NULL DEFAULT '[]',
    -- What its container declared it may ask of the daemon at its
    -- registration when it last started; empty for none.
    permissions           JSONB NOT NULL DEFAULT '[]',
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

-- A tool attached to an agent; `seq` is the order of attaching.
CREATE TABLE IF NOT EXISTS diverge.attachments (
    tool        BIGINT NOT NULL REFERENCES diverge.tools(id) ON DELETE CASCADE,
    agent       BIGINT NOT NULL REFERENCES diverge.agents(id) ON DELETE CASCADE,
    seq         BIGINT GENERATED ALWAYS AS IDENTITY,
    PRIMARY KEY (tool, agent)
);
CREATE INDEX IF NOT EXISTS attachments_agent ON diverge.attachments (agent);

-- A tool attached to every agent of an agent template; `seq` is the
-- order of attaching. A template's row stays through its delete, so
-- the reference holds; the delete clears these rows itself.
CREATE TABLE IF NOT EXISTS diverge.template_attachments (
    tool        BIGINT NOT NULL REFERENCES diverge.tools(id) ON DELETE CASCADE,
    template    TEXT NOT NULL REFERENCES diverge.agents_templates(id),
    seq         BIGINT GENERATED ALWAYS AS IDENTITY,
    PRIMARY KEY (tool, template)
);
CREATE INDEX IF NOT EXISTS template_attachments_template ON diverge.template_attachments (template);

-- A dependency tool: a dependency template under one owner, as the
-- template's image's scope decides — an `instance` tool one per
-- agent, a `template` tool one for all, lazy or eager alike — made by
-- the first registration that declares the template under that owner.
-- An instance tool goes with its agent; every tool of a template,
-- the template-scoped one among them, with the delete of the dependency
-- template's compartment; and a template-scoped tool that no agent is
-- attached to goes at once where the template has no compartment,
-- none of its containers ever having named it in a connection. The
-- container is work made from the row, never the row.
CREATE TABLE IF NOT EXISTS diverge.dependency_tools (
    id             BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    template       TEXT NOT NULL,
    -- Its number among the dependency tools ever made from the
    -- template, whatever their owners.
    index          BIGINT NOT NULL,
    -- `instance` or `template`.
    scope          TEXT NOT NULL,
    owner_agent    BIGINT REFERENCES diverge.agents(id) ON DELETE CASCADE,
    tags           TEXT[] NOT NULL DEFAULT '{}',
    -- What its container declared it may ask of the daemon at its
    -- registration when it last started; empty for none.
    permissions    JSONB NOT NULL DEFAULT '[]',
    -- When its container last came up or went down.
    last_deployed  TIMESTAMPTZ,
    -- When its calls and reads in flight last began or ceased.
    last_active    TIMESTAMPTZ,
    created        TIMESTAMPTZ NOT NULL DEFAULT now(),
    creator        JSONB NOT NULL,
    CONSTRAINT dependency_tools_scope_owner CHECK (
        (scope = 'instance' AND owner_agent IS NOT NULL)
        OR (scope = 'template' AND owner_agent IS NULL)
    )
);
CREATE UNIQUE INDEX IF NOT EXISTS dependency_tools_per_agent
    ON diverge.dependency_tools (template, owner_agent) WHERE scope = 'instance';
CREATE UNIQUE INDEX IF NOT EXISTS dependency_tools_per_template
    ON diverge.dependency_tools (template) WHERE scope = 'template';
CREATE INDEX IF NOT EXISTS dependency_tools_template ON diverge.dependency_tools (template);
CREATE UNIQUE INDEX IF NOT EXISTS dependency_tools_index ON diverge.dependency_tools (template, index);

-- An agent attached to a dependency tool: its last registration
-- declared the tool's template, at `declared`. `seq` is the order of
-- first attaching; a registration that declares it again moves
-- `declared` forward and nothing else.
CREATE TABLE IF NOT EXISTS diverge.dependency_attachments (
    tool        BIGINT NOT NULL REFERENCES diverge.dependency_tools(id) ON DELETE CASCADE,
    agent       BIGINT NOT NULL REFERENCES diverge.agents(id) ON DELETE CASCADE,
    seq         BIGINT GENERATED ALWAYS AS IDENTITY,
    declared    TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (tool, agent)
);
CREATE INDEX IF NOT EXISTS dependency_attachments_agent ON diverge.dependency_attachments (agent);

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

-- A connected standalone tool: another daemon's standalone tool, held
-- here by this daemon's record of that daemon, by ID, the records its
-- connect is relayed through beyond it, and the tool as that daemon
-- names it. Nothing of what it is made from is here: that is the other
-- daemon's. The record it names is not deleted while it does. Its index
-- counts among the connected tools ever held from one daemon's one
-- tool. Its name shares one namespace with the standalone tools', as
-- theirs does with its. The tool is named once and for all, by its
-- template and its index on that daemon, never by its name there.
CREATE TABLE IF NOT EXISTS diverge.connected_standalone_tools (
    id            BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    -- The record's ID, the u64 bit-cast to a BIGINT.
    daemon        BIGINT NOT NULL REFERENCES diverge.daemons (id) ON DELETE RESTRICT,
    -- The records the connect is relayed through beyond `daemon`, each
    -- by its ID on the daemon before it, bit-cast as `daemon` is; empty
    -- for a tool on that daemon itself.
    route         BIGINT[] NOT NULL DEFAULT '{}',
    -- The tool on that daemon: the template it was made from there,
    -- by id, and its index among that template's tools there.
    tool_template TEXT NOT NULL,
    tool_index    BIGINT NOT NULL,
    index         BIGINT NOT NULL,
    name          TEXT UNIQUE,
    -- When its connect was last taken or let go.
    last_deployed TIMESTAMPTZ,
    -- When its calls in flight last began or ceased.
    last_active   TIMESTAMPTZ,
    tags          TEXT[] NOT NULL DEFAULT '{}',
    created       TIMESTAMPTZ NOT NULL DEFAULT now(),
    creator       JSONB NOT NULL
);

-- A table made before the tool was two columns holds it as one JSON
-- column, `tool`, which a create once filled either way: by the
-- tool's template and index, or by its name. It is brought forward
-- here, in statements that do nothing on a table that is as above:
--
-- 1. The two columns are added where they are not there.
-- 2. Where `tool` is there still, each row's two columns are filled
--    from it. A row held by its tool's name has neither to give, and
--    is deleted, its attachments with it: a tool held by name is not
--    carried forward. Then `tool` is dropped, which takes with it
--    every constraint that named it.
-- 3. The two columns are made to hold a value always.
-- 4. One connected tool per daemon, tool and index, on a table made
--    either way.
ALTER TABLE diverge.connected_standalone_tools ADD COLUMN IF NOT EXISTS tool_template TEXT;
ALTER TABLE diverge.connected_standalone_tools ADD COLUMN IF NOT EXISTS tool_index BIGINT;
DO $$
BEGIN
    IF EXISTS (
        SELECT 1 FROM information_schema.columns
         WHERE table_schema = 'diverge' AND table_name = 'connected_standalone_tools' AND column_name = 'tool'
    ) THEN
        UPDATE diverge.connected_standalone_tools
           SET tool_template = tool ->> 'template',
               tool_index = (tool ->> 'index')::BIGINT
         WHERE tool_template IS NULL;
        DELETE FROM diverge.connected_standalone_tools
         WHERE tool_template IS NULL OR tool_index IS NULL;
        ALTER TABLE diverge.connected_standalone_tools DROP COLUMN tool;
    END IF;
END $$;
ALTER TABLE diverge.connected_standalone_tools ALTER COLUMN tool_template SET NOT NULL;
ALTER TABLE diverge.connected_standalone_tools ALTER COLUMN tool_index SET NOT NULL;
CREATE UNIQUE INDEX IF NOT EXISTS connected_standalone_tools_once
    ON diverge.connected_standalone_tools (daemon, tool_template, tool_index, index);

-- A connected tool attached to an agent; `seq` is the order of
-- attaching, among connected tools.
CREATE TABLE IF NOT EXISTS diverge.connected_attachments (
    tool        BIGINT NOT NULL REFERENCES diverge.connected_standalone_tools(id) ON DELETE CASCADE,
    agent       BIGINT NOT NULL REFERENCES diverge.agents(id) ON DELETE CASCADE,
    seq         BIGINT GENERATED ALWAYS AS IDENTITY,
    PRIMARY KEY (tool, agent)
);
CREATE INDEX IF NOT EXISTS connected_attachments_agent ON diverge.connected_attachments (agent);

-- A connected tool attached to every agent of an agent template, as
-- `template_attachments` is for a standalone tool; the template's
-- delete clears these rows itself.
CREATE TABLE IF NOT EXISTS diverge.connected_template_attachments (
    tool        BIGINT NOT NULL REFERENCES diverge.connected_standalone_tools(id) ON DELETE CASCADE,
    template    TEXT NOT NULL REFERENCES diverge.agents_templates(id),
    seq         BIGINT GENERATED ALWAYS AS IDENTITY,
    PRIMARY KEY (tool, template)
);
CREATE INDEX IF NOT EXISTS connected_template_attachments_template ON diverge.connected_template_attachments (template);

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

-- A dependency template, by the hash of its own JSON: the body every
-- dependency tool of it shares. Made by the first registration that
-- declares it, gone with the delete of the template's compartment.
CREATE TABLE IF NOT EXISTS diverge.dependencies (
    id       TEXT PRIMARY KEY,
    template JSONB NOT NULL
);

-- The graph of who sent to whom through the daemon: one row per
-- sender and receiver, with a count raised at every occurrence since
-- the first, and never timed: the id orders the edges by when each
-- was added. Each end is its kind and the columns that kind uses: an
-- account by its identity, compared by value since an administrator
-- has no account row, its edges deleted by the account's delete; an
-- agent, a standalone tool or a dependency tool by its row, so its
-- delete — or the delete of what it went with — takes its edges.
CREATE TABLE IF NOT EXISTS diverge.events (
    id                  BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    -- `account`, `agent`, `standalone_tool` or `dependency_tool`.
    sender_kind         TEXT NOT NULL,
    sender_issuer       TEXT,
    sender_subject      TEXT,
    sender_agent        BIGINT REFERENCES diverge.agents(id) ON DELETE CASCADE,
    sender_tool         BIGINT REFERENCES diverge.tools(id) ON DELETE CASCADE,
    sender_dependency   BIGINT REFERENCES diverge.dependency_tools(id) ON DELETE CASCADE,
    -- `account`, `agent`, `standalone_tool` or `dependency_tool`.
    receiver_kind       TEXT NOT NULL,
    receiver_issuer     TEXT,
    receiver_subject    TEXT,
    receiver_agent      BIGINT REFERENCES diverge.agents(id) ON DELETE CASCADE,
    receiver_tool       BIGINT REFERENCES diverge.tools(id) ON DELETE CASCADE,
    receiver_dependency BIGINT REFERENCES diverge.dependency_tools(id) ON DELETE CASCADE,
    count               BIGINT NOT NULL DEFAULT 1,
    CONSTRAINT events_sender CHECK (
        (sender_kind = 'account' AND sender_issuer IS NOT NULL AND sender_subject IS NOT NULL
            AND sender_agent IS NULL AND sender_tool IS NULL AND sender_dependency IS NULL)
        OR (sender_kind = 'agent' AND sender_agent IS NOT NULL AND sender_issuer IS NULL
            AND sender_subject IS NULL AND sender_tool IS NULL AND sender_dependency IS NULL)
        OR (sender_kind = 'standalone_tool' AND sender_tool IS NOT NULL AND sender_issuer IS NULL
            AND sender_subject IS NULL AND sender_agent IS NULL AND sender_dependency IS NULL)
        OR (sender_kind = 'dependency_tool' AND sender_dependency IS NOT NULL AND sender_issuer IS NULL
            AND sender_subject IS NULL AND sender_agent IS NULL AND sender_tool IS NULL)
    ),
    CONSTRAINT events_receiver CHECK (
        (receiver_kind = 'account' AND receiver_issuer IS NOT NULL AND receiver_subject IS NOT NULL
            AND receiver_agent IS NULL AND receiver_tool IS NULL AND receiver_dependency IS NULL)
        OR (receiver_kind = 'agent' AND receiver_agent IS NOT NULL AND receiver_issuer IS NULL
            AND receiver_subject IS NULL AND receiver_tool IS NULL AND receiver_dependency IS NULL)
        OR (receiver_kind = 'standalone_tool' AND receiver_tool IS NOT NULL AND receiver_issuer IS NULL
            AND receiver_subject IS NULL AND receiver_agent IS NULL AND receiver_dependency IS NULL)
        OR (receiver_kind = 'dependency_tool' AND receiver_dependency IS NOT NULL AND receiver_issuer IS NULL
            AND receiver_subject IS NULL AND receiver_agent IS NULL AND receiver_tool IS NULL)
    ),
    CONSTRAINT events_edge UNIQUE NULLS NOT DISTINCT (sender_kind, sender_issuer, sender_subject, sender_agent, sender_tool, sender_dependency,
        receiver_kind, receiver_issuer, receiver_subject, receiver_agent, receiver_tool, receiver_dependency)
);
CREATE INDEX IF NOT EXISTS events_sender_agent ON diverge.events (sender_agent);
CREATE INDEX IF NOT EXISTS events_receiver_agent ON diverge.events (receiver_agent);
CREATE INDEX IF NOT EXISTS events_sender_tool ON diverge.events (sender_tool);
CREATE INDEX IF NOT EXISTS events_receiver_tool ON diverge.events (receiver_tool);
CREATE INDEX IF NOT EXISTS events_sender_dependency ON diverge.events (sender_dependency);
CREATE INDEX IF NOT EXISTS events_receiver_dependency ON diverge.events (receiver_dependency);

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
