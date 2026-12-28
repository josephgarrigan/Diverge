// What an end supplies to the handshake.

import type { Peer } from "./peer.js";

/**
 * What signs as an identity: the private half of the key the
 * identity's token is bound to, kept wherever its holder keeps it.
 * The handshake asks it for one signature, and never for the key.
 */
export interface Signer {
  /**
   * The ML-DSA-87 signature of `message`, FIPS 204 Algorithm 2,
   * `ML-DSA.Sign`, pure, with the empty context: its `SIGNATURE_LEN`
   * bytes, encoded as Algorithm 26 encodes one.
   */
  sign(message: Uint8Array): Promise<Uint8Array>;
}

/**
 * What an end presents: its token, the public key the token is bound
 * to, and what signs with that key's private half — itself a `Signer`.
 * The three go together: a token presented with another key, or a key
 * with a signer of another, proves nothing, and the other end closes.
 */
export interface Presented extends Signer {
  /** The token: an access token bound to `key` as RFC 9449 binds one, its `cnf.jkt` the key's thumbprint. */
  readonly token: string;
  /** The ML-DSA-87 public key the token is bound to: its `PUBLIC_KEY_LEN` bytes. */
  readonly key: Uint8Array;
}

/** The other end, judged: the identity its token establishes, and the thumbprint of the key the token is bound to, which the handshake then holds the other end's key to. */
export interface Judged {
  /** The identity. */
  readonly peer: Peer;
  /** The thumbprint the token names in its `cnf.jkt`: thirty-two bytes. */
  readonly thumbprint: Uint8Array;
}

/**
 * An end's own side of the handshake: its token and its key to
 * present, and its judgment of the other end's token. One interface for
 * both ends, because both do both: the connector presents and then
 * verifies, the connectee verifies and then presents.
 *
 * A rejection is a reason for the caller's log. It never reaches the
 * wire: a failed handshake is a close, and nothing else.
 */
export interface Authenticator {
  /** This end's token, good for presenting now, the key it is bound to, and what signs with that key: those of the identity it connects as or answers as. Rejects when this end holds no such identity, or cannot get a token for it. */
  present(): Promise<Presented>;
  /**
   * The other end's `token`, presented from `address`, judged: the
   * identity it establishes and the thumbprint it names, or a
   * rejection with why it is not accepted. A token bound to no key is
   * not accepted. The handshake, not this, then checks that the key
   * the other end sent is the one named, and that the other end holds
   * it. `address` is the other end's IP address where the transport
   * says it, and `0.0.0.0` where it does not — a browser's never does.
   */
  verify(token: string, address: string): Promise<Judged>;
  /**
   * The handshake failed after `verify` accepted `peer`: whatever this
   * end took for `peer` in accepting it, where an authenticator takes
   * anything, is let go. Called at most once per handshake, and
   * only after `verify` resolved; a handshake that completes never
   * calls it. Absent, nothing is taken and nothing is let go.
   */
  abandon?(peer: Peer): Promise<void>;
}
