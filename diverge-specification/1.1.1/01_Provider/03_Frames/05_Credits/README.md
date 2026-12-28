---
summary: 'Every stream is paced by its reader: a sender sends at most 64 frames ahead, and the reader returns room for one more frame with a credit frame each time it takes one.'
---

Every stream on a connection is paced by the party that reads it. A
sender holds room for at most 64 frames on each stream it sends. The
reader returns one frame of that room with a **credit** frame (type
`7`) each time it takes a frame off the stream. A credit states nothing
else.

```text
[type: 7][scope: u32, big-endian][channel: u32, big-endian][kind: u8]
```

- **The streams.** A stream is one of the following, in either
  direction:
  - a scope's responses (types `2`), sent by the server;
  - a scope's channel requests (type `4`) from one party, the stream
    of every channel that party opens in the scope;
  - one channel's responses (type `5`), sent by its responder.
- **The kind.** The payload is exactly one byte:

| Kind | Meaning |
|------|---------|
| `0` | room for one more frame on the response stream the header names |
| `1` | room for one more channel request in the scope |

- **Other kinds.** A credit whose kind is neither `0` nor `1` is
  malformed, and the receiving party disregards it.

- **Naming the stream.** The scope field names the scope. For kind
  `0`, the channel field is `0` for the scope's own responses
  and otherwise the channel number as its opener chose it; the reader
  of a channel's responses is that channel's opener, so it quotes its
  own number. For kind `1`, the channel field is `0`, and the
  stream is the channel requests the receiver of the credit sends in
  the scope.
- **Opening room.** Every stream opens with room for exactly 64
  frames: a scope's responses with its request, a scope's channel
  requests from each party with the scope's request, and a channel's
  responses with its channel request.
- **Sending spends room.** A party sends a response, a channel request
  or a channel response only while it holds room on that stream, and
  each such frame spends one unit of room. A party without room on a
  stream sends nothing on that stream until a credit of kind `0` or
  `1` gives it room. Waiting on one stream delays no other stream.
- **Finishes and cancels need no room.** A response finish (type
  `3`), a channel response finish (type `6`) and a
  [cancel](../06_Cancels/) spend no room and are sent whether or not
  room is held. A reader therefore holds at most 64 unread frames and
  one finish on each stream.
- **Room returns when a frame is taken.** A reader sends a credit of
  kind `0` or `1` when it takes a frame off a stream to act on it, and
  not when the frame arrives. A finish returns no room.
- **A reader that reads no more sends nothing.** A reader that takes
  no further frame off a stream sends no credit for it, and sends no
  other frame to say so. The stream stays open, and its sender sends
  on it only while it holds room. A stream ends at its finish, at the
  [cancel](../06_Cancels/) of what it belongs to, or with the
  connection.
- **A frame without room ends the connection.** A party that receives
  a response, a channel request or a channel response on a stream to
  which it gave no room closes the connection. A cancel is not such a
  frame.
- **A credit for an unknown stream is disregarded.** A credit naming
  a scope that is not open, or a stream that has ended, changes
  nothing and does not end the connection.
- **Endings end the room.** When a scope finishes or is cancelled,
  every stream within it ends, and room held on any of them is void.
  When a channel is cancelled, its response stream ends. When the
  connection ends, every stream on it ends.
- **Opening a scope is not paced.** A request (type `1`) spends no
  room. A server reads requests at its own pace.

**Remark.** The rules bound what any party holds for any stream to 64
unread frames and one finish, whatever the speed of either party,
beside the frame the reader is acting on: no sender has more than 64
frames on a stream that its reader has not taken. A frame carries at
most 65536 bytes of data, as [Frames](../) states, so a stream holds
at most 4194304 bytes of data in unread frames, except where its
frames carry the whole values to which that limit does not apply in
this revision.
