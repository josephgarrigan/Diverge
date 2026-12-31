---
summary: 'Tag 21: a client names exactly one image by digest and by zero or more references and asks whether the server can supply it; the server sends exactly one response stating that it holds the image, that it does not, that it has neither a Store nor any registry, or an error; after the held answer the scope stays open, and the server answers on channels the client opens the manifests and blobs the image reaches, the proof of Possession over it and its /.diverge/DIVERGE.md, until the client cancels or its connection ends and the response finish follows.'
---

A client opens the scope with a request whose payload is the tag byte
`21` followed by exactly one image, named by its digest and by zero or
more references. The request is the question whether the server can
supply that image. The server sends exactly one response on the main
stream, which states that the server holds the image, that it does
not, that it has no source, or an error. After any response but the
held answer, the response finish follows the response. After the held
answer, the scope stays open: the client opens on the scope, as
channels, asks for the manifests and the blobs of the image, for
the proof of Possession over it, for its `/.diverge/DIVERGE.md` and for
its three icons, which the
server answers, and ends
the scope by opening the cancel channel or by its connection ending.
No frame follows the response finish.

- **The request.** The request is the image: a manifest digest, which
  identifies the image, and zero or more references, each a registry
  host and a repository path, which locate it.
  [Request](01_Request/) states its form.
- **The response.** [Response](02_Response/)
  states the sequence of the main stream: exactly one response, first,
  followed by the response finish at once, or, after the held answer,
  when the scope ends.
- **The channels.** The client opens the channels that
  [Client Channels](03_Client%20Channels/) defines: the
  oci-manifest and oci-blob asks, byte for byte the asks of tags `0`
  and `1` of
  [containers.agents.run](../01_containers.agents.run/04_Server%20Channels/)
  and [containers.tools.run](../02_containers.tools.run/04_Server%20Channels/)
  with the client and the server exchanged; the oci-prove ask; the
  cancel; the info ask; the three icon asks; the enough ask; and the
  cancel of one blob ask. The server opens no
  channel on the scope.
- **The sources.** The server supplies the image from exactly the
  following sources, in the following order. The first is the
  client's Store, as [Image sources](../#image-sources)
  defines it: the server holds the image when the client owns the
  digest. The second is the registries the server is configured with,
  its [`images.registries`](../../06_Capabilities/#imagesregistries): where
  the client's Store does not supply the image, the server holds the
  image when it can obtain it, as `<registry>/<name>@<digest>`, from a
  registry in its `images.registries` that a reference of the request
  names. The server ignores a reference that names a registry not in
  its `images.registries`, and a reference whose `name` is not a
  repository path by the grammar of the OCI Distribution
  Specification. A request with no reference is answered from the
  client's Store alone. Where the source is the client's Store, the
  server serves each manifest and each blob byte for byte as it was
  when the image entered the Store.
- **Never another's.** The server never supplies the image from
  another identity's Store. An image in another identity's Store and
  not in the client's Store is not held on that account.
- **Never the client-sourced cache.** The server never supplies the
  image from an image it holds only because a client supplied it to a
  [containers.agents.run](../01_containers.agents.run/) or a
  [containers.tools.run](../02_containers.tools.run/), the
  source `Client` of [Image sources](../#image-sources). An
  image held only on that account is not held.
- **Held.** The byte `0` states that the server can supply the image
  the digest names from one of the two sources, as determined at the
  time of the answer. The platforms of the image that the server can
  supply follow the byte, as
  [Response](02_Response/) states. The answer
  names no source. The answer reserves
  nothing: a channel the client opens after it may be answered with a
  channel response finish that no channel response precedes, where the
  server can no longer supply the bytes it asks for.
- **Not found.** The byte `1` states that neither source supplies the
  image, as determined at the time of the answer. The answer states no
  reason: an image the server cannot obtain and an image the server
  could obtain and will not serve to this client receive the same
  answer.
- **Unsupported.** A server that holds out no
  [`images.store`](../../06_Capabilities/#imagesstore) capability and whose
  [`images.registries`](../../06_Capabilities/#imagesregistries) is empty has
  no source. It answers every request of this endpoint with exactly
  one response on the main stream, the byte `2` alone, before anything
  is looked up, and the response finish. A server that has exactly
  one of the two sources supplies the image from that source alone.
- **The error.** An error states that the server did not answer the
  question, and that nothing was determined about the image. An error
  is not a not-found answer.
- **No channel after a refusal.** After the byte `1`, the byte `2` or
  an error, the server answers no channel the client opens on the
  scope.
- **What the image reaches.** The server answers an oci-manifest or
  an oci-blob ask only for a digest the image of the scope reaches. The
  image reaches exactly the following digests: the digest of the
  request, which names a manifest; where that manifest is an image
  index, the digest of every manifest the index lists; and the digest
  of the config and of every layer of each image manifest so reached.
  The server answers an ask for any other digest with a channel
  response finish that no channel response precedes.
- **The proof.** The server answers an oci-prove ask with the proof
  that [Possession](../../10_Shared/01_Possession/) defines over the image of the
  scope, with the platform and the nonce of the ask, as
  [oci-prove](03_Client%20Channels/03_OCI%20prove/) states.
- **The document.** The server answers an info ask with the
  [document](../../10_Shared/02_Document/) of the image of the scope, read out of
  the image without running it, as
  [info](03_Client%20Channels/05_Info/) states. No other scope
  of the server answers an image's document.
- **The icons.** The server answers each of the three icon asks with
  one [icon](../../10_Shared/03_Icon/) of the image of the scope, read out of the
  image without running it, as
  [icon-svg](03_Client%20Channels/06_Icon%20SVG/),
  [icon-512](03_Client%20Channels/07_Icon%20512/) and
  [icon-64](03_Client%20Channels/08_Icon%2064/) state. No other
  scope of the server answers an image's icon.
- **The limit.** The server sends no part of a file of the image's
  `/.diverge` that is longer than `1048576` bytes: neither the
  document, as [Document](../../10_Shared/02_Document/#the-size) states, nor an
  icon, as [Icon](../../10_Shared/03_Icon/#the-size) states.
- **The client.** The client is the identity under which the
  connection was authorized, as [Authorization](../../04_Authorization/)
  provides. The client's Store is that identity's Store.
- **Asks in flight at once.** A client may have any number of asks
  open at once. The server answers each on its own channel, in
  whatever order it answers them.
- **The cancel.** The client ends the scope by opening the cancel
  channel. The server sends no answer to an ask still open, answers
  the cancel with the channel response finish, and sends the response
  finish, as [Cancels](../../03_Frames/06_Cancels/) provides. A connection that
  closes with the scope open ends the scope.
- **Not served.** A server that will not serve the request sends the
  response finish with no response before it and serves no channel,
  as [Endpoints](../) provides for a request not served.
