---
summary: 'Tag 31: a client exposes one path beneath its base URL for as long as the scope lives; the server answers exposed or exactly one refusal, and forwards every HTTP request it receives at the exposure’s URL to the client, as a pair of channels on the scope.'
---

A client opens the scope with a request whose payload is the tag byte
`31` followed by a path, as JSON. The server sends exactly one response first: the
exposed response, after which the scope stays open, or exactly one
refusal, after which the response finish follows. From the exposed
response to the response finish, the path is an **exposure**: the
server forwards every HTTP request it receives at the exposure's URL,
or at any URL beneath it, to the client, on the scope, and to no
other party: the server sends no request to a container it runs. This
section states what the server does, in the order it
does it. It states nothing about the client or about the party that
sends an HTTP request, the **caller**.

- **The request.** [Request](01_Request/) states its form.
- **The response.** [Response](02_Response/) states the one response
  and the sequence of the main stream.
- **The channels.** The client opens the channels that
  [Client Channels](03_Client%20Channels/) defines; the server opens
  the one channel that [Server Channels](04_Server%20Channels/)
  defines.

## The order

1. **The server reads the request.** A request whose payload does not
   decode is answered by a response finish that no response precedes,
   as [Endpoints](../) provides.
2. **The server consults the capability.** A server that does not
   hold out [`expose`](../../06_Capabilities/#expose) answers the
   request with exactly one response, the byte `2`, and the response
   finish, as that layer provides.
3. **The server checks the path.** A `path` that does not satisfy the
   path rule of [Request](01_Request/) is answered by exactly one
   response, the error `{"kind":"invalid"}`, and the response finish.
4. **The server takes the path.** A request whose `path` the identity
   of the connection already exposes, on that connection or on
   another, is answered by exactly one response, the byte `3`, and
   the response finish. The exposure that is open is not changed. The
   server does not consult the paths of any other identity.
5. **The server answers exposed.** The server sends exactly one
   response, the byte `0`, and holds the scope. The exposure exists
   from that response.
6. **The server forwards each request.** For as long as the scope
   lives, the server forwards every HTTP request it receives at the
   exposure's URL, or at any URL beneath it, as
   [A request](#a-request) states.
7. **The server ends the scope.** When it receives the client's
   [cancel](03_Client%20Channels/02_Cancel/), or when the client's
   connection ends, the server drops every request to the
   exposure that is in flight, ceases to forward to the exposure, and
   sends the response finish. No response precedes the finish but the
   exposed response.

A refused request exposes nothing. The server sends exactly one
refusal for a request. Items 2 to 4 state each refusal. This revision
prescribes nothing about which refusal the server sends for a request
to which both item 3 and item 4 apply.

## The URL

- **The URL of an exposure.** The URL of an exposure is the base URL
  of the identity that opened it, as [expose.url](../31_expose.url/)
  answers it, followed by `/`, followed by the exposure's `path`.
- **Beneath it.** A request to the URL of an exposure, and a request
  to any URL beneath it, is a request to the exposure.
- **The remainder.** The remainder of a request is the part of its
  URL that follows the exposure's `path`, the query included.

## A request

Each HTTP request to the
exposure is a pair of channels on the scope: the server's half, a
[request](04_Server%20Channels/01_Request/) channel the server
opens, and the client's half, a
[request](03_Client%20Channels/01_Request/) channel the client opens
quoting the same id.

- **The server's half.** The server opens exactly one channel for
  each request, carrying a request id the server minted and the
  request's head. The id is unique among the requests of the scope
  that are not over.
- **The head.** The head's `path` is the remainder of the request. It
  begins with `/`, and it is `/` alone where nothing follows the
  exposure's `path`. The `method` and the `headers` are the request's
  own, less the header that
  [the header removed](#the-rules-that-hold-throughout) removes.
- **The answer.** The client answers the server's half with the
  response: exactly one head, followed by zero or more pieces of the
  body, or exactly one error alone. The client's channel response
  finish ends the response.
- **Declined.** A channel response finish on the server's half that
  no head precedes states that the client declined the request. The
  server answers the caller with the status `502`, as
  [A request not served](#a-request-not-served) states.
- **The client's half.** The client opens at most one channel for
  each request, quoting the request id. The server answers it with
  the request's body: zero or more pieces, followed by exactly one
  end, followed by the channel response finish. The server sends the
  body of a request for which the client opens no half to no party.
- **An id that is not open.** A channel request of the client's half
  that quotes an id naming no request in flight, or an id whose half
  is open already, is answered by a channel response finish that no
  channel response precedes.
- **The upgrade.** After a head whose `status` is `101`, the protocol
  of the request is switched, as the upgrade rule of the proxy's
  [frontend](../../08_Container%20Proxy%20Endpoints/10_frontend/)
  scope states it: each piece on the client's half carries bytes the
  caller sends, and each piece on the server's half carries bytes for
  the caller, until either side ends. The end on the client's half
  follows the last of the caller's bytes.
- **The caller gone.** When the caller is gone before the response is
  whole, the server sends the channel response finish of the client's
  half with no end before it. The server goes on taking the channel
  responses the client sends on the server's half, and discards each,
  until the client finishes that channel or the scope ends.
- **One request stopped.** The client stops one request by finishing
  the server's half. No channel of the scope has a cancel of its own.

## A request not served

A request not served is a request to which the server sends the
caller no whole response of the client's. What the
server answers the caller is decided by whether the server has sent
the caller the head of the response.

- **Before the head.** The server answers the caller with exactly
  one response of its own: a status, with a body of zero bytes. The
  status is `404` or `502`, as the two items that follow state.
- **Not found.** The status is `404` where the URL is not served: no
  exposure is open at the URL.
- **No response.** The status is `502` where the exposure is open
  and gave no response: the client declines the request; the
  client's answer is an error; a frame of the answer that precedes the head
  does not decode; or the exposure ends while the server has sent
  the caller no head.
- **After the head.** The server closes the caller's connection, an
  upgraded connection included. The server sends the caller no
  status and no further byte.
- **The content of an error.** The server sends the caller no part
  of the content of an error the client sent.
- **No other response of the server's.** The server sends the caller
  no response of its own but the `404` and the `502` this section
  states. Every other response a caller receives is the client's
  own, forwarded.
- **Nothing else is disturbed.** A request not served ends no scope.
  The exposure stays open, and every other request to the exposure
  continues.

## The rules that hold throughout

- **The exposure is the scope.** An exposure exists from the exposed
  response to the response finish of its scope, and at no other time.
- **Dropped at the end.** At the end of the scope the server drops
  every request to the exposure that is in flight, and it answers
  the caller as [A request not served](#a-request-not-served)
  states. A caller to whom the server has sent no head is answered
  `502`. A caller to whom the server has sent the head has its
  connection closed, an upgraded connection included.
- **One exposure per path.** No two exposures of one identity have
  the same `path`, on the server as a whole. Two exposures of two
  identities may have the same `path`.
- **Any number at once.** One connection holds any number of expose
  run scopes open at once, each with its own `path`. The endpoint is
  neither of the two that
  [One open at a time](../#one-open-at-a-time) names.
- **The header removed.** The server removes every header whose name
  is `diverge.network`, compared without regard to case, from every
  request it forwards. This revision requires no other change of a request.
- **No cancel to the client.** The server sends the client no cancel
  on any channel of the scope. The server ends its answer on the
  client's half by the channel response finish.
- **The client alone.** The server forwards a request to an exposure
  to the client that opened it and to no other party. What the client
  does with a request is not the Protocol's to state.
