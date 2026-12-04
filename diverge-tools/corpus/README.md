# Corpus

A Diverge tool container: one domain's entries and determinations, kept as
revisions and receipts.

An **entry** is a urn and its revisions. `admit` appends the body as the entry's
next revision, or answers `unchanged` when the bytes are the head's already.
A **determination** is what may happen to a subject; every change of answer is a
receipt, never an edit, and every receipt names the caller the daemon attested —
never a name an argument carries.

Nine MCP tools: `admit`, `get`, `revisions`, `determine`, `determination`,
`verify`, and — for the story ledger — `stories`, `transition`, `claim`.

## The declaration is nothing

**Permissions: none.** The corpus asks the daemon for no grant at all. Every
record it keeps is in its own `template` compartment, reached through the proxy
beside it, never through the daemon, so there is no other participant's record
for it to touch and nothing for the daemon to judge on its behalf.

That is a capability stated declaratively and as the empty set. Admission is not
access: what the corpus refuses is what its own state accepts — a body that is
the head's already appends nothing, a urn of another domain or collection is
refused, and a determination is appended rather than edited. The daemon is not
asked and does not judge that, because no other participant's state changes.
Access is the daemon's, judged on every call from what the image's document
declares.

## Who may write

The daemon has no per-MCP-method grant: a caller it admits to the tool may call
any of the nine. Reading a corpus is not the same authority as writing to it, so
the arguments narrow the writing half inside the tool, on the attested caller:

- `admit_callers` — who may append a revision;
- `determine_callers` — who may append a receipt;
- `roles` — who may take which role in the story machine:
  `{"conductor": ["agent:conductor#*"], "worker": ["agent:worker#*"]}`.
  `transition` and `claim` write receipts and are authorized by the role
  their door names, not by `determine_callers`: the role is the narrower,
  reviewed list.

A pattern is a caller label — `agent:<template>#<index>`, `tool:<template>#<index>`,
`tool:dependency:<template>`, `client:<subject>` — with `*` standing for any run
of characters. `["agent:*"]` is every agent of the daemon that declared the
corpus; `["client:captain"]` one person. **A list left absent names nobody:**
authority is stated or it is not held, so a corpus that forgot to say who may
write refuses every writer rather than admitting them all. **A read is never
narrowed**, so a caller given `get`, `revisions`, `determination` and `verify`
cannot write by being admitted.

## Whose corpus it is

The `template` compartment: one corpus serves every agent that declares the
tool. The domain is the arguments', and it is the urn's own namespace —
`{"domain": "research"}` keeps `urn:kb:research:…`, and a urn of another domain
or another collection is refused before anything is written. A determination is
of the domain too: one subject and one question in one domain are one
determination, and the same subject in another domain is another's.

The collection is the urn's second segment, `kb` where the arguments do not say.
The estate's task ledger keeps `urn:tm:task:sm-101`, so its corpus reads
`{"collection": "tm", "domain": "task"}` — one tool, another family of urns, and
still one domain in one corpus.

## The story ledger

A story is an entry, its **state** is a determination of kind `story.state`, and
a claim is a receipt carrying `claimed_by` and `lease_until` in the hashed
payload. State is never a field of the entry: a transition cannot manufacture a
revision, and an edit cannot move a story. A story no receipt has spoken about is
`proposed` — genesis, not a row invented to stand for it.

The machine is a table, `story_transition`: state, action, next state, and the
role the action takes. An action the table does not have is refused before
anything is written, and so is a caller who does not hold the door's role. The
vocabulary of a verdict is per family — a `CHECK` cannot see the determination a
receipt belongs to, so a trigger reads its `kind`: `ready` is a story word and
`deny` is not.

`claim` takes the head of the ready queue, or the urn named, under a row lock:
one claimant wins and a second is refused with the holder and its lease.
`transition` never takes `Assign` — a claim is the only way in — so a story is
never assigned to nobody, and no story state can be written by `determine`. The
state, not the clock, is what excludes: nothing requeues on its own, and a lease
that has passed is the conductor's `Requeue`, which counts against the cycle cap
(three); the next act is `Dead-letter`, with the reason in its receipt. Nothing
here dispatches: starting an agent is the daemon's, and placement — a host, a
device — is a fact about a machine, not a story, and is absent by decision.

