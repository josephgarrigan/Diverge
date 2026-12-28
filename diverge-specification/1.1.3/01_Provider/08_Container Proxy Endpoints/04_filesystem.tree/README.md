---
summary: 'Tag 3: the client asks for the filesystem of the container; the server sends it from its root, without `/proc`, `/sys` and `/dev`, as a snapshot and one response per change, until the client cancels it or the server ends.'
---

The client opens the scope with a request whose payload is the tag
byte `3` followed by a JSON object of no member. The server sends
the tree as a snapshot, one response, and after it one response per
change, for as long as the scope lives; the client asks for the end
by opening one channel on it, the cancel, and the server ends the scope
by the response finish.

- **The request.** [Request](01_Request/) states its form.
- **The response.** [Response](02_Response/) states the sequence of
  the main stream.
- **The channels.** The client opens the channel that
  [Client Channels](03_Client%20Channels/) defines. The server opens no channel
  on a tree scope.

## The order

1. **The server reads the request.** A request whose payload does not
   decode is answered by a response finish that no response precedes,
   as [Container Proxy Endpoints](../) provides.
2. **The server watches, and walks.** The watch is armed before the
   walk, so that a change during the walk is sent after the snapshot
   rather than lost. A watch that cannot be made, a root that cannot
   be watched, or a walk that dies is answered by exactly one error
   response and the finish.
3. **The server sends the snapshot.** Exactly one response carrying the
   whole tree, first.
4. **The server sends every change.** One response per change, in the
   order the changes were observed. A directory the server could not
   watch is present in the tree with `changes` false, and no change
   under it is sent. Lost events — an overflowed queue — are answered
   by a fresh snapshot on the same scope, not by an error.
5. **The server answers the cancel.** It sends the response finish after
   it receives the cancel, and drops the watch.

## The rules that hold throughout

- **Left out.** `/proc`, `/sys` and `/dev` are left out of every tree,
  and nothing else is. A path left out is absent from the snapshot,
  never watched, and a change under it is not sent.
- **The form.** Each response carries one frame of the
  [filetree](../../09_Endpoints/01_containers.agents.run/03_Client%20Channels/02_Filetree/)
  stream, as that channel defines it, over the root of the container.
