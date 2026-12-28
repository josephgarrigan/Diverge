---
summary: 'Three authorization frames precede every other frame of a connection: each party presents a token bound to an ML-DSA-87 key, sends that key, and proves by a signature over the exchange that it holds it, and the two parties agree a shared secret by X25519 and ML-KEM-1024 together; a party that does not accept the other closes the connection, and no frame says why.'
files:
  auth: diverge-sdk-rs/src/wire/frame/auth.rs
---

The party that initiated the WebSocket connection is the
**connector**; the party that accepted it is the **connectee**. Either
protocol role may occupy either position: a client may connect to a
server, and a server may connect to a client. The **handshake** is
exactly three authorization frames: the connector sends the
**offer**, the connectee sends the **answer**, and the connector sends
the **proof**. Each party presents exactly one token and exactly one
identity key. Each token is bound to a key, and each party proves, by
a signature over the handshake, that it holds the private key of the
key its token is bound to. The two tokens need not name the same
issuer. The offer and the answer also carry the one-time keys from
which the two parties agree a shared secret. A party that does not
accept the other party's token, whose check of the other party's key
fails, whose check of the other party's signature fails, or whose key
exchange yields no shared secret, closes the connection. The
handshake yields the keys under which every later message of the
connection is sealed, as [Sealing](../05_Sealing/) states.

## The requirement

- **Every connection of the Protocol.** This layer governs every
  connection on which the Protocol is served. A connection that a
  layer of this specification declares to be no connection of the
  Protocol is not governed by this layer, and carries no authorization
  frame.
- **Three frames, in order.** The handshake is exactly three frames of
  type `0`. The offer precedes the answer, and the answer precedes the
  proof. The scope and channel fields of each are ignored.
- **The offer is first.** The connector's first frame is the offer.
  No frame of either party precedes it.