## Who a receipt names

The caller the daemon attested on the request, and nothing the request said
about itself: `agent:<template>#<index>`, `tool:<template>#<index>`,
`tool:dependency:<template>`, `client:<subject>`. A call the daemon attested
nobody for is refused, so no receipt carries a name a caller chose.

That holds on the daemon's path. The proxy sets `_meta` and then dials the
program's own loopback port, so a request that reaches that port another way
never passed the proxy — **the boundary that keeps a forged name out is the
container, not the socket.** A tool container is one program; anyone who can
start a second process in it already owns the first, and nothing untrusted
runs there.

## When an answer lapses

A provisional answer acts before review and carries `expires_at` (`review_by` is
when a person must look). An `allow` whose clock has passed stands no longer:
reading the determination appends a receipt of its own, `basis: expiry`, with no
person's name on it, reverting to the most recent answer whose own clock has not
passed — or `escalate` where there is none.

## The ledger, and what it does not yet have

Every write is one transaction: an entry's head, its new revision and the
admission that let it in are kept or undone together; so are a determination's
head and its receipt. Each row links to the one before it by hash
(`sha256(prev_hash ‖ canonical payload)`); the triggers refuse `UPDATE`, `DELETE`
and `TRUNCATE` on `revisions`, `admissions` and `receipts`; and `verify` walks
every chain from genesis rather than trusting the head a row stores about
itself. Only the head pointer (`entries.head_seq`, `determinations.head_seq`)
moves.

Not in this image yet: **rules** (a receipt with `basis: rule`), **observations**
(a verified door), and the **signed anchor** that vouches for a head outside the
chain. Until the anchor exists, an owner who disables a trigger can rewrite a row
— `verify` catches it, and only the anchor would make that non-repairable.

## Running it

As a standalone tool of the `template` scope, declared by the template of the
agents that share the corpus:

```json
{
  "image": { "digest": "sha256:…", "references": [{ "registry": "docker.io", "name": "…" }] },
  "memory": 268435456,
  "disk": 268435456,
  "arguments": {
    "domain": "research",
    "collection": "kb",
    "admit_callers": ["agent:*"],
    "determine_callers": ["client:captain"],
    "roles": { "conductor": ["agent:conductor#*"] }
  },
  "mode": "lazy",
  "scope": "template"
}
```

**Arguments:** `{"domain": "<one domain>"}`, and optionally `admit_callers` /
`determine_callers`. **Permissions:** none. **Scope:** `template`, so the
compartment — and therefore the corpus — is shared by every agent that declares
it.

## Tests

```sh
cargo test -p diverge-tool-corpus          # arguments, ACL patterns, declarations, canonical form, chains, the document
python3 scripts/document.py                # writes .diverge/DIVERGE.md from `--schema`

# the wire, against a program outside a container and a Postgres it may use.
# The feature is NOT enabled in an image: build it here and the catch is live.
cargo build --features test-database-url
CORPUS_TEST_DATABASE_URL=postgres://… PORT=18081 ./target/debug/corpus &
CORPUS_TEST_DATABASE_URL=postgres://… PORT=18082 ./target/debug/corpus &   # the task corpus
python3 tests/live.py http://127.0.0.1:18081 http://127.0.0.1:18082
```

`CORPUS_TEST_DATABASE_URL` is read only when the crate is built with the
non-default `test-database-url` feature, which the Containerfile and any release
build do not enable — so in a deployed image the variable does not exist and the
compartment the daemon injected is the only database. A unit test asserts the
gate: built without the feature, the variable is ignored.

`tests/live.py` is the wire the proxy uses — `/register` (200, then 409, then 400
with a reason), then MCP `initialize` → `tools/list` → `tools/call`, including
the refusals: no attested caller, a caller listed for reading but not writing, no
such entry, another domain's urn, another collection's urn, and a determination
of nothing.

`scripts/document.py` is why the document is not hand-written: the `schema` in
`/.diverge/DIVERGE.md` is `corpus --schema`, and `main.rs` asserts the two agree,
so a stale document fails `cargo test` rather than a deployment.
