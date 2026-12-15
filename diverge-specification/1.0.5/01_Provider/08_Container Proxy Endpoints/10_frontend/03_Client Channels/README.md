---
summary: 'The channels the client opens on a frontend scope, by tag: body, end and cancel, each answered by the channel response finish.'
files:
  input: diverge-sdk-rs/src/shared/containers/frontend/input.rs
---

The client opens each of these channels on the scope, as
[Channels](../../../03_Frames/04_Channels/) provides. The payload of the channel
request begins with one tag byte designating the channel; the remainder
is the channel's request. The server serves the channels in the order
it receives them, and answers a channel request that does not decode by
a channel response finish that no channel response precedes.

| Tag | Channel |
|-----|---------|
| `0` | [body](01_Body/) |
| `1` | [end](02_End/) |
| `2` | [cancel](03_Cancel/) |

The channel request is defined by `diverge-sdk-rs/src/shared/containers/frontend/input.rs`:

```rust
{{ input }}
```
