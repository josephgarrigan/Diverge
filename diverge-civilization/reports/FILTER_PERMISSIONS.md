# Permissions that change what a request does

Every permission in the civilization that does more than allow or refuse, as of 2026-12-27. Written to
inform the new permissions system. Paths are under `diverge-civilization/src/`.

## 1. The two kinds

- **A gate** answers yes or no. The request happens as asked, or it is `forbidden`.
- **A filter** changes the request. It goes ahead, but the caller's grants decide what comes back, whom it
  reaches, or where it is done. Two callers sending the same bytes can both succeed and get different
  results.

Every use of a grant in the civilization was checked. The filters are:

| # | Requests | Grant | What the grant changes | Is the caller told? |
|---|---|---|---|---|
| 1 | Eleven `list` requests | `list` over the kind (for images, over providers) | Which items are listed | No |
| 2 | `agents templates list`, `tools list`, `tools templates list`, with `arguments: true` | `arguments`, beside `list` | Refuses at the start; hides items later | At the start only |
| 3 | `images read` | `read` over providers, `relay` over civilizations | Where the image is looked for | No |
| 4 | `images publish`, with no provider named | `publish` over images | Which provider does it | Only which one was picked |
| 5 | `requests create` | `request` over accounts, agents and tools | Who receives the question | No |
| 6 | `requests list`, `requests respond` | **The asker's** `request` grant, not the caller's | Which questions the caller sees and may answer | No |

So lists are the main example, but not the only one. Everything else is a gate (section 8).

### What they share

A grant names actions and `within`, how far they reach. One grant that allows is enough, and none denies.
Administrators pass everything, so no filter ever narrows anything for them.

Every filter has the same two steps:

1. **Does the caller hold the action over anything at all?** (`holds`) If not, `forbidden`.
2. **Does it reach this one?** (`over`) Asked of each record. Those it does not reach are dropped.

A gate asks the same two questions, but of the one record the request names, and a no at step 2 is
`forbidden`. **The difference is not in the grant.** The same shape of grant is a gate or a filter
depending on whether the request names its target.

## 2. Lists

| Request | Where | Judged by |
|---|---|---|
| `agents list` | `serve/agents/list.rs:80` | the agent |
| `agents templates list` | `serve/agents/templates/list.rs:97` | the template |
| `tools list` | `serve/tools/list.rs:131` | the tool |
| `tools templates list` | `serve/tools/templates/list.rs:95` | the template |
| `accounts list` | `serve/accounts/list.rs:76` | the account |
| `roles list` | `serve/roles/list.rs:72` | the role |
| `providers list` | `serve/providers/list.rs:70` | the provider |
| `civilizations list` | `serve/civilizations/list.rs:70` | the remote civilization's record |
| `postgres compartments list` | `serve/postgres/compartments/list.rs:89` | the compartment |
| `identities list` | `serve/identities/list.rs:43` | the identity |
| `images list` | `serve/images/list.rs:86` | **the provider that holds the image** |

- **An item is listed when a `list` grant reaches it and the request's own filter admits it.**
- **Nothing says that items were left out.** An empty list can mean that nothing exists, nothing matches, or
  nothing is reached.
- **`count` applies after the grants.** `count: 10` is the first ten the caller reaches.
- **`images list` is all or nothing for each provider.** Nothing about an image itself can be granted.

### Lists stay open

All but `identities list` stay open and send changes (`serve/stream/listing.rs`). At each change the list is
read and judged again, so the filter keeps working:

- **Items come and go by reach.** A record that gains the tag a grant asks for arrives as `added`. One that
  loses it is `removed`, which looks exactly like a deletion.
- **Some reach depends on live state.** A `within` can ask whether an agent is active or deployed, an account
  or civilization is connected, a template or tool is in use, or a compartment is deletable. Items under such
  a grant come and go with no change to any permission.
- **The caller's own grants are read once, when the list opens.** Editing a role changes the next request of
  the accounts that hold it, but not a list already open. Editing or disconnecting an account closes its
  connections, and its lists with them.
- **For a container, `attached` is also read once.** If an agent gains or loses a tool while a list is open,
  the list keeps the reach it opened with.

### Containers' own words

A container's declared grants may reach by `attached`, `self` or `never_active` (agents only for the last).
They filter lists like any other reach, with one difference: `attached` counts as held only while something
is attached (`judge/standing.rs`, rule 4). A tool whose only `list` grant is `attached` gets `forbidden`
when no agent has it, not an empty list.

## 3. `arguments` on lists

Template arguments can hold credentials, so asking for them takes a second grant. With `arguments: true`,
the same missing grant has two different effects:

- **When the list opens, it is a gate.** If any item the list would show is not reached by `arguments`, the
  whole list is `forbidden`. This is checked before `count`, so an item that `count` would have cut still
  refuses it.
- **While the list is open, it is a filter.** An item that appears later without `arguments` reaching it is
  silently left out, and one that leaves that reach is `removed`.

No answer ever lists an item with its arguments missing because of a grant. The three matching `get`
requests are plain gates: `arguments: true` without the grant is `forbidden`.

