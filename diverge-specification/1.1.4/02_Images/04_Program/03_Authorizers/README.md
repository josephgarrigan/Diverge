---
summary: 'Every template names exactly one authorizer: the string admin, the string none, or a tool, by its template or by its template and the one agent that owns it; the caller puts every request a program makes of the civilization to the authorizer of the template the container was made from, serves the request where the authorizer authorizes it, and refuses it otherwise; a named tool is held as an attached one is.'
files:
  authorizer_mod: diverge-sdk-rs/src/civilization/authorizer/mod.rs
  authorizer: diverge-sdk-rs/src/civilization/authorizer/authorizer.rs
  named: diverge-sdk-rs/src/civilization/authorizer/named.rs
---

An **authorizer** decides which requests of the civilization are
served. Every template names exactly one, in the member `authorizer`.
The caller puts every request that a program makes of the civilization
to the authorizer of the template the program's container was made
from. A program declares nothing of what it may ask. This section
states the forms of an authorizer, how a request is judged, the rules
an authorizer is held to where a template names it, and what a tool
gains by being named.

## The forms

An authorizer is exactly one of the following four JSON values, and
never another.

| Form | The authorizer is |
|------|-------------------|
| the string `"admin"` | no tool: every request is authorized |
| the string `"none"` | no tool: no request is authorized |
| `{"template":<id>}` | the one tool of the tool template of that id, where the `scope` of the template's image is `template` |
| `{"template":<id>,"agent":{"template":<id>,"index":<number>}}` | the tool of the tool template of the first id that the one agent owns, where the `scope` of the template's image is `instance` |

- **The ids.** Each `template` is a string: the id of a template. The
  `template` beside `agent` is the id of a tool template. The
  `template` within `agent` is the id of the agent template that the
  agent was made from, and `index` is the number of that agent among
  the agents made from it. An agent is never named by its name.
- **No other member.** An object that has a member the table does not
  state is no authorizer.
- **Part of the id.** The authorizer of a template is among the
  template's canonical bytes. Two templates that differ only in their
  authorizers are two templates. The authorizer of a template never
  changes.

## How a request is judged

1. **`"admin"` and `"none"`.** Where the authorizer is the string `"admin"`, the
   request is authorized, and no program is asked. Where the
   authorizer is the string `"none"`, the caller answers the request
   with `unauthorized`, serves no part of it, and asks no program.
2. **A tool.** Where the authorizer is a tool, the caller starts the
   tool's container where none runs, and puts exactly one question to
   the tool's program, as [Authorizer](../../07_Tool/05_Authorizer/)
   states. The question carries who makes the request, the path of the
   request and the whole body of the request, every credential in the
   body included.
3. **Authorized.** Where the program answers that the request is
   authorized, the caller serves the request. An authorized request
   does all that the request states. The caller withholds no part of
   the answer.
4. **Not authorized.** Where the program answers that the request is
   not authorized, the caller answers the request with
   `unauthorized`, and serves no part of the request. Where the answer
   of the program carries a message, the caller answers with
   `unauthorized_with_message`, which carries that message unaltered,
   in place of `unauthorized`.
5. **No answer.** Where the tool's container does not start, or its
   program does not give an answer, the caller answers the request
   with `unauthorized_with_error`, which carries the reason, and
   serves no part of the request.

- **Every request, once.** The caller judges every request that opens
  a scope, exactly once, before any part of the request is served.
  What passes on a scope that is already open is not judged again.
- **No time limit.** The caller sets no limit on the time an
  authorizer takes. A request waits for the answer until the program
  that made the request ends the scope or the connection.
- **The order of messages.** Two messages that one party sends to one
  agent are delivered in the order in which the caller reads them,
  whichever connection carries each. The later message
  waits for the answer to the earlier one. An authorizer that sends a
  message to the same agent on behalf of the same party, and that
  waits for the outcome before it answers, never answers.
- **The authorizer's own requests are judged.** The program of an
  authorizer is a program. A request it makes of the civilization is
  put to the authorizer of its own template.

## The rules of naming

The caller holds the authorizer of a template to each of the following
rules when the template is made. A template whose authorizer does not
keep them is not made, and the request that would have made it is
refused.

1. **The template exists.** The tool template that the authorizer
   names is one the caller holds.
2. **The tool of an agent exists.** The tool of an authorizer that
   names an agent exists already. The naming does not make it.
3. **The tool of a template is made.** The tool of an authorizer that
   names a template alone is made by the naming where it does not
   exist. The making of it keeps the rules of
   [the making of a tool](../02_Tools/#the-making-of-a-tool).
4. **The document states it.** The image of the template named is a
   tool image whose [document](../../02_Document/#the-members-of-a-tools)
   states `authorizer` as `true`.
5. **The form is of the scope.** The image of the template named
   states the `scope` that the table of [The forms](#the-forms)
   states for the form.

- **Nothing else is asked.** A tool that exists is named whether or
  not a container of it is able to run. The caller serves no request
  that it puts to an authorizer that gives no answer.
- **The making of a template is a request.** A program makes a template
  only by a request of the civilization, which the caller puts to the
  authorizer of the program's own template, as
  [How a request is judged](#how-a-request-is-judged) states.

## A named tool

A tool is **named** for as long as a template that the caller holds,
or an account of the caller, names it as an authorizer.

- **Held.** A named tool is held as a tool that an agent has is held:
  a container of an `eager` image is kept running, as
  [Mode and Scope](../../07_Tool/04_Mode%20and%20Scope/#eager)
  states, and every exposure of the tool is open.
- **Not deleted.** The caller refuses a request that deletes a named
  tool. The caller refuses a request that deletes the agent that owns
  a named tool, except where the next section states otherwise.
- **Let go.** A tool ceases to be named when every template that names
  it is deleted and every account that names it is deleted or names
  another authorizer.

## The deletion of an agent that owns a named tool

A tool template is **the agent's alone** where at least one tool of
the template exists, where every tool of the template either is owned
by the agent, or is owned by no agent and is had by that agent and by
no other, and where no agent template lists the tool template.

1. **What is deleted.** The caller deletes, with an agent, every tool
   that the agent owns. The caller also deletes every tool template
   that is the agent's alone and that names a deleted tool as its
   authorizer, and every tool of that template. The same rule applies
   to every template that names a tool so deleted.
2. **What refuses it.** The caller refuses the request, and deletes
   nothing, where an account, an agent template, or a tool template
   that is not the agent's alone names a tool that rule 1 deletes.
3. **All or nothing.** The caller deletes every record that rule 1
   states, together with the record of the agent, or deletes none of
   them. An interruption of the caller at any moment leaves either all
   of those records or none.

The rules are stated by `diverge-sdk-rs/src/civilization/authorizer/mod.rs`:

```rust
{{ authorizer_mod }}
```

An authorizer is defined by `diverge-sdk-rs/src/civilization/authorizer/authorizer.rs`:

```rust
{{ authorizer }}
```

What names a tool is defined by `diverge-sdk-rs/src/civilization/authorizer/named.rs`:

```rust
{{ named }}
```
