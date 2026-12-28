---
summary: 'The channels the client opens on the scope, by tag; the server serves each as its section states and answers a channel request it cannot decode by a channel response finish with nothing before it.'
files:
  frame: diverge-sdk-rs/src/provider/endpoints/containers/agents/run/client/channel_request/frame.rs
---

The client opens each of these channels on the scope, as [Channels](../../../03_Frames/04_Channels/) provides. The payload of the channel request begins with one tag byte designating the channel; the remainder is the channel's request. The server serves each as its section states, and answers a channel request that does not decode by a channel response finish that no channel response precedes.

| Tag | Channel |
|-----|---------|
| `0` | [cancel](01_Cancel/) |
| `1` | [filetree](02_Filetree/) |
| `2` | [read](03_Read/) |
| `3` | [write](04_Write/) |
| `4` | [transfer](05_Transfer/) |
| `5` | [postgres](06_Postgres/) |
| `6` | unused |
| `7` | [enqueue](07_Enqueue/) |
| `8` | unused |
| `9` | [fuse-mount](08_FUSE%20Mount/) |
| `10` | unused |
| `11` | [exec](09_Exec/) |
| `12` | [terminal-open](10_Terminal%20Open/) |
| `13` | [terminal-attach](11_Terminal%20Attach/) |
| `14` | [terminal-stdin](12_Terminal%20Stdin/) |
| `15` | [terminal-resize](13_Terminal%20Resize/) |
| `16` | [terminal-close](14_Terminal%20Close/) |
| `17` | unused |
| `18` | [civilization](15_Civilization/) |
| `19` | [filetree-cancel](16_Filetree%20Cancel/) |
| `20` | [read-cancel](17_Read%20Cancel/) |
| `21` | [exec-cancel](18_Exec%20Cancel/) |
| `22` | [terminal-detach](19_Terminal%20Detach/) |
| `23` | [write-cancel](20_Write%20Cancel/) |
| `24` | [transfer-cancel](21_Transfer%20Cancel/) |
| `25` | [memory-usage](22_Memory%20Usage/) |
| `26` | [disk-usage](23_Disk%20Usage/) |

The channel request is defined by `diverge-sdk-rs/src/provider/endpoints/containers/agents/run/client/channel_request/frame.rs`:

```rust
{{ frame }}
```
