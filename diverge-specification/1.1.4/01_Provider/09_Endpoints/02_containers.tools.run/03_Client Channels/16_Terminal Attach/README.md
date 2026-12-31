---
summary: 'Tag 17: the client names a terminal; the server sends its scrollback, then its output as it is read, then how its shell ended, and the channel response finish.'
---

The client opens this channel to read a held terminal's output. The
server sends the terminal's scrollback, then the output as the proxy
sends it, then how the shell ended, and the channel response finish.

- **One attach.** A terminal has at most one attach. A second attach
  replaces the first: the server sends nothing more on the first
  channel and sends its channel response finish.
- **Detaching.** The channel's [terminal-detach](../26_Terminal%20Detach/) ends the attach and nothing else. The terminal goes on, and its output goes to the scrollback
  again.
- **The pace.** While an attach is open, the server reads the proxy's
  output only as fast as the attach takes it.

- **The request.** [Request](01_Request/) states its form.
- **The response.** [Response](02_Response/) states the sequence.
- **The run ends.** When the run scope ends, the server kills the
  shell of every terminal it holds on it.
