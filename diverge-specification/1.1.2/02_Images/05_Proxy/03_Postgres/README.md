---
summary: 'On the ports 81, 82 and 83 of 127.0.0.1 the proxy is a Postgres server to the program of either type, one port for each of the three scopes of the container, instance, template and image: the port the driver dials chooses the scope, and the scope chooses the compartment, one Postgres database and the role that owns it, both named d followed by 25 base-36 digits that the program computes from its registration; the user the driver names chooses the role, admin the owner of the compartment and any other user that the rules admit a role of the compartment’s own, named the compartment’s name, _ and the user, which its first connection makes with no right but the right to connect; every connection is one session with no password, and the bytes are carried unread in both directions.'
files:
  postgres: diverge-sdk-rs/src/container_proxy/inside/postgres.rs
  compartment: diverge-sdk-rs/src/civilization/endpoints/postgres/compartments/compartment.rs
---

On three TCP ports of the loopback the proxy listens as a Postgres
server, one port for each of the three scopes of the container. Each
scope reaches exactly one compartment that the caller keeps for the
container: one Postgres database and the one role that owns it. The
program's own Postgres driver dials the ports, as it would dial any
Postgres server, and each connection is one session with the
compartment of the scope of the port it dialed, as the role of the
user it names. This section states the addresses, the three scopes,
the name of a compartment, the roles, and what the proxy does with a
connection.

## The addresses

| Port | Scope |
|------|-------|
| `81` | `instance` |
| `82` | `template` |
| `83` | `image` |

- **The listeners.** The proxy listens on the address `127.0.0.1`, on
  TCP port `81`, on TCP port `82` and on TCP port `83`.
- **The port chooses the scope.** A connection to port `81` reaches
  the compartment of the scope `instance`, a connection to port `82`
  reaches the compartment of the scope `template`, and a connection to
  port `83` reaches the compartment of the scope `image`. No byte the
  driver sends chooses the scope.
- **The protocol.** The connection speaks the Postgres wire protocol.
  It is not HTTP, and no one of the three ports is the port of the
  [paths](../).
- **The URL.** The URL of the compartment of a scope, as its owner, is
  exactly `postgres://admin@127.0.0.1:<port>?sslmode=disable`, in
  which `<port>` is the port of the scope: exactly
  `postgres://admin@127.0.0.1:81?sslmode=disable`, exactly
  `postgres://admin@127.0.0.1:82?sslmode=disable` or exactly
  `postgres://admin@127.0.0.1:83?sslmode=disable`. The URL of the
  compartment as a role of the compartment's own names that role as
  its user in place of `admin`: the URL of the compartment of the
  scope `template` as the role `reader` is exactly
  `postgres://reader@127.0.0.1:82?sslmode=disable`.
- **No path.** The URL has no path. A database name that the driver
  sends in its startup message is read by no party. The port alone
  chooses the scope.
