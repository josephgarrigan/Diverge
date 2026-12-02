# Corpus

A Diverge tool container: one domain's entries and determinations, kept as
revisions and receipts.

An **entry** is a urn and its revisions. `admit` appends the body as the entry's
next revision, or answers `unchanged` when the bytes are the head's already.
A **determination** is what may happen to a subject; every change of answer is a
receipt, never an edit, and every receipt names the caller the daemon attested —
never a name an argument carries.

Five MCP tools: `admit`, `get`, `revisions`, `determine`, `determination`.

## The declaration is nothing

**Permissions: none.** The corpus asks the daemon for no grant at all. Every
record it keeps is in its own `template` compartment, reached through the proxy
beside it, never through the daemon, so there is no other participant's record
for it to touch and nothing for the daemon to judge on its behalf.

That is a capability stated declaratively and as the empty set. Admission is not
access: what the corpus refuses is what its own state accepts — a body that is
the head's already appends nothing, a urn of another domain is refused, and a
determination is appended rather than edited. The daemon is not asked and does
not judge that, because no other participant's state changes. Access is the
daemon's, judged on every call from what the image's document declares.

## Whose corpus it is

The `template` compartment: one corpus serves every agent that declares the
tool. The domain is the arguments', and it is the urn's own namespace —
`{"domain": "research"}` keeps `urn:kb:research:…`, and a urn of another domain
is refused before anything is written.

## The ledger, and what it does not yet have

Every write is one transaction: an entry's head, its new revision and the
admission that let it in are kept or undone together; so are a determination's
head and its receipt. Each row links to the one before it by hash
(`sha256(prev_hash ‖ canonical payload)`), and the triggers refuse `UPDATE` and
`DELETE` on `revisions`, `admissions` and `receipts`. The head pointer
(`entries.head_seq`, `determinations.head_seq`) is the one thing that moves.

Not in this image yet: rules, observations, the lapsing of a provisional receipt
(`review_by` and `expires_at` are columns, not yet a job), and the signed anchor
that vouches for a head outside the chain. Until the anchor exists, an owner who
disables a trigger can rewrite a row — the chain catches it, and only the anchor
would make that non-repairable.

## Running it

As a standalone tool of the `template` scope, declared by the template of the
agents that share the corpus:

```json
{
  "image": { "digest": "sha256:…", "references": [{ "registry": "docker.io", "name": "…" }] },
  "memory": 268435456,
  "disk": 268435456,
  "arguments": { "domain": "research" },
  "mode": "lazy",
  "scope": "template"
}
```

**Arguments:** `{"domain": "<one domain>"}`. **Permissions:** none. **Scope:**
`template`, so the compartment — and therefore the corpus — is shared by every
agent that declares it.

## Tests

```sh
cargo test -p diverge-tool-corpus          # arguments, declarations, canonical form, chains, the document's schema
python3 scripts/document.py                # writes .diverge/DIVERGE.md from `--schema`

# the wire, against a program outside a container and a Postgres it may use:
CORPUS_TEST_DATABASE_URL=postgres://… PORT=18081 ./target/debug/corpus &
python3 tests/live.py http://127.0.0.1:18081
```

`CORPUS_TEST_DATABASE_URL` is a test's variable: a deployed image never sets it,
and setting it bypasses the proxy's compartment for whatever the environment
names. `tests/live.py` is the wire the proxy uses — `/register` (200, then 409,
then 400 with a reason), then MCP `initialize` → `tools/list` → `tools/call`,
including the refusals: no attested caller, no such entry, another domain's urn.

`scripts/document.py` is why the document is not hand-written: the `schema` in
`/.diverge/DIVERGE.md` is `corpus --schema`, and `main.rs` asserts the two agree,
so a stale document fails `cargo test` rather than a deployment.
