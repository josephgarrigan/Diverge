---
summary: 'Tag 14: a client asks which images are in its Store; the server sends every such image as added, says when the listing is whole, keeps sending as images enter the Store, come to hold more platforms or a further reference, and are deleted, and finishes when the client cancels.'
---

A client opens the scope with a request whose payload is the tag byte
`14` and nothing more. The server sends every image in the client's
Store, one response each, then the word that the listing is whole,
and keeps the scope open: an image that enters the Store is sent as
added, an image of which more platforms are held, or to which a
reference is added, as changed, and an image
deleted as removed, for as long as the scope lives. The scope ends at
the client's cancel, at the client's connection ending, or at an
error; the response finish follows, and no frame follows the finish.
A connection holds at most one images.list scope open at a time, as
[One open at a time](../#one-open-at-a-time) provides.

- **The request.** The request carries no parameter; the tag is the
  whole of it. [Request](01_Request/) states its
  form.
- **The response.** [Response](02_Response/)
  states the responses and the sequence of the main stream.
- **The channels.** The client opens the one channel of
  [Client Channels](03_Client%20Channels/), the cancel. The
  server opens no channel on a list scope.
- **The listing.** The listing is zero or more images. The listing
  contains every image in the client's Store, as
  [Image sources](../#image-sources) defines it — every image
  the client built by an [images.build](../17_images.build/)
  request, pushed by an [images.push](../18_images.push/)
  request or made by an [images.merge](../19_images.merge/)
  request, and has not deleted by an
  [images.delete](../21_images.delete/) request — and no other
  image. An image is named by its `digest` alone: the client names an
  image of the listing by its digest in an
  [images.stat](../16_images.stat/),
  [images.read](../22_images.read/) and
  [images.delete](../21_images.delete/) request, and in a
  container request. No image has a name. An image absent from the
  listing is one the client cannot name in an
  [images.stat](../16_images.stat/) or
  [images.delete](../21_images.delete/) request. The Containerfile an image
  was built from is reported by [images.stat](../16_images.stat/),
  one image at a time.
- **The client.** The client is the identity under which the
  connection was authorized, as [Authorization](../../04_Authorization/)
  provides. The listing is that identity's Store, and contains no
  image that is in another identity's Store and not in that
  identity's.
- **No eviction.** The server does not remove an image from the
  listing on its own account. An image stays listed until the client
  deletes it.

## The order

1. **The server reads the request.** A request whose payload has no
   byte is not a request of any endpoint, as [Endpoints](../)
   provides.
2. **The server sends the listing.** The server sends every image in
   the client's Store, one response each, the byte `0` followed by the
   image. A client whose Store holds no image is sent none.
3. **The server says the listing is whole.** The server sends exactly
   one response whose payload is the byte `3` and nothing else. The
   server sends it exactly once on a scope, after every response of
   step 2 and before any other response.
4. **The server keeps the listing.** For the life of the scope: when
   the server has sent the byte `1` of an
   [images.build](../17_images.build/) request by the client,
   the byte `1` of an [images.push](../18_images.push/) request
   by the client, or the byte `0` of an
   [images.merge](../19_images.merge/) request by the client, it
   sends the image as added; when an
   [images.push](../18_images.push/) request by the client has
   added platforms to those the Store holds of an image listed, an
   [images.delete](../21_images.delete/) request by the client that
   names platforms has deleted platforms of it, or an
   [images.publish](../20_images.publish/) request by the client
   has added a reference to it, it sends the image as changed; when it
   has sent the
   byte `0` of an [images.delete](../21_images.delete/) request
   by the client that names no platform, it sends the image as
   removed.
5. **The server ends the scope.** When the server receives the
   client's [cancel](03_Client%20Channels/01_Cancel/), or the
   client's connection ends, the server sends the response finish.
   When the server cannot list, it sends the byte `5` followed by an
   error and the response finish.

## The rules that hold throughout

- **No end of its own.** The server does not end the scope because
  the client's Store holds no image, nor because every image listed
  has been removed. The client's cancel, the client's connection
  ending, and an error are the only ends.
- **Once per digest.** The server sends an image as added exactly
  once while it is listed, and as removed exactly once, only after it
  was sent as added. An image deleted and then built or pushed again
  is sent as removed and then as added.
- **What changes.** The server sends an image as changed only after
  it was sent as added and before it is sent as removed, and only
  when its `platforms` or its `references` differ from those the
  server last sent for it on the scope. The `digest`, the `created`
  and the `manifest_platforms` of an image sent as changed equal
  those it was sent as added with. No other change to an image
  exists: an image has no description in the Store, and the document
  an image carries is part of the image and does not change.
- **An empty listing.** The byte `3` with no response before it
  states that the client's Store holds no image. An empty listing is
  not an error.
- **The error.** An error states that the server did not list, or
  could not keep listing, and that nothing is determined about the
  client's Store from the moment it is sent. Responses sent before
  the error were sent as the listing stood. An error is not an empty
  listing.
- **No Store.** A server that holds out no
  [`images.store`](../../06_Capabilities/#imagesstore) capability keeps no
  Store and answers every request of this endpoint with exactly one
  response, the byte `4` alone, and the response finish, before
  anything is looked up; it sends no image, no byte `3` and serves no
  channel. Every other requirement of this page holds for a server
  that holds the capability out.
