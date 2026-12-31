// The read scope, held: the channels a caller opens on it.

import { z } from "zod";
import { valueOf, splitTag } from "../../../../../../wire/decode.js";
import { decodeServerFrame } from "../../../../../../wire/frame/server.js";
import type { Handle, Scope } from "../../../../../../wire/client/index.js";
import { ChannelStream } from "../../../../containers/client/channel_stream.js";
import { OpenError, UnaryError } from "../../../../containers/client/error.js";
import { unary } from "../../../../containers/client/unary.js";
import type { Document } from "../../../../../../shared/containers/info/document.js";
import type { Error as Refusal } from "../../../../../../shared/error.js";
import * as icon from "../../../../../../shared/containers/icon/response/frame.js";
import { MAX_BYTES } from "../../../../../../shared/containers/info/limit.js";
import * as info from "../../../../../../shared/containers/info/response/frame.js";
import * as blob from "../../../../../../shared/containers/oci/blob/response/frame.js";
import * as manifest from "../../../../../../shared/containers/oci/manifest/response/frame.js";
import * as prove from "../../../../../../shared/containers/oci/prove/response/frame.js";
import type * as prove_request from "../../../../../../shared/containers/oci/prove/request/request.js";
import * as channel_request from "../channel_request/index.js";

/** How a held read scope ended. */
export type End = "finished" | "closed";

/**
 * What a read scope says on its main stream after its first held:
 * more platforms found, a civilization's held after its first; `settled`, a
 * civilization looking no further; or the scope's end.
 */
export type More = { readonly held: readonly string[] } | "settled" | End;

/** The tag a held leads with on a read scope's main stream, a provider's and a civilization's alike. */
const HELD = 0;

/** The tag a civilization's settled is, on its read scope's main stream. */
const SETTLED = 4;

/** A blob's pieces, each appending, to the channel's finish; none at all is a digest the image does not reach. */
export type BlobStream = ChannelStream<Uint8Array, never>;

/**
 * A read scope answered held: the channels this side opens on it, one
 * per ask, several in flight at once if wanted, and the cancel.
 * Nothing happens on its own: dropping it sends nothing; `cancel` asks
 * for the scope's finish, and `wait` reads it.
 */
export class ExecuteHandle {
  readonly #handle: Handle;
  readonly #scope: Scope;
  readonly #platforms: readonly string[];
  #end: Promise<End> | undefined;

  constructor(handle: Handle, scope: Scope, platforms: readonly string[] = []) {
    this.#handle = handle;
    this.#scope = scope;
    this.#platforms = platforms;
  }

  /** The platforms the first held carried: all a provider can supply, or the first a civilization found. */
  get platforms(): readonly string[] {
    return this.#platforms;
  }

  /**
   * What the scope says next on its main stream. A civilization's scope goes
   * on after its first held: a held for each source that adds
   * platforms, then exactly one `settled`. A provider's says nothing
   * more until its end. This and `wait` read the one stream: read
   * every `more` to the `settled` before waiting for the end.
   */
  async more(): Promise<More> {
    for (;;) {
      const bytes = await this.#scope.responseReceiver.next();
      if (bytes === undefined) {
        return "closed";
      }
      let envelope;
      try {
        envelope = decodeServerFrame(bytes);
      } catch {
        return "closed";
      }
      if (envelope.kind === "response_finish") {
        return "finished";
      }
      if (envelope.kind !== "response") {
        continue;
      }
      try {
        const [tag, rest] = splitTag(envelope.payload);
        if (tag === HELD) {
          return { held: z.array(z.string()).parse(valueOf(rest)) };
        }
        if (tag === SETTLED) {
          return "settled";
        }
      } catch {
        // Passed over, as anything else on the stream is.
      }
    }
  }

  /** Ask a civilization's scope to look no further. Nothing but the finish answers on the channel this opens. */
  async enough(): Promise<void> {
    try {
      await this.#handle.sendChannelRequest(this.scope, channel_request.encode("enough"));
    } catch (cause) {
      throw new OpenError("send", cause);
    }
  }

  /** The scope's number. */
  get scope(): number {
    return this.#scope.scope;
  }

