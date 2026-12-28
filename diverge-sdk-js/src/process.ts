// How a Diverge program spawns another, so that nobody sees a window.
//
// The civilization, the provider and the Postgres supervisor are services:
// started detached from any console, running until they are stopped,
// showing nothing. Every program one of them runs is a console
// program, and on Windows a console program spawned by a process with
// no console is given a fresh one of its own: a window, flashed at
// whoever is logged in, for every invocation. `noWindow` is the one
// rule that stops it, applied at every spawn site, so that a reader
// auditing for the flash looks for one name.
//
// On Linux and macOS a process has no window to be given, and the
// rule does nothing. It is gated inside, not at its call sites: a
// spawn site is written once, the same on every host.
//
// Node only: exported from `@diverge/sdk/node`.

/**
 * `options` — the options of `child_process.spawn`, `execFile` or any
 * of their kin — set to spawn the child with no console window of its
 * own, and answered back. On Windows `windowsHide: true` has libuv
 * create the child with `CREATE_NO_WINDOW`, the flag the Rust sets,
 * and hide any window it shows; it does not detach the child from the
 * parent, and does not change its standard streams, which stay as the
 * options set them. Elsewhere Node ignores it, and so it does nothing.
 */
export function noWindow<T extends { windowsHide?: boolean | undefined }>(options: T): T & { windowsHide: true } {
  return Object.assign(options, { windowsHide: true as const });
}
