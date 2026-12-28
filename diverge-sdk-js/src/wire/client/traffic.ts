// What a connection has carried, and what it has open.

/**
 * What one connection has carried since it was opened, as its
 * `SocketHandle` counts it: every frame this end wrote and every frame
 * it read, whatever the frame — a request, a response, a channel's, a
 * finish, a credit, a cancel — each counted once, with its own encoded
 * length. The handshake's frames precede the handle, and are not among
 * them.
 *
 * The four only grow. What a connection is carrying NOW is the
 * difference between two readings, which is the reader's to take:
 * this states totals, and no rate.
 */
export interface Traffic {
  /** The frames this end has read. */
  readonly framesIn: number;
  /** The frames this end has written. */
  readonly framesOut: number;
  /** The bytes of the frames this end has read. */
  readonly bytesIn: number;
  /** The bytes of the frames this end has written. */
  readonly bytesOut: number;
}

/**
 * One connection's counters, shared by the handle that writes and the
 * router that reads: the `Registry` the two halves share holds it. The
 * rules:
 *
 * 1. Read without waiting. What the connection has carried, and
 *    whether anything is open on it, is asked exactly when a write is
 *    slow to leave. So every count here is a number read as it
 *    stands, and reading one waits on nothing.
 * 2. A frame is counted where it passes: outbound once the connection
 *    has taken it, inbound as it is read, decoded or not.
 * 3. A scope is counted from its minting to its finish. Up when this
 *    end claims the number; down when the router reads the scope's
 *    finish, or when the request that would have opened it never went
 *    out. A connection that ended keeps whatever it counted: nothing
 *    asks it again.
 */
export class Meter {
  #framesIn = 0;
  #framesOut = 0;
  #bytesIn = 0;
  #bytesOut = 0;
  #scopes = 0;

  /** Rule 2: one frame of `bytes` read. */
  read(bytes: number): void {
    this.#framesIn += 1;
    this.#bytesIn += bytes;
  }

  /** Rule 2: one frame of `bytes` written. */
  wrote(bytes: number): void {
    this.#framesOut += 1;
    this.#bytesOut += bytes;
  }

  /** Rule 3: a scope minted. */
  opened(): void {
    this.#scopes += 1;
  }

  /** Rule 3: a scope finished, or never asked for. */
  closed(): void {
    // Never below nothing: a finish for a scope counted out already
    // changes no count.
    if (this.#scopes > 0) {
      this.#scopes -= 1;
    }
  }

  /** The totals, as of now. */
  traffic(): Traffic {
    return { framesIn: this.#framesIn, framesOut: this.#framesOut, bytesIn: this.#bytesIn, bytesOut: this.#bytesOut };
  }

  /** The scopes open, as of now. */
  scopes(): number {
    return this.#scopes;
  }
}
