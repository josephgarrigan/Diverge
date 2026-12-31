---
summary: 'The proxy offers the program four things on the loopback of the container: an MCP server at http://127.0.0.1:80/mcp, to an agent’s program only; the civilization as a WebSocket at ws://127.0.0.1:80/civilization; a run of the program’s own, asked for by POST http://127.0.0.1:80/autonomous, to an agent’s program only; and a Postgres listener for each of the three scopes of the container, each reaching that scope’s compartment, at 127.0.0.1:81, 127.0.0.1:82 and 127.0.0.1:83; the program presents no credential to any of them.'
files:
  inside: diverge-sdk-rs/src/container_proxy/inside/mod.rs
---

The proxy listens on the loopback of the container, and the program
may open connections to it. Through those connections, and through no
other, the program reaches what is outside its container. This
section states what the proxy offers and the rules that hold for all
of it.

## What the proxy offers

| The program dials | It reaches | Offered to | Defined by |
|-------------------|------------|------------|------------|
| `http://127.0.0.1:80/mcp` | an MCP server whose tools and resources are those of every tool the agent is served | an agent's program | [MCP](01_MCP/) |
| `ws://127.0.0.1:80/civilization` | the civilization, as its template’s authorizer decides | the program of either type | [Civilization](02_Civilization/) |
| `http://127.0.0.1:80/autonomous` | a run of the program's own, by `POST` | an agent's program | [Autonomous](../06_Agent/06_Autonomous/) |
| `127.0.0.1:81` | a Postgres server: the compartment of the scope `instance` of the container | the program of either type | [Postgres](03_Postgres/) |
| `127.0.0.1:82` | a Postgres server: the compartment of the scope `template` of the container | the program of either type | [Postgres](03_Postgres/) |
| `127.0.0.1:83` | a Postgres server: the compartment of the scope `image` of the container | the program of either type | [Postgres](03_Postgres/) |

- **Four, and no other.** The proxy offers the program nothing that
  this table does not state.
- **The addresses are fixed.** The address `127.0.0.1`, the ports
  `80`, `81`, `82` and `83`, and the paths `/mcp`, `/civilization` and
  `/autonomous` do
  not vary from one container to another, and no environment variable
  changes them.
- **Never published.** No one of the four ports is reachable from
  outside the container.

## The rules that hold for all four

- **No credential.** The program presents no token, no password and
  no key to the proxy, and the proxy asks for none. The proxy is the
  boundary of trust: what a connection may do is decided by the
  container the program is in and by the
  [authorizer](../04_Program/03_Authorizers/) of the template that
  container was made from.
- **No TLS.** No connection to the proxy is encrypted. Each stays on
  the loopback of the container.
- **Nothing to open and nothing to close.** The program opens a
  connection when it has use for one. No handshake of this
  specification precedes its first use, beyond what the page of each
  states.
- **Any number of connections.** The program may hold any number of
  connections to each of the four at once. Each connection is its
  own, and nothing of one is shared with another.
- **Before the container has begun.** A connection the program opens
  before the proxy has told the provider's server that the container
  has begun is held, as
  [Registration](../04_Program/01_Registration/#after-the-answer)
  states.
- **Relayed, and not read.** The proxy carries what the program sends
  to the provider's server, and what the provider's server answers to
  the program. It reads what it carries only as far as the page of
  each states.
- **When the provider's server is gone.** The connection between the
  proxy and the provider's server is opened once, for the life of the
  container. When it ends, every connection the program holds to the
  proxy ends with it, and the container is stopped.

The interface is stated by `diverge-sdk-rs/src/container_proxy/inside/mod.rs`:

```rust
{{ inside }}
```