- **The user.** The user that the driver names in its startup message
  chooses the role of the session, as [The roles](#the-roles) states.
  The user is not a credential.
- **No password.** The program presents no password.
- **No TLS.** The program's driver does not negotiate TLS with the
  listeners.
- **Either type.** The program of an agent container and the program
  of a tool container each may dial every one of the three ports.

## The three scopes

The scope of a connection is the scope of the port its driver dials.
The connection reaches the one compartment of that scope for the
container.

| Scope | Its compartment is shared by |
|-------|------------------------------|
| `instance` | nothing: it is the one container's record's own |
| `template` | every container made from the same template |
| `image` | every container of the same image, by digest |

- **`instance`.** The compartment of the scope `instance` is the
  compartment of one agent, or of one tool whose owner is an agent.
  No other record reaches it.
- **`template`.** The compartment of the scope `template` is the
  compartment of every container made from one agent template, or of
  every container made from one tool template, under whatever owner.
- **`image`.** The compartment of the scope `image` is the compartment
  of every container whose image has the same digest.
- **A tool that is no one agent's has no `instance`.** A tool whose
  `owner` is the string `template`, which is a tool whose image
  states the `scope` `template`, is no one agent's, and no
  compartment of the scope `instance` is its. A connection of its
  program to port `81` is refused as a connection to a database that
  does not exist: the driver receives exactly one ErrorResponse whose
  SQLSTATE is `3D000`, and the connection closes after it.
- **The life of each.** The compartment of the scope `instance` of a
  tool is deleted with the tool: when nothing has the tool any more,
  and when the agent that owns it is deleted, as
  [Dependencies](../../04_Program/02_Dependencies/#what-a-registration-does)
  states. The compartment of the scope `template` of a tool template
  is deleted with the template, and by nothing else.
- **One connection, one compartment.** A connection reaches exactly
  one of the three compartments. The program may hold any number of
  connections to each.
- **A compartment in Postgres.** A compartment is exactly one database
  on the caller's Postgres server and exactly one role that owns it.
  The database and the role each bear the compartment's name, as
  [The compartment's name](#the-compartments-name) states.

## The compartment's name

The name of a compartment in Postgres is computed from the compartment
alone. A program computes the name of each of its compartments from
the [registration](../../04_Program/01_Registration/) it was handed,
and the caller computes the same name.

- **The form.** The name is the byte `d`, followed by exactly 25
  digits of base 36. Each digit is one of the bytes `0` to `9` and `a`
  to `z`. The name is exactly 26 bytes long.
- **The digits.** The digits `0` to `9` stand for the values 0 to 9,
  and the digits `a` to `z` stand for the values 10 to 35. The 25
  digits write one unsigned 128-bit number in base 36, the most
  significant digit first. A number whose base-36 form has fewer than
  25 digits is preceded by as many digits `0` as make 25.
- **The number.** The number is the first sixteen bytes of the
  SHA-256 of the compartment's canonical bytes, read as one unsigned
  integer, big-endian.
- **The canonical bytes.** The canonical bytes of a compartment are
  its JSON object, as the table below states it, as compact JSON with
  no whitespace and with the keys of every object, at every depth,
  sorted. The forms in the table are written with their keys sorted.

| Scope | The container | The compartment |
|-------|---------------|-----------------|
| `instance` | an agent | `{"instance":{"agent":{"index":<index>,"template":"<template>"}}}` |
| `instance` | a tool whose `owner` is an agent | `{"instance":{"tool":{"owner":{"agent":{"index":<owner index>,"template":"<owner template>"}},"template":"<template>"}}}` |
| `instance` | a tool whose `owner` is the string `template` | none |
| `template` | every container | `{"template":{"kind":"<kind>","template":"<template>"}}` |
| `image` | every container | `{"image":{"digest":"<digest>"}}` |

- **The values.** `<template>` is the `template` of the registration.
  `<index>` is the `index` of the registration. `<owner template>` and
  `<owner index>` are the `template` and the `index` of the agent that
  the `owner` of the registration names. `<kind>` is the `kind` of the
  registration, exactly the string `agent` or exactly the string
  `tool`. `<digest>` is the `digest` of the `image` of the
  registration. A number is written in decimal, with no sign, no
  fraction, no exponent and no leading zero.
- **The name of the agent is not included.** The object `agent` of
  an `owner` is written with its `index` and its `template` and with
  no other member, whether or not the registration states a `name`
  for that agent.
- **The kind of the scope `template`.** The `kind` makes the
  compartment of an agent template and the compartment of a tool
  template two compartments, whatever their ids.
- **One object, one compartment.** Two containers whose compartments
  of one scope have the same JSON object reach one compartment. Two
  containers whose compartments of one scope have different JSON
  objects reach two compartments.
- **An example.** The compartment of the scope `image` of a container
  whose image has the digest
  `sha256:0000000000000000000000000000000000000000000000000000000000000000`
  has the canonical bytes
  `{"image":{"digest":"sha256:0000000000000000000000000000000000000000000000000000000000000000"}}`
  and the name `d0tjx1vd5p0uidlngol4vnfvdh`.
- **`current_database()`.** In every session of a compartment, the
  value of `current_database()` is the compartment's name.

## The roles

The user that the driver names in its startup message chooses the
role the session has in its compartment. The user `admin` chooses the
owner of the compartment. Every other user that the rules below admit
chooses a role of the compartment's own.

- **The owner.** The user `admin` chooses the owner of the
  compartment. The owner owns the compartment's database, every schema
  in it and every object in it.
- **A role of the compartment's own.** Every user other than `admin`
  that the rules admit chooses a role of the compartment's own. The
  user `diverge` is such a user, and the caller gives it no meaning of
  its own.
- **The rules.** A user is at least 1 byte and at most 36 bytes long.
  It holds only the bytes `a` to `z`, `0` to `9` and `_`.
- **Who reads the user.** The caller reads the user from the driver's
  startup message. The proxy reads no byte of it.
- **A user that the rules refuse.** A startup message that names no
  user, or that names a user the rules do not admit, is refused by the
  caller: the driver receives exactly one ErrorResponse whose SQLSTATE
  is `28000`, and the connection closes after it.
- **Made by its first connection.** A role of the compartment's own
  that does not exist is made by the first connection whose user
  chooses it. Any number of connections whose user chooses one role
  that does not exist may be opened at once: each of them reaches the
  compartment, and the role is made exactly once.
- **The right to connect, and nothing else.** A role of the
  compartment's own holds, when it is made, the right to connect to
  the compartment's database and no other right. It reads no object
  and makes no object until the owner grants it the right to do so.
- **Granted by the owner.** The owner grants rights to a role of the
  compartment's own and revokes them with the statements `GRANT` and
  `REVOKE` and with row-level security, as Postgres defines them.
- **The name in Postgres.** The name of the owner in Postgres is the
  compartment's name. The name of a role of the compartment's own in
  Postgres is the compartment's name, followed by the byte `_`,
  followed by the user. No role's name in Postgres is `admin`,
  `instance`, `template` or `image`.
- **A name the program computes.** The program computes the name of a
  role from its registration, the scope and the user, by
  [The compartment's name](#the-compartments-name). The name is at
  most 63 bytes long and holds only the bytes `a` to `z`, `0` to `9`
  and `_`, and it begins with a letter, so the program's SQL writes it
  unquoted. In the compartment of the example of
  [The compartment's name](#the-compartments-name), the owner grants
  the role of the user `reader` a right as follows:

  ```sql
  GRANT SELECT ON ALL TABLES IN SCHEMA reports TO d0tjx1vd5p0uidlngol4vnfvdh_reader;
  ```

- **The name inside a session.** Inside a session of the compartment,
  the program's SQL may compute the same name as
  `current_database() || '_' || 'reader'`, as in the following block,
  which the owner runs and which grants what the statement above
  grants:

  ```sql
  DO $$
  BEGIN
    EXECUTE format('GRANT SELECT ON ALL TABLES IN SCHEMA reports TO %I',
                   current_database() || '_reader');
  END
  $$;
  ```

- **A role exists before a grant to it.** The owner grants a right
  only to a role that exists. A program that grants a right to a role
  no connection has yet chosen opens one connection whose user chooses
  that role before it grants.
- **The life of a role.** The roles of a compartment are removed with
  the compartment. Until the compartment is removed, every role made
  in it remains.

## The connection

- **One connection, one session.** Every connection the driver opens
  is one session with the compartment of the scope of the port it
  dialed, held until either side ends it.
- **Carried, and not read.** The proxy carries every byte of the
  connection in both directions, in order, and reads none of them.
- **What the session may do.** What a session may do in its database
  is decided by the caller and by the rights of the session's role,
  and not by the proxy.
- **Not resumed, and not retried.** A session that ended is not
  resumed, and the proxy opens none again. The program's driver
  observes a server that closed the connection. A program that keeps
  a pool of connections opens another.
- **Before the container has begun.** A connection the driver opens
  before the proxy has told the provider's server that the container
  has begun is held. The proxy reads no byte of it until then.
- **A session the caller does not open.** A connection whose session
  the caller does not open is closed by the proxy. The driver
  observes a server that closed the connection.

The listeners, the owner's user, the rules of a role's user, the name
of a role and the three scopes are defined by `diverge-sdk-rs/src/container_proxy/inside/postgres.rs`:

```rust
{{ postgres }}
```

A compartment and its name are defined by `diverge-sdk-rs/src/civilization/endpoints/postgres/compartments/compartment.rs`:

```rust
{{ compartment }}
```