Code: `serve/agents/templates/list.rs:100`, `serve/tools/list.rs:134`, `serve/tools/templates/list.rs:98`.

## 4. `images read`

The caller names an image and no source. The civilization searches for one, and the grants choose where
(`serve/images/read.rs`, `open`):

- **Providers** are asked only where `read` over providers reaches them.
- **Remote civilizations** are asked only where `relay` over civilizations reaches them.
- Holding neither is `forbidden`. Holding either starts the search.

The effect:

- `not_found` can mean the image exists only somewhere the caller does not reach.
- The platforms reported can be fewer than exist, for the same reason.
- Each remote civilization applies its own grants to its part of the search. A `forbidden` from one counts as
  "does not have it" (`containers/images/locate.rs`, `search`, rule 7).

**The civilization's own searches skip this filter.** When it starts a container, or brings an image onto a
provider for `images push`, `merge` or `publish`, it searches everywhere, whatever the caller's grants
(`Reach::Full`: `containers/provider.rs:105`, `serve/images/bring.rs:147`, `serve/images/join.rs:80`). So a
caller may be unable to read an image and still able to have it pushed to a provider.

## 5. `images publish`

Naming the provider is optional (`serve/images/publish.rs:189`, `candidates`):

- **Named, it is a gate.** `not_found`, or `forbidden` if `publish` does not reach that provider.
- **Not named, it is a filter.** The candidates are the connected providers that `publish` reaches, that keep
  a Store, and that use the registry. The one that already holds most of the image is picked.

`no_provider` does not say whether no provider could do it or the grants reached none that could. A success
names the provider picked.

This is the only filter that decides **where work is done**, not only what is seen.

## 6. `requests create`

A question is put `to` everyone, or to named accounts, agents, tools and tags. It is made of those who are
**addressed and reached** by the caller's `request` grant for their kind (`serve/requests/eligible.rs:49`).

- `forbidden` only with no `request` grant over any of the three kinds.
- **Those not reached are dropped, even when named.** Name two agents and reach one: the question goes to
  one, and the answer is `created`. Everywhere else, naming something out of reach is `forbidden`.
- `no_recipient` when nobody is left. It does not say why.

## 7. `requests list` and `requests respond`

Neither takes a grant. What a party sees is decided by **the asker's** grant
(`serve/requests/list.rs:71`, `serve/requests/respond.rs:55`):

- The asker's grants are kept as they were when the question was created. Narrowing the asker's role later
  does not take the question back.
- The other half is judged now. A party that gains or loses a tag starts or stops seeing the question.
- Answering a question that is not the caller's is `not_found`, not `forbidden`.

This is the only place where one party's grants filter another party's answer.

## 8. Not filters

Checked because they look as if they might be.

| Request | Why it is a gate |
|---|---|
| `events list` | Lists every event or is `forbidden`. The grant has no `within`, so events name records the caller cannot list. |
| `postgres list`, `postgres get` | The same. |
| `agents detach` | Several tools at once, but one refusal refuses all of them. |
| `accounts create`, `accounts edit` | One role the caller may not `grant` refuses the request. |
| `agents transfer`, `tools transfer` | Two gates: `transfer` on the source, `upload` on the destination. |
| `agents attach` | One grant must reach both the template and the agent. |
| Tagging | One grant must cover every tag named. No tag is dropped. |
| `identities login` | Which action is judged depends on whether the identity exists already. Still yes or no. |
| `postgres compartments create`, `connect` | One not made yet is judged as what it would be, with no tags. Still yes or no. |
| `logs` | The whole log or `forbidden`. Entries are not judged. |
| `agents message` with `watch` | Shows that part of the agent's log under `message` alone, without `logs`. |
| `agents connect` | Shows the agent's own tools, whatever the caller's grants over tools. |
| `relay` | A gate here. The other civilization then applies its own grants, filters included, to the account it knows this civilization by. |

## 9. What this means for a new design

Observations, not decisions.

1. **Filters are silent.** A caller cannot tell "nothing there" from "not allowed to see it". That protects
   what exists, and makes a too-narrow role hard to diagnose.
2. **A `get` gives away what a list hides.** A caller with `get` over some records is told `not_found` for one
   that does not exist and `forbidden` for one that does.
3. **Items name records of other kinds, unfiltered.** `tools list` names the agents that have each tool, and
   `roles list` names the accounts that hold each role, whether or not the caller may list those.
4. **The same situation has three answers.** A target out of reach is `forbidden` for most requests, dropped
   by `requests create`, and `not_found` for `requests respond`.
5. **`arguments` is both kinds at once** (section 3). One rule would be simpler: either always refuse, or
   always leave the item out.
6. **When grants are read differs.** A new request reads them fresh, an open list keeps them from when it
   opened, and a question keeps them for as long as it is pending. Editing a
   role does not reach the last two. Editing or disconnecting the account does, by closing its connections.
7. **Events and database connections cannot be narrowed.** `events list` and `postgres list` are
   the only lists whose grant has no `within`.
8. **Any permission that is only yes or no loses these six.** If the new system has no `within`, each needs an
   answer: everything, nothing, or a rule other than the grant, such as "only what you made".
