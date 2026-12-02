---
{
  "type": "tool",
  "name": "corpus",
  "description": "A corpus of one domain: every admission a revision, every determination a receipt.",
  "schema": {
    "$schema": "https://json-schema.org/draft/2020-12/schema",
    "title": "Arguments",
    "description": "The arguments a corpus is made with.\n\nOne: the domain whose entries it keeps. The domain is not a label\nthe tool invents; it is the urn namespace the corpus admits under —\n`urn:kb:<domain>:<name>` — so a corpus of one domain cannot silently\nhold another's.\n\n# How it runs\n\nAs a standalone tool of the `template` scope: one corpus serves\nevery agent that declares it, which is the point — a place or a\ncorpus that each agent kept privately would answer a different\nquestion for each of them.\n\n# What it holds\n\nTwo families, one discipline. An **entry** is a urn and its\nrevisions: `admit` appends one, and the head is where the entry\nstands now. A **determination** is what may happen, and every change\nof answer is a receipt — never an edit, never a delete. Both chains\nlink each row to the one before it by hash, so a rewrite is visible\neven to whoever owns the database.",
    "type": "object",
    "properties": {
      "domain": {
        "description": "The domain a corpus keeps: the urn namespace its entries are\nunder. Lower-case letters, digits and single hyphens: `research`,\n`specs`, `epics`.",
        "type": "string"
      }
    },
    "additionalProperties": false,
    "required": [
      "domain"
    ]
  },
  "memory": 268435456,
  "disk": 268435456,
  "scope": "template"
}
---

# Corpus

One domain's entries and determinations, kept as revisions and receipts.

An **entry** is a urn and its revisions. `admit` appends the body as the
entry's next revision, or answers `unchanged` when the bytes are the
head's already; `get` reads the head and `revisions` its history. A
**determination** is what may happen to a subject; every change of
answer is a receipt, never an edit, and every receipt names the caller
the daemon attested.

| tool | parameters | does |
|---|---|---|
| `admit` | `urn`, `body`, `frontmatter` (default `{}`) | appends the entry's next revision; answers `seq`, `hash`, `unchanged` |
| `get` | `urn` | the entry at its head: body, frontmatter, hash, who admitted it |
| `revisions` | `urn`, `limit` (default 20) | the entry's revisions, newest first, each with the hash it links to |
| `determine` | `subject`, `kind`, `verdict`, `desired` (default `{}`) | appends a receipt under the caller's name |
| `determination` | `subject`, `kind` | the head and every receipt, oldest first |

## Whose corpus it is

The corpus is the tool's `template` compartment: one corpus serves every
agent that declares the tool. That is the point — a corpus each agent
kept privately would answer a different question for each of them.

The domain is the arguments', and it is the urn's own namespace:
`{"domain": "research"}` keeps `urn:kb:research:…`, and a urn of another
domain — `urn:kb:specs:…` — is refused before anything is written. A
corpus of one domain cannot silently hold another's.

## The declaration is nothing

**Permissions: none.** The corpus asks the daemon for no grant at all:
every record it keeps is in its own compartment, reached through the
proxy beside it, never through the daemon. There is no other
participant's record for it to touch and nothing for the daemon to judge
on its behalf.

That is a capability stated declaratively and as the empty set: a tool's
authority is what its document declares, and this one declares that it
reaches nobody. A later version that routes a review to the agents that
declared it adds exactly one grant, and the shape is
`{"agents": {"actions": ["list"], "within": "attached"}}` — its own
agents, and no others.

Admission is not access. What the corpus refuses is what its own state
accepts: a body that is the head's already appends nothing, a urn of
another domain is refused, and a determination is appended rather than
edited. The daemon is not asked and does not judge it, because no other
participant's state changes. Access — who may call this tool at all — is
the daemon's, judged on every call from what this document declares.

## Who a receipt names

The caller the daemon attested on the request, and nothing the request
said about itself: `agent:<template>#<index>` for an agent,
`tool:<template>#<index>` for a tool, `client:<subject>` for a person's
account. A call the daemon attested no caller for is refused, so no
receipt carries a name a caller chose.

## What is not in this image yet

Rules, observations, the lapsing of a provisional receipt, and the
signed anchor that vouches for a head outside the chain. The tables carry
the columns a receipt needs to lapse (`review_by`, `expires_at`), every
receipt links to the one before it by hash, and the function that refuses
a rewrite is made at the first call — so what is missing is the job that
lapses one and the key that signs a head.

## Running it

- **Arguments:** `{"domain": "<one domain>"}`.
- **Scope and mode:** `template`; started with the first agent that
  declares it and stopped after the daemon's idle window.
- **The image's files:** the binary at `/usr/local/bin/corpus`, this
  document at `/.diverge/DIVERGE.md`.
- **Tests:** `cargo test -p diverge-tool-corpus` for the declarations,
  the canonical form and the chains; `tests/live.py` for the HTTP and MCP
  surface, run against the program started with `CORPUS_TEST_DATABASE_URL`
  set (a test's variable; a deployed image never sets it).
