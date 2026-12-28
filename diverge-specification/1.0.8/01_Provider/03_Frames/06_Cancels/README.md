---
summary: 'A cancel is a channel request that a request defines to stop its scope or one of its channels; it spends no room, the receiver acts on it when it arrives, and after it the receiver sends nothing on what was cancelled but the finishes.'
---

A **cancel** is a channel request (type `4`) that stops a scope, or
one channel within a scope, before its finish. A cancel is defined by
the request of the scope it is sent in: an endpoint states which of
its channel requests are cancels, and what each stops. No frame type
is a cancel by itself.

- **Two forms.** A scope's cancel stops the scope it is sent in, and
  its payload is the form its endpoint states. A channel's cancel
  stops one channel of the scope, and its payload is exactly five
  bytes:

```text
[tag: u8][channel: u32, big-endian]
```

- **The channel named.** The `channel` of a channel's cancel is the
  number of the channel it stops, as that channel's opener chose it.
  The party that sends a channel's cancel is the party that opened the
  channel it names.
- **Only the client cancels.** The client sends cancels. The server
  sends none to its client, and no request defines a cancel that a
  server sends.
- **A cancel spends no room.** A cancel is sent whether or not room is
  held on the scope's channel requests, and its arrival consumes none
  of the room the receiver gave, as [Credits](../05_Credits/)
  states.
- **A cancel is acted on when it arrives.** The receiver of a cancel
  acts on it when the frame arrives. From that frame on:
  - for a scope's cancel, the receiver sends nothing in the scope
    except the channel response finish (type `6`) of the cancel's own
    channel and the response finish (type `3`) of the scope;
  - for a channel's cancel, the receiver sends nothing on the
    cancelled channel except its channel response finish, and sends
    the channel response finish of the cancel's own channel.
- **A finish already sent is not sent again.** Where the receiver sent
  the finish of what was cancelled before the cancel arrived, it sends
  only the finish of the cancel's own channel.
- **A cancel for what has ended is disregarded.** A cancel naming a
  scope or a channel that has ended, or that was never opened, changes
  nothing; the receiver sends the finish of the cancel's own channel
  and nothing more.
- **What ends a channel.** A channel ends at its finish, at the cancel
  that the request of its scope defines for it, and with its scope.

**Remark.** A cancel is the one way to stop a scope or a channel
before its finish; a reader that takes no further frame stops nothing,
as [Credits](../05_Credits/) states.
