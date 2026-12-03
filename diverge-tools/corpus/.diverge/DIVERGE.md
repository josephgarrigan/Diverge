---
{
  "type": "tool",
  "name": "corpus",
  "description": "A corpus of one domain: every admission a revision, every determination a receipt.",
  "schema": {
    "$schema": "https://json-schema.org/draft/2020-12/schema",
    "title": "Arguments",
    "description": "The arguments a corpus is made with.\n\nOne: the domain whose entries it keeps. The domain is not a label\nthe tool invents; it is the urn namespace the corpus admits under —\n`urn:<collection>:<domain>:<name>`, the collection `kb` where the\narguments do not say otherwise — so a corpus of one domain cannot\nsilently hold another's. A determination is of the domain too, and\none of another is refused.\n\n# How it runs\n\nAs a standalone tool of the `template` scope: one corpus serves\nevery agent that declares it, which is the point — a place or a\ncorpus that each agent kept privately would answer a different\nquestion for each of them.\n\n# What it holds\n\nTwo families, one discipline. An **entry** is a urn and its\nrevisions: `admit` appends one, and the head is where the entry\nstands now. A **determination** is what may happen, and every change\nof answer is a receipt — never an edit, never a delete. Both chains\nlink each row to the one before it by hash, so a rewrite is visible\neven to whoever owns the database.\n\n# Who may write\n\nThe daemon judges *access*: whether an attested caller may reach this\ntool at all, from the one grant this image's document declares. It has\nno per-MCP-method grant, so a caller it admits may call any of the\nnine — and reading a corpus is not the same authority as writing to\nit. These lists narrow the writing half, inside the tool, on the\nattested caller:\n\n- `admit_callers` — who may append a revision;\n- `determine_callers` — who may append a receipt;\n- `roles` — who may take which role in the story machine.\n\nA pattern is an attested caller label — `agent:<template>#<index>`,\n`tool:<template>#<index>`, `tool:dependency:<template>` or\n`client:<subject>` — with `*` standing for any run of characters:\n`[\"agent:*\"]` is every agent of the daemon that declared the corpus,\n`[\"client:captain\"]` one person. **A list left absent names nobody**:\nauthority is stated or it is not held, and a corpus that forgot to say\nwho may write refuses every writer rather than admitting them all. A\nread is never narrowed: a read-only caller given `get`, `revisions`\nand `determination` cannot write by being admitted.",
    "type": "object",
    "properties": {
      "domain": {
        "description": "The domain a corpus keeps: the urn namespace its entries are\nunder. Lower-case letters, digits and single hyphens: `research`,\n`specs`, `epics`.",
        "type": "string"
      },
      "collection": {
        "description": "The urn collection a corpus keeps: the second segment of every\nurn it admits. `kb` unless the corpus is of another collection —\nthe estate's task ledger keeps `urn:tm:task:sm-101`, so its\ncorpus reads collection `tm`, domain `task`.",
        "type": "string",
        "default": "kb"
      },
      "admit_callers": {
        "description": "Who may `admit`, as attested caller patterns. Absent, no caller:\na write is named or it is not permitted.",
        "type": "array",
        "items": {
          "type": "string"
        },
        "default": []
      },
      "determine_callers": {
        "description": "Who may `determine`, as attested caller patterns. Absent, no\ncaller: a write is named or it is not permitted.",
        "type": "array",
        "items": {
          "type": "string"
        },
        "default": []
      },
      "roles": {
        "description": "Who may take which role, as attested caller patterns. A story\ntransition names the role it takes, so the machine is data and the\nauthority is here: `{\"conductor\": [\"agent:conductor#*\"]}`. Absent,\nno role is taken and no transition is made.",
        "type": "object",
        "additionalProperties": {
          "type": "array",
          "items": {
            "type": "string"
          }
        },
        "default": {}
      }
    },
    "additionalProperties": false,
    "required": [
      "domain"
    ]
  },
  "memory": 268435456,
  "disk": 268435456,
  "mode": "lazy",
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
| `verify` | none | every chain recomputed from genesis: `sound`, and each break with its row |
| `stories` | `state`, `project`, `ward`, `lane`, `limit`, `cursor` | the stories this corpus holds, at the state each stands in |
| `transition` | `urn`, `action`, `reason` | applies one action the machine allows from the story's state |
| `claim` | `urn` (optional), `lease_seconds` | takes a ready story, one claimant, with a lease |

## Whose corpus it is

The corpus is the tool's `template` compartment: one corpus serves every
agent that declares the tool. That is the point — a corpus each agent
kept privately would answer a different question for each of them.

The domain is the arguments', and it is the urn's own namespace:
`{"domain": "research"}` keeps `urn:kb:research:…`, and a urn of another
domain — `urn:kb:specs:…` — is refused before anything is written. A
corpus of one domain cannot silently hold another's.

The collection is the urn's second segment, `kb` where the arguments do
not say. A corpus of the estate's task ledger keeps `urn:tm:task:sm-101`
and therefore reads `{"collection": "tm", "domain": "task"}`: same tool,
another family of urns, and still one of each.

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

## Who may write

The daemon judges *access* — whether an attested caller may reach this
tool at all — and it has no per-MCP-method grant, so a caller it admits
may call any of the nine. Reading a corpus is not the same authority as
writing to it, so the arguments narrow the writing half, inside the tool,
on the caller the daemon attested:

- `admit_callers` — who may append a revision;
- `determine_callers` — who may append a receipt;
- `roles` — who may take which role in the story machine, as
  `{"conductor": ["agent:conductor#*"]}`. A transition and a claim write
  receipts and are authorized by the role their door names, not by
  `determine_callers`: the role is the narrower, reviewed list.

A pattern is a caller label — `agent:<template>#<index>`,
`tool:<template>#<index>`, `tool:dependency:<template>`,
`client:<subject>` — with `*` standing for any run of characters:
`["agent:*"]` is every agent of the daemon that declared the corpus;
`["client:captain"]` one person. **A list left absent names nobody:**
authority is stated or it is not held, so a corpus that forgot to say who
may write refuses every writer. A read is never narrowed, so a caller
given `get`, `revisions` and `determination` cannot write by being
admitted to the tool.

## The story ledger

A story is an entry, its **state** is a determination of kind
`story.state`, and a claim is a receipt carrying `claimed_by` and
`lease_until` inside the hashed payload. State is never a field of the
entry, so a transition cannot manufacture a revision of the story and an
edit cannot move it through the machine. A story no receipt has spoken
about is `proposed`: genesis, not a row invented to stand for it.

The machine is a table, `story_transition` — state, action, next state,
and the role the action takes — so which moves exist is inspectable and
reviewable rather than spread across scripts. A transition the table does
not have is refused before anything is written, and so is a caller who
does not hold the role the door names; an authority the arguments do not
state is held by nobody.

`claim` takes the head of the ready queue, or the urn named, under a row
lock: one claimant wins, and a second is refused with the holder and its
lease. `transition` never takes `Assign` — a claim is the only way in — so
a story is never assigned to nobody, and no story state is written by
`determine`. The state, not the clock, is what excludes: nothing requeues
on its own, and a lease that has passed is the conductor's signal to
`Requeue`, which counts against the cycle cap (three) and leaves
`Dead-letter` as the next act. A story that keeps coming back is
dead-lettered with the reason in its receipt.

## When an answer lapses

A provisional answer acts before review and carries `expires_at`
(`review_by` is when a person must look). An `allow` whose clock has
passed stands no longer: reading the determination appends a receipt of
its own, `basis: expiry`, with no person's name on it, reverting to the
most recent answer whose own clock has not passed — or `escalate` where
there is none. A stale allow therefore cannot stand because nobody asked.

## Who a receipt names

The caller the daemon attested on the request, and nothing the request
said about itself: `agent:<template>#<index>` for an agent,
`tool:<template>#<index>` for a tool, `client:<subject>` for a person's
account. A call the daemon attested no caller for is refused, so no
receipt carries a name a caller chose.

That holds on the daemon's path, and no further. The proxy sets `_meta`
and then dials this program's loopback port; a request that reaches that
port another way never passed the proxy, and the program cannot tell.
**The boundary that keeps a forged name out is the container, not the
socket** — a tool container is one program, and anyone who can start a
second process in it already owns the first.

## What is not in this image yet

Rules, observations, and the signed anchor that vouches for a head
outside the chain. Every receipt links to the one before it by hash, the
function that refuses a rewrite and a truncate is made at the first call,
and `verify` walks each chain from genesis — so what is missing is the
rule engine that would append `basis: rule`, a door that verifies and
records observations, and the key that signs a head.

Nothing here dispatches. A claim records who holds a story and until
when; starting the agent that does the work is the daemon's, and nothing
in this corpus is a scheduler. Placement — a host, a device — is likewise
absent by decision: it is a fact about a machine, not a story.

## Running it

- **Arguments:** `{"domain": "<one domain>"}`; `collection` defaults to
  `kb`. `admit_callers`, `determine_callers` and `roles` are the corpus's
  authority, not options: a list left out names nobody, so a corpus that
  omits them cannot be written to and takes no transition.
- **Scope and mode:** `template`; started with the first agent that
  declares it and stopped after the daemon's idle window.
- **The image's files:** the binary at `/usr/local/bin/corpus`, this
  document at `/.diverge/DIVERGE.md`.
- **Tests:** `cargo test -p diverge-tool-corpus` for the declarations,
  the canonical form, the chains and the document's schema; `tests/live.py`
  for the HTTP and MCP surface, against a program built with the
  non-default `test-database-url` feature and started with
  `CORPUS_TEST_DATABASE_URL` set — a deployed image is built without the
  feature, so that variable does not exist in it.
