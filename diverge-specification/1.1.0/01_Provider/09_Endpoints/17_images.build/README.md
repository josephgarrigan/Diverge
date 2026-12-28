---
summary: 'Tag 16: a client hands a Containerfile and a directory of one of its volumes as the context, or none; the server sends the build’s output line by line, then exactly one response stating that the image is in the client’s Store, that the client owned its digest already, that the server has insufficient capacity for it, or an error, and the scope finishes; the image stays in the Store until the client deletes it.'
---

A client opens the scope with a request whose payload is the tag byte
`16` followed by the Containerfile, the context of
the build, and the platforms it is built for. The server sends zero or more responses, each one line
of the build's output, then exactly one response which states that
the image is in the client's Store, that the client owned the
digest the build produced already, that the server has insufficient
capacity for it, that something holds the context volume, that the server keeps no Store, that the server does not build for a platform the request names, or an error. The response finish follows that response, and no frame follows the finish. The client may stop the build with the one channel of [Client Channels](03_Client%20Channels/), the cancel; the server opens no channel on the scope.

- **The request.** The request carries the
  Containerfile as text, and the context: a directory of one of the
  client's volumes, or none.
  [Request](01_Request/) states its form.
- **The build.** The server builds the image the Containerfile
  describes, with the context as the build's working directory, by a
  tool of its own; this specification prescribes neither the tool nor
  what a Containerfile may contain. What the Containerfile may
  `FROM` is what the server can obtain, as it obtains any image. What
  it may `COPY` is the context. The server reads the context and
  writes nothing into it: a build copies in and not out.
- **The context.** When the request names a context, the server
  resolves `volume_name` against the identity under which the
  connection was authorized, as [Authorization](../../04_Authorization/)
  provides, and `volume_relative_path` against that volume as a
  [volume mount](../02_containers.tools.run/01_Request/) resolves
  its path. The server holds the volume for the duration of the build
  as a running container that mounts it holds it, under the
  [mode object](../../06_Capabilities/#the-mode-object) the server holds
  out for the volume's mode, as [Capabilities](../../06_Capabilities/#the-hold)
  states for a build's context. A request naming a volume not in the
  client's listing, and a path with a component that is empty, `.`
  or `..`, are each answered with an error, and nothing is built. A
  volume the server cannot hold — one an operation holds, one a
  running container holds beyond what `mount_many` allows, one a
  FUSE serve holds beyond what `mount_and_fuse_serve` allows — is
  answered with `ContextHeld`, the byte `4`, which is not an error,
  and nothing is built. The hold ends when the scope ends.
- **The platforms.** The request names one or more platforms. The
  server builds the image for exactly those. A platform that is not
  among the `platforms` of the server's
  [`images.store.build`](../../06_Capabilities/#imagesstore) capability is
  answered with the byte `7` alone, and nothing is built. For one
  platform the image is an image manifest for it; for more than one
  it is an index with one image manifest per platform. The image
  holds every platform it names.
- **The output.** The server sends each line the build's tool writes
  as one response, as a string, as the tool writes it. This
  specification prescribes nothing about the lines: a client shows
  them to a person and does not parse them.
- **The image.** The image is named by the manifest digest the build
  produces, and by nothing the client chooses. When the server sends
  the byte `1`, the image is in the client's Store, with the digest
  the response carries. From that
  moment, every [images.list](../15_images.list/) scope the
  client opens lists the image, and every list scope the client holds
  open is sent the image as added, until an
  [images.delete](../21_images.delete/) request by the client
  deletes it. The end of the scope, and the end of every connection
  of the client, leave the image in the Store. The server does not
  remove the image from the Store on its own account.
  [Response](02_Response/) states the form of
  the response.
- **Exists.** When the digest the build produces is the digest of an
  image already in the client's Store, the server sends the byte `2`
  followed by that digest. The server adds nothing to the client's
  Store and sends nothing to a list scope. The client's Store and listing are
  as they were before the request.
- **The client.** The client is the identity under which the
  connection was authorized. The image enters that identity's Store,
  and that identity alone can examine it, pull it, delete it,
  or run it from its Store: an [images.read](../22_images.read/)
  request by that identity naming the image's digest is answered Held, and a
  container request by that identity naming the digest runs the image
  from the Store, as [Image sources](../#image-sources)
  states. To any other identity the image is not in its Store, unless
  that identity has built or pushed an image of the same digest
  itself.
- **No description.** The request carries no description of the
  image, and the server keeps none. What an image is, the image
  states, in the `description` of its own
  [document](../../10_Shared/02_Document/), which
  [images.read](../22_images.read/) answers.
- **Insufficient capacity.** When the server's Store has no room for
  the image, it sends the byte `3`. No image enters the client's
  Store as a result of the request, and the client's listing is as it
  was before the request. The server does not send the byte `1` for
  an image the Store cannot hold. Whether the server determines this
  before the build or after is the server's own.
- **The error.** An error states that no image entered the client's
  Store, for a reason other than capacity, an owned digest or the
  context's hold — a build that failed, a context refused: the
  client's listing is as it was before the request. The output sent
  before the error states what the build said.
- **No Store, or no build.** A server that holds out no
  [`images.store`](../../06_Capabilities/#imagesstore) capability keeps no
  Store, and a server whose `images.store` has no `build` of the
  value `true` does not build. Each answers every request of this endpoint with exactly one
  response, the byte `5` alone, and the response finish, before
  anything is looked up; it sends no line of output, holds no volume
  and builds nothing. Every other requirement of this page holds for
  a server that holds the capability out.
