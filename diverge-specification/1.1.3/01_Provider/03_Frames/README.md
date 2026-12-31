---
summary: 'Every WebSocket binary message carries exactly one frame: a fixed nine-byte header — type, scope, channel — followed by an opaque payload.'
---

Above the [WebSocket layer](../02_WebSocket/), all communication is framed.
Every WebSocket binary message carries exactly one frame, and a frame
never spans messages. On a connection that
[Authorization](../04_Authorization/) governs, every message after the
handshake carries its one frame sealed, as [Sealing](../05_Sealing/)
states; the frame that is sealed is the frame this layer defines.

```text
[type: u8][scope: u32, big-endian][channel: u32, big-endian][payload …]
```

- **Header.** Nine bytes, fixed. The first byte is the frame's type.
  The following eight bytes are two 32-bit unsigned integers in
  big-endian byte order: the scope number, then the channel number.
  The payload is everything after the ninth byte, running to the end
  of the message; there is no length field, because WebSocket already
  delimits messages.
- **Roles.** A connection has exactly two parties: one acts as the
  **client** and one as the **server**. The roles are fixed for the
  life of the connection and are independent of which party initiated
  it. Only the client sends a [cancel](06_Cancels/): the server
  sends none to its client.
- **Types.** Eight type values are defined. Which of them a party may
  send depends on its role:

| Type | Client → Server | Server → Client |
|------|-----------------|-----------------|
| `0` | [authorization](../04_Authorization/) | [authorization](../04_Authorization/) |
| `1` | [request](03_Scopes/) | — |
| `2` | — | [response](03_Scopes/) |
| `3` | — | [response finish](03_Scopes/) |
| `4` | [channel request](04_Channels/) | [channel request](04_Channels/) |
| `5` | [channel response](04_Channels/) | [channel response](04_Channels/) |
| `6` | [channel response finish](04_Channels/) | [channel response finish](04_Channels/) |
| `7` | [credit](05_Credits/) | [credit](05_Credits/) |

- **A frame's kind is determined by its type and direction alone.**
  Where both directions define a type value, it denotes the same kind
  of frame in each. Only a client sends type `1`, because only a
  client opens a scope; only a server sends types `2` and `3`, because
  only a server answers one.
- **Undefined types are malformed.** A frame bearing a type its
  direction does not define is malformed. The server disregards a
  malformed frame, and disregards a frame whose scope field names no
  open scope or whose channel field names no open channel where the
  frame's kind reads that field. Neither occurrence ends the
  connection.
- **Unread fields are ignored.** Where a frame's kind involves no
  scope or no channel, the corresponding header field is ignored: no
  value is prescribed for the sender to set, and the receiver does not
  read it.
- **Nothing is acknowledged.** No frame acknowledges the receipt of
  another. A party learns that its request arrived by being answered.
  A credit states that its sender took a frame off a stream, and is
  not an acknowledgement of receipt.
- **Every stream is paced by its reader.** A party sends at most 64
  frames ahead on each stream, as [Credits](05_Credits/) states.
- **A stream ends at its finish, at a cancel, or with the
  connection.** A scope or a channel is open from its request until
  its finish, and is served until then. The
  [cancel](06_Cancels/) of what a stream belongs to ends the stream
  before its own finish, and the end of the connection ends every
  stream on it with no finish, as [Credits](05_Credits/) states.
- **The size of content.** Data is **content** where the layer
  defining the payload carries it in pieces, as the bytes of a file,
  of an output, of a body, of a database connection or of a blob. A
  party sends no frame whose payload carries more than 65536 bytes of
  content. The data of a payload is the part that runs to the end of
  the payload after the fields of fixed width that the layer defining
  the payload places at its start, such as a tag byte or a four-byte
  integer. Those fields are not data.
- **The size of a whole value.** All other data is exactly one **whole
  value**. A party sends a whole value in exactly one frame, and sends
  no whole value of more than 67108864 bytes. The value is measured as
  the bytes the frame carries. A whole value is one of the following
  four kinds.
  - **One JSON value.** The layer defining the payload marks such data
    as `JSON` in its layout, as in `[2][code JSON]` or
    `[1][error JSON …]`.
  - **One postcard value.** The layer defining the payload marks such
    data as `postcard` in its layout, as in
    `[0][filetree frame, postcard …]` or `[0][image, postcard …]`.
  - **One OCI manifest.** The layout of an OCI manifest response is
    `[media_type_len: u16, big-endian][media_type: utf8 …][manifest bytes …]`.
    The value measured is the bytes of the manifest.
  - **One file of an image.** The layout of the response marks such
    data as the bytes of the file. The page of the response states a
    limit of its own, which is lower.
- **A value that is larger.** A party that has a whole value of more
  than 67108864 bytes does not send it, does not send a part of it,
  and does not divide it. Where the layer defining the payload has a
  response that states that the value is too large, the party sends
  that response in its place.
- **A larger frame that arrives.** The receiving party measures the
  data of every payload, and does not use, relay or keep data that is
  over its limit. It reads a payload over the limit as follows, and by
  the first of the three that applies.
  1. A response whose layer has a response that states that the value is
     too large is read as that response.
  2. Any other response fails the exchange its stream belongs to. The
     receiving party reads nothing further of that stream, and does not
     read the stream as if the frame had not been sent.
  3. A request is not served.
- **The connection goes on.** A payload over its limit ends nothing
  but the exchange it belongs to. Every other scope, every other
  channel and the connection itself are unaffected.
- **A frame carried whole.** Where the data of a payload is one frame
  of another connection, carried whole with its header, as on the
  Civilization channels of the container proxy, the limits apply to
  the frame carried, as the layer defining that frame states, and not
  to the payload that carries it.
- **Payloads are opaque at this layer.** Their contents are defined by
  higher layers. This revision defines no frame type other than the
  eight.

The frame types each role sends are enumerated in
[Client Frames](01_Client%20Frames/) and [Server Frames](02_Server%20Frames/);
the requirements governing scopes, channels, their pacing and their
stopping are [Scopes](03_Scopes/), [Channels](04_Channels/),
[Credits](05_Credits/) and [Cancels](06_Cancels/). The
authorization frame is governed by the next layer,
[Authorization](../04_Authorization/), and the sealing of every frame that
follows the handshake by the layer after it, [Sealing](../05_Sealing/).
