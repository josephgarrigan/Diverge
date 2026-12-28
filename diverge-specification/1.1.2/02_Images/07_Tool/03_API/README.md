---
summary: 'A tool’s program whose document states api as true answers HTTP requests beneath the path /api of its own HTTP server, by every rule that governs a frontend beneath /frontend; what the program speaks beneath /api is the program’s own.'
files:
  api: diverge-sdk-rs/src/shared/containers/api/mod.rs
  request: diverge-sdk-rs/src/shared/containers/api/request.rs
---

An **API** is the second of the two doors of a tool's program:
whatever HTTP the program speaks, for a caller that knows it, served
by the program's own HTTP server beneath the path `/api`. This
section states which programs have one, and what governs it.

## Which programs

- **By the document.** A program serves an API where its
  [document](../../02_Document/#the-members-of-a-tools) states `api`
  as `true`, and only there.
- **A program that states none is not reached.** The proxy sends a
  program whose document does not state `api` as `true` no request
  beneath `/api`. Every such request is answered by the proxy with
  an error, and the program is not asked.
- **An agent's program has none.** An agent's document does not
  state `api`.
- **Independent of the frontend.** A document may state `api`
  without `frontend`, `frontend` without `api`, both, or neither.

## What governs it

Every rule of [Frontend](../02_Frontend/) governs an API, with the
prefix `/api` read wherever that section states the prefix
`/frontend`, and with no other change.

| Of a frontend | Of an API |
|---------------|-----------|
| [The paths](../02_Frontend/#the-paths) | a request reaches the program only where its path is beneath `/api`, by the same three rules |
| [The request](../02_Frontend/#the-request) | the same |
| [The caller](../02_Frontend/#the-caller) | the same header, `diverge.network`, and the same four kinds |
| [The response](../02_Frontend/#the-response) | the same |
| [A change of protocol](../02_Frontend/#a-change-of-protocol) | the same |

- **The frontend is not reached through this door.** No request
  through the API reaches a path beneath `/frontend`, and no request
  through the frontend reaches a path beneath `/api`.
- **What it speaks is the program's own.** The methods, the paths
  beneath `/api`, the bodies and the meaning of each are decided by
  the program. This part prescribes none of them.

The API is stated by `diverge-sdk-rs/src/shared/containers/api/mod.rs`:

```rust
{{ api }}
```

Which paths are reached is defined by `diverge-sdk-rs/src/shared/containers/api/request.rs`:

```rust
{{ request }}
```
