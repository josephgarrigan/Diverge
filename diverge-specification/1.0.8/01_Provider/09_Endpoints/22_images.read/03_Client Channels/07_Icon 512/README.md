---
summary: 'Tag 6: the client asks for the 512 by 512 PNG icon of the image of the scope, the file /.diverge/icon-512.png; the server reads the file out of the image without running it, checks that it is a valid icon, and answers with exactly one channel response, the file’s bytes, the word that the image ships no such icon, an error, or the word that the file is larger than 1048576 bytes, and the channel response finish.'
---

The client opens this channel to read the 512 by 512 PNG icon of the image
of the scope: the file `/.diverge/icon-512.png` of the image, as
[Icon](../../../../10_Shared/03_Icon/) defines.

- **The request.** The tag byte `6` and nothing more.
  [Request](01_Request/) states its
  form.
- **The response.** Exactly one channel response — the file's bytes,
  the word that the image ships no such icon, an error, or the word
  that the file is too large — and the channel response finish.
  [Response](02_Response/) states
  the sequence.
- **Nothing runs.** The server reads the file from the filesystem of
  the image. The server starts no container of the image, runs no
  program of it, and injects no proxy into it.
- **Only that file.** The server reads the file `/.diverge/icon-512.png`
  and no other. The request carries no name, and the server reads no
  document to find the file.
- **The limit.** The server measures the file before it reads it. The
  server reads no byte of a file longer than `1048576` bytes, as
  [Icon](../../../../10_Shared/03_Icon/#the-size) states.
- **Checked.** The server sends the file's bytes only where the file
  is a valid PNG icon of side `512`, as [Icon](../../../../10_Shared/03_Icon/#a-valid-png-icon) states. Otherwise the server sends an error whose `kind` is
  `icon`, and no byte of the file.
- **The image.** The server reads the file from the image as the
  scope holds it, as
  [info](../05_Info/) states for the
  document.
- **Asked any number of times.** A client may open this channel more
  than once on one scope. The server answers each on its own channel.
