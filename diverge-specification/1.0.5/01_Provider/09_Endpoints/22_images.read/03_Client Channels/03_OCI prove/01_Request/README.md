---
summary: 'The payload of the channel request the client sends: the tag byte 2 and the prove ask.'
files:
  frame: diverge-sdk-rs/src/provider/endpoints/images/read/client/channel_request/frame.rs
  request: diverge-sdk-rs/src/shared/containers/oci/prove/request/request.rs
---

```text
[2][request JSON …]
```

- **The ask.** The `prove` ask that
  [Possession](../../../../../10_Shared/01_Possession/#the-ask) defines:
  `{"platform":"<algorithm>:<hex>","nonce":"<64 hex>"}`, with
  `platform` absent where no platform is named. The ask names no
  image: the image is the image of the scope.
- **`platform`.** Absent, or the digest of one manifest that the image
  index the request of the scope names lists, of the form
  `<algorithm>:<hex>`, with the meaning the `platform` of the
  [`prove` ask](../../../../../10_Shared/01_Possession/#the-ask) has.
- **`nonce`.** The nonce, a JSON string of exactly 64 hexadecimal
  characters, as the [`prove` ask](../../../../../10_Shared/01_Possession/#the-ask)
  states.
- **Malformed.** A channel request whose payload does not decode as
  stated, among them one whose `nonce` is not exactly 64 hexadecimal
  characters, is answered by a channel response finish that no channel
  response precedes.

The channel request is defined by `diverge-sdk-rs/src/provider/endpoints/images/read/client/channel_request/frame.rs`:

```rust
{{ frame }}
```

and by `diverge-sdk-rs/src/shared/containers/oci/prove/request/request.rs`:

```rust
{{ request }}
```
