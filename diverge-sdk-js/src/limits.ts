// How large what this package sends and reads may be.

/**
 * The most bytes one frame of content carries, anywhere in this
 * package — a container file read out or written in, a transfer's
 * chunk, a blob's piece, a database's bytes. Content larger than this
 * leaves as adjacent frames, and a receiver appends each to the one
 * before. A frame carrying more is not read by anyone: its content's
 * `decode` refuses it, and the stream it is on fails.
 */
export const CHUNK_SIZE = 64 * 1024;

/**
 * The most bytes one whole value takes, anywhere in this package: every
 * frame's body that is not content under `CHUNK_SIZE` — a JSON value,
 * a postcard one, a manifest — as it is written, less the tags and the
 * header before it. A value is never split, so one larger is not sent:
 * where a program may produce one, the frame has a `too_large` to say
 * so with. Nor is one read: see `wire/decode.ts`.
 */
export const MAX_VALUE_SIZE = 64 * 1024 * 1024;

/**
 * The most bytes one WebSocket message takes, which every socket this
 * package accepts is opened with. A backstop, above every frame there
 * is — the largest is a log's entry that holds two values — since a
 * message over it ends the whole connection.
 */
export const MAX_MESSAGE_SIZE = 160 * 1024 * 1024;