- **The answer follows acceptance.** The connectee sends the answer
  after it has accepted the connector's token, has verified that the
  connector's identity key is the token's key, and has computed the
  [shared secret](#the-shared-secret), and not before. The answer is
  the connectee's first frame.
- **The proof follows verification.** The connector sends the proof
  after it has accepted the connectee's token, has verified that the
  connectee's identity key is the token's key, has verified the
  connectee's signature, and has computed the shared secret, and not
  before.
- **Completion.** The handshake is complete at the connector when it
  has sent the proof. The handshake is complete at the connectee when
  it has verified the connector's signature.
- **Nothing else before completion.** A party at which the handshake
  is not complete sends no frame other than its authorization frames,
  and serves no frame of the other party's.
- **No shared issuer.** The connectee's token and the connector's
  token need not name the same issuer. Each party presents the token
  of the identity it presents itself as, whatever issuer the other
  party's token names. A party does not close a connection because
  the other party's token names an issuer other than that of its own
  token.
- **Exactly these.** The connector sends exactly two authorization
  frames, and the connectee sends exactly one. An authorization frame
  that a party receives after the handshake is complete at that party
  is a protocol violation; the party receiving it closes the
  connection.
- **Each party judges the token.** Each party alone determines whether
  the other party's token is acceptable, and which token it presents.
  The criteria of acceptability — the issuers a party trusts, the
  token's signature, the expiry, the audience, and the subjects a
  party admits — are not part of this protocol, with one exception:
  a token that is bound to no key, as [The token](#the-token) states,
  is not acceptable to any party.
- **The protocol judges the key.** A party completes no handshake in
  which the other party's identity key is not the other party's
  token's key, and none in which the other party's signature does not
  verify against that identity key.
- **Any number of connections per identity.** A provider serves one
  identity over any number of connections at once, whichever party
  connected each. The provider serves each connection by itself: a
  scope belongs to the connection on which its request arrived, and
  every frame of the scope is carried on that connection. A handshake
  that completes at the provider under an identity ends no other
  connection, of that identity or of any other. A handshake that does
  not complete ends no connection.
- **A connection's end is its own.** The end of a connection ends
  every scope that was opened on that connection. It ends a scope
  that was opened on another connection only where the end of a scope
  of the ended connection ends that scope, as the end of a run ends
  every [containers.fuse_serve](../09_Endpoints/03_containers.fuse_serve/)
  scope of its container. Where a page of the
  [Endpoints](../09_Endpoints/) layer states what the server does
  when the client's connection ends, the connection is the connection
  on which the scope was opened.
- **One identity is one caller.** Every connection of one identity is
  a connection of one caller, and the provider serves every scope on
  each under that identity. A container that a request on one
  connection runs is found by a request that names it on another
  connection of the identity, as
  [containers.fuse_serve](../09_Endpoints/03_containers.fuse_serve/)
  states. An exposure that a request on one connection opens is an
  exposure of the identity, and its path is taken on every connection
  of the identity, as [expose.run](../09_Endpoints/32_expose.run/)
  states. A change that a request on one connection makes to the
  volumes of the identity, or to its Store, is sent on every
  [volumes.list](../09_Endpoints/04_volumes.list/) scope and every
  [images.list](../09_Endpoints/15_images.list/) scope that another
  connection of the identity holds open, as those pages state.
- **One listing of each per connection.** At most one
  [volumes.list](../09_Endpoints/04_volumes.list/) scope and at most
  one [images.list](../09_Endpoints/15_images.list/) scope are open
  on one connection at a time, as
  [One open at a time](../09_Endpoints/#one-open-at-a-time) provides.
  A listing open on one connection of an identity has no bearing on a
  request for a listing on another connection of the identity.
- **The generation is no part of the handshake.** Which of the
  connections of an identity are the identity's own at a given time
  is stated by the [generation](../09_Endpoints/25_generation/)
  request, and by nothing in the handshake. No authorization frame
  carries a generation, and a connection is in no generation when its
  handshake completes.

## The token

- **The form.** A token is a JSON Web Token, as RFC 7519 defines one,
  encoded as UTF-8. It is an access token, bound to a key as RFC 9449
  binds one.
- **The issuer.** The token's `iss` claim names the issuer of the
  token. A party does not determine the issuer of its own token from
  the other party's token.
- **The key.** The token carries the `cnf` claim, as RFC 7800 defines
  it, whose value is a JSON object with the member `jkt`. The value
  of `jkt` is a string: the 32 bytes of a
  [thumbprint](#the-thumbprint), encoded as base64url without
  padding. The key whose thumbprint it is is the **token's key**.
- **No key.** A token that carries no `cnf` claim, a `cnf` claim with
  no `jkt` member, and a `jkt` member that is not 32 bytes encoded as
  base64url each bind the token to no key.

**Remark.** The token's issuer signs the `cnf` claim with every other
claim of the token, and writes it only for a key whose holder proved
possession to the issuer, as RFC 9449 states. The token therefore
states, on the issuer's word, both whom it names and which key that
party holds. A party that holds a copy of another party's token and
does not hold the private key of the token's key cannot complete a
handshake with it.

## Keys and signatures

- **The identity key.** An identity key is an ML-DSA-87 public key,
  as FIPS 204 defines one: exactly 2592 bytes, encoded as FIPS 204
  Algorithm 22, `pkEncode`, encodes one. Every sequence of 2592 bytes
  is an identity key.
- **A signature.** A signature is an ML-DSA-87 signature, as FIPS 204
  Algorithm 2, `ML-DSA.Sign`, makes one, in its pure form, with the
  empty context: exactly 4627 bytes, encoded as FIPS 204 Algorithm 26,
  `sigEncode`, encodes one.
- **Verification.** A party verifies a signature as FIPS 204
  Algorithm 3, `ML-DSA.Verify`, verifies one, in its pure form, with
  the empty context. A signature of 4627 bytes that FIPS 204
  Algorithm 27, `sigDecode`, rejects does not verify.
- **Hedged or deterministic.** A party that signs may make its
  signature in the hedged variant of FIPS 204, with fresh randomness,
  or in the deterministic variant. A party that verifies accepts
  either, and does not distinguish them.
- **The one-time X25519 key.** A one-time X25519 key is a public key
  of the function X25519, as RFC 7748 defines it: exactly 32 bytes,
  the u-coordinate of a point of Curve25519, little-endian, as
  RFC 7748, Section 5 encodes one.
- **The encapsulation key.** An encapsulation key is an ML-KEM-1024
  encapsulation key, as FIPS 203 defines one: exactly 1568 bytes,
  encoded as FIPS 203, Section 7.1 lays one out.
- **The ciphertext.** A ciphertext is an ML-KEM-1024 ciphertext, as
  FIPS 203 defines one: exactly 1568 bytes, encoded as FIPS 203,
  Section 7.2 lays one out.

## The thumbprint

The thumbprint of an identity key is the SHA-256 hash, as RFC 7638
defines the thumbprint of a JSON Web Key, of the following bytes,
with no byte before, between or after the members shown.

```text
{"alg":"ML-DSA-87","kty":"AKP","pub":"<pub>"}
```

- **The members.** The bytes are the identity key as a JSON Web Key
  of the key type `AKP`, as RFC 9964 defines one, with its required
  members alone, in lexicographic order: `alg`, the string
  `ML-DSA-87`; `kty`, the string `AKP`; and `pub`.
- **The key.** `<pub>` is the 2592 bytes of the identity key, encoded
  as base64url without padding.
- **The result.** The thumbprint is the 32 bytes of the hash.

## The offer

The offer's payload is the connector's one-time X25519 key, followed
by the connector's encapsulation key, followed by the connector's
identity key, followed by the connector's token.

```text
[one-time X25519 key: 32 bytes][encapsulation key: 1568 bytes][identity key: 2592 bytes][token …]
```

- **The one-time X25519 key.** The first 32 bytes: a one-time X25519
  key. The connector generates the X25519 key pair for this
  connection, and uses it for no other.
- **The encapsulation key.** The next 1568 bytes: an encapsulation
  key. The connector generates the ML-KEM-1024 key pair, as FIPS 203
  `ML-KEM.KeyGen` generates one, for this connection, and uses it for
  no other.
- **The identity key.** The next 2592 bytes: the identity key that is
  the connector's token's key.
- **The token.** Every byte after the identity key: the connector's
  token. No length field precedes it, because WebSocket already
  delimits messages.
- **Malformed.** A payload of fewer than 4193 bytes and a payload
  whose bytes after the first 4192 are not valid UTF-8 are malformed.

## The answer

The answer's payload is the connectee's one-time X25519 key, followed
by the connectee's ciphertext, followed by the connectee's identity
key, followed by the connectee's signature, followed by the
connectee's token.

```text
[one-time X25519 key: 32 bytes][ciphertext: 1568 bytes][identity key: 2592 bytes][signature: 4627 bytes][token …]
```

- **The one-time X25519 key.** The first 32 bytes: a one-time X25519
  key. The connectee generates the X25519 key pair for this
  connection, and uses it for no other.
- **The ciphertext.** The next 1568 bytes: the ciphertext that FIPS
  203 `ML-KEM.Encaps` yields when the connectee encapsulates to the
  offer's encapsulation key.
- **The identity key.** The next 2592 bytes: the identity key that is
  the connectee's token's key.
- **The signature.** The next 4627 bytes: a signature made with the
  private key of the connectee's identity key, over the
  [transcript](#the-transcript) followed by the byte `1`.
- **The token.** Every byte after the signature: the connectee's
  token.
- **Malformed.** A payload of fewer than 8820 bytes and a payload
  whose bytes after the first 8819 are not valid UTF-8 are malformed.

## The proof

The proof's payload is the connector's signature, and nothing else.

```text
[signature: 4627 bytes]
```

- **The signature.** Exactly 4627 bytes: a signature made with the
  private key of the connector's identity key, over the
  [transcript](#the-transcript) followed by the byte `0`.
- **Malformed.** A payload of any length other than 4627 bytes is
  malformed.

A party that receives a malformed payload closes the connection. The
three payloads are defined by `diverge-sdk-rs/src/wire/frame/auth.rs`:

```rust
{{ auth }}
```

## The identity key is the token's key

- **The check.** A party computes the thumbprint of the identity key
  the other party sent, and compares it with the thumbprint the other
  party's token carries as `jkt`. Where the two differ, the identity
  key is not the token's key, and the party closes the connection.
- **Before the signature.** A party makes this check before it
  verifies the other party's signature, and verifies the signature
  against the identity key only where the check holds.

## The transcript

The transcript is the following bytes, in order.

```text
"diverge handshake"               17 bytes, ASCII
[connector one-time X25519 key]   32 bytes
[connector encapsulation key]     1568 bytes
[connectee one-time X25519 key]   32 bytes
[connectee ciphertext]            1568 bytes
[connector token length]          u32, big-endian
[connector token …]
[connectee token length]          u32, big-endian
[connectee token …]
```

- **The label.** The 17 bytes of the ASCII string
  `diverge handshake`, with no terminator.
- **The key exchange.** The 32 bytes of the offer's one-time X25519
  key, followed by the 1568 bytes of the offer's encapsulation key,
  followed by the 32 bytes of the answer's one-time X25519 key,
  followed by the 1568 bytes of the answer's ciphertext.
- **The tokens.** The connector's token, preceded by its length in
  bytes as a `u32`, big-endian, followed by the connectee's token,
  preceded by its length in bytes as a `u32`, big-endian. Each token
  is the bytes its frame carried.
- **The identity keys.** The transcript does not carry the identity
  keys. Each token carries the thumbprint of its party's identity key,
  and the transcript carries both tokens.
- **What a party signs.** The connectee signs the transcript followed
  by the byte `1`. The connector signs the transcript followed by the
  byte `0`. No signature of one party is a signature of the other.
- **Verification.** A party verifies the other party's signature
  against the other party's identity key, over the transcript
  followed by the other party's byte. A signature that does not
  verify fails the check.

**Remark.** The transcript includes both one-time X25519 keys, the
encapsulation key and the ciphertext, and each party generates its
one-time keys for one connection. A signature made for one connection
therefore verifies on no other.

## The shared secret

- **The ML-KEM-1024 secret.** The connectee encapsulates to the
  offer's encapsulation key with FIPS 203 `ML-KEM.Encaps`, which
  yields the ciphertext and 32 bytes. The connector decapsulates the
  answer's ciphertext with FIPS 203 `ML-KEM.Decaps` and the
  decapsulation key of its encapsulation key, which yields 32 bytes.
  These 32 bytes are the **ML-KEM-1024 secret**.
- **No encapsulation key.** A connectee that receives an
  encapsulation key that the encapsulation key check of FIPS 203,
  Section 7.2 rejects closes the connection.
- **No check of the ciphertext.** The connector decapsulates every
  ciphertext of 1568 bytes, and closes no connection because of the
  ciphertext's value.
- **The X25519 secret.** Each party computes the function X25519, as
  RFC 7748, Section 6.1 applies it, of its own one-time X25519
  private key and the other party's one-time X25519 key. The result is
  32 bytes, the **X25519 secret**. Both parties compute the same
  value.
- **All zero.** A party whose X25519 secret is 32 bytes of zero closes
  the connection.
- **The shared secret.** The **shared secret** is 64 bytes: the 32
  bytes of the ML-KEM-1024 secret, followed by the 32 bytes of the
  X25519 secret.
- **The one-time private keys.** A party uses its one-time X25519
  private key, and the connector its ML-KEM-1024 decapsulation key,
  for the computation of this one shared secret, and retains neither
  once it has derived the session keys.

The keys that the shared secret and the transcript yield are stated
in [Sealing](../05_Sealing/).

## Refusal is a close

No frame states a refusal.

- A token a party **accepts**, from a party whose identity key is the
  token's key and whose signature verifies, is followed by the
  connection proceeding.
- A token a party **does not accept** is followed by closure of the
  connection, and by nothing else. The party sends no frame that
  states the refusal.
- An identity key that **is not the token's key** is followed by
  closure of the connection, and by nothing else.
- A signature that **does not verify** is followed by closure of the
  connection, and by nothing else.
- An encapsulation key that **the check rejects**, and an X25519
  secret that **is all zero**, are each followed by closure of the
  connection, and by nothing else.
- A party that holds no token to present closes the connection, and
  sends nothing.
- A connection that ends before the handshake is complete carries no
  service.

**Remark.** An invalid, an expired and an untrusted token, a token
bound to no key, an identity key that is not the token's key, a
signature that does not verify, and a key exchange that yields no
shared secret are indistinguishable from the other party's side: each
is observed as a connection that closed.

## What acceptance establishes

Completion of the handshake establishes, at each party, the other
party's **identity**: the pair of the `iss` and `sub` claims of the
token the other party presented. Each party holds the other's
identity for the life of the connection. Where the client is the
connector, the server serves every scope on the connection under the
client's identity. The identity is the receiving party's own value:
the server does not transmit it on the wire, does not derive a value
it sends from it, and does not serve a scope under any identity other
than that of the connection the scope was opened on. The layers at
which the identity bears on an exchange name it where it applies.