  /** The manifest under `digest` the image reaches, with its media type; `undefined` for one it does not. */
  async manifest(digest: string): Promise<manifest.Frame | undefined> {
    try {
      return await unary<manifest.Frame, never>(this.#handle, this.scope, channel_request.encode({ oci_manifest: { digest } }), (payload) => ({
        item: manifest.decode(payload),
      }));
    } catch (error) {
      if (error instanceof UnaryError && error.kind === "unanswered") {
        return undefined;
      }
      throw error;
    }
  }

  /** The blob under `digest` the image reaches, in pieces; a stream with none is one it does not. */
  async blob(digest: string): Promise<BlobStream> {
    let channel;
    try {
      channel = await this.#handle.sendChannelRequest(this.scope, channel_request.encode({ oci_blob: { digest } }));
    } catch (cause) {
      throw new OpenError("send", cause);
    }
    return new ChannelStream<Uint8Array, never>(channel.responseReceiver, (payload) => ({ item: blob.decode(payload) }));
  }

  /** The 32 bytes of the proof over the image, under `request`'s platform and nonce; `undefined` where it is not held. */
  async prove(request: prove_request.Request): Promise<Uint8Array | undefined> {
    try {
      return await unary<Uint8Array, never>(this.#handle, this.scope, channel_request.encode({ oci_prove: request }), (payload) => ({
        item: prove.decode(payload),
      }));
    } catch (error) {
      if (error instanceof UnaryError && error.kind === "unanswered") {
        return undefined;
      }
      throw error;
    }
  }

  /**
   * The image's `/.diverge/DIVERGE.md`, parsed; `undefined` for an image that
   * ships none. The source reads the file out of the image without
   * running it; a file it cannot read, or that is no document, is the
   * `refused` error carrying the source's own words, and one larger
   * than `MAX_BYTES` the `refused` error in this side's, of kind `info`.
   */
  async info(): Promise<Document | undefined> {
    return await unary<Document | undefined, Refusal>(this.#handle, this.scope, channel_request.encode("info"), (payload) => {
      const answer = info.decode(payload);
      if (answer === "missing") {
        return { item: undefined };
      }
      if (answer === "too_large") {
        return { refusal: { kind: "info", error: `the image's document is larger than ${MAX_BYTES} bytes` } };
      }
      if ("error" in answer) {
        return { refusal: answer.error };
      }
      return { item: answer.info };
    });
  }

  /**
   * The image's SVG icon, its `/.diverge/icon.svg`, as its bytes;
   * `undefined` for an image that ships none. The source reads the
   * file out of the image without running it; a file that is no valid
   * SVG image is the `refused` error carrying the source's own words,
   * and a file larger than `MAX_BYTES` the `refused` error in this
   * side's, of kind `icon`.
   */
  iconSvg(): Promise<Uint8Array | undefined> {
    return this.#icon("icon_svg");
  }

  /** The image's 512 by 512 PNG icon, its `/.diverge/icon-512.png`: as `iconSvg`. */
  icon512(): Promise<Uint8Array | undefined> {
    return this.#icon("icon_512");
  }

  /** The image's 64 by 64 PNG icon, its `/.diverge/icon-64.png`: as `iconSvg`. */
  icon64(): Promise<Uint8Array | undefined> {
    return this.#icon("icon_64");
  }

  /** One icon's channel, opened and read. */
  async #icon(ask: "icon_svg" | "icon_512" | "icon_64"): Promise<Uint8Array | undefined> {
    return await unary<Uint8Array | undefined, Refusal>(this.#handle, this.scope, channel_request.encode(ask), (payload) => {
      const answer = icon.decode(payload);
      if (answer === "missing") {
        return { item: undefined };
      }
      if (answer === "too_large") {
        return { refusal: { kind: "icon", error: `the icon is larger than ${MAX_BYTES} bytes` } };
      }
      if ("error" in answer) {
        return { refusal: answer.error };
      }
      return { item: answer.icon };
    });
  }

  /** End the scope. Nothing answers on the channel this opens; what answers is the scope's own finish, on `wait`. */
  async cancel(): Promise<void> {
    try {
      await this.#handle.sendChannelRequest(this.scope, channel_request.encode("cancel"));
    } catch (cause) {
      throw new OpenError("send", cause);
    }
  }

  /**
   * The scope's end: `finished` at its finish — the cancel answered, or
   * the source gone — or `closed` where the connection ended first.
   * Resolves once, and answers the same way again after.
   */
  wait(): Promise<End> {
    this.#end ??= this.#read();
    return this.#end;
  }

  async #read(): Promise<End> {
    for (;;) {
      const bytes = await this.#scope.responseReceiver.next();
      if (bytes === undefined) {
        return "closed";
      }
      let envelope;
      try {
        envelope = decodeServerFrame(bytes);
      } catch {
        return "closed";
      }
      if (envelope.kind === "response_finish") {
        return "finished";
      }
    }
  }
}
