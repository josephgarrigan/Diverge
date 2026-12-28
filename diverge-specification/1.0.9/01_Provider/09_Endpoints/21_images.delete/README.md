---
summary: 'Tag 20: a client names an image of its Store by digest and zero or more platforms of it; the server sends exactly one response stating that the image, or the platforms named, are no longer in the client’s Store, that a running container runs the image and nothing was deleted, that a platform named is not held and nothing was deleted, or an error, and the scope finishes; the deletion is not reversible.'
---

A client opens the scope with a request whose payload is the tag byte
`20` followed by the digest of an image and zero or more platforms of
it. The server sends exactly one response, which states that the
image, or the platforms named, are deleted, that a running container
of the client runs the image and nothing was deleted, that the server
keeps no Store, that a platform named is not held and nothing was
deleted, or an error. The response finish follows
the response, and no frame follows the finish.

- **The request.** The request carries the digest of one image and
  zero or more platforms.
  [Request](01_Request/) states its form.
- **The image named.** The client names an image by the `digest` its
  [images.list](../15_images.list/) listing gave it. The server
  resolves the digest against the Store of the identity under which
  the connection was authorized, as [Authorization](../../04_Authorization/)
  provides. A digest of no image in the client's Store is answered
  with an error. A client cannot delete an image from another
  client's Store.
- **The deletion.** When the server sends the byte `0`, the image is
  no longer in the client's Store. From that moment, every
  [images.list](../15_images.list/) scope the client opens
  omits the image, and every list scope the client holds open that
  was sent the image as added is sent it as removed. The digest then
  names no image of the client's Store, and every request of this
  family by the client naming it is answered as for a digest of no
  image in the client's Store, until an
  [images.build](../17_images.build/), an
  [images.push](../18_images.push/) or an
  [images.merge](../19_images.merge/) request by the client
  brings an image of that digest into the client's Store again. An
  [images.read](../22_images.read/) request by the client naming the
  digest is answered as for any image that is not in the client's
  Store: from the registries its references name, where the server
  has them, and otherwise NotFound. [Response](02_Response/) states the
  form of the response.
- **No platform named.** A request that names no platform deletes
  the image, as this page states.
- **Platforms named.** A request that names one or more platforms
  deletes exactly those platforms of the image from the client's
  Store. When the server sends the byte `0`, the client holds the
  image for every platform it held before the request except those
  named. The digest names the same image of the client's Store: the
  manifest of the image is unchanged and names every platform it
  named before. From that moment, every
  [images.list](../15_images.list/) scope reports the image
  with a `platforms` that omits the platforms named, and every list
  scope the client holds open is sent the image as changed.
- **Every platform named or none.** The server deletes every platform
  the request names or none of them. Where the request names a
  platform that the client does not hold of the image, the server
  sends the byte `4` and deletes nothing.
- **Every held platform named.** A request that names every platform
  the client holds of the image deletes the image, as a request that
  names no platform does.
- **What a platform shares.** The deletion of a platform removes the
  platform from what the client holds of the image and nothing else.
  The server keeps every manifest and every blob that another
  platform the client holds of the image, another image of the
  client's Store, or an image in another identity's Store references.
- **Other Stores.** The deletion removes the image from the client's
  Store alone. An image of the same digest in another identity's Store
  is unaffected by it. The server keeps every manifest and every blob
  that an image in another identity's Store references, and removes
  the bytes of the image that nothing else it keeps references. The
  room those bytes took is the Store's again.
- **One request.** The request is the whole of the exchange. No frame
  precedes it, no confirmation follows it, and the deletion is not
  reversible.
- **An image in use.** When, at the time of the request, a running
  container of the client runs the image, and the request names no
  platform or names a platform the server runs containers for, the
  server deletes nothing and sends the byte `1`. The image and the client's listing are
  as they were before the request. The server does not send the byte
  `0` for an image a running container of the client runs at the time
  of the request.
- **The error.** An error states that the server did not delete the
  image, for a reason other than a running container. The client's
  Store and listing are as they were before the request.
- **No Store.** A server that holds out no
  [`images.store`](../../06_Capabilities/#imagesstore) capability keeps no
  Store and answers every request of this endpoint with exactly one
  response, the byte `2` alone, and the response finish, before
  anything is looked up. Every other requirement of this page holds
  for a server that holds the capability out.
