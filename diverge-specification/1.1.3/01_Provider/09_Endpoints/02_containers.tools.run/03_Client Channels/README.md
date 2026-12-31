---
summary: 'The channels the client opens on the scope, by tag; the server serves each as its section states and answers a channel request it cannot decode by a channel response finish with nothing before it.'
files:
  frame: diverge-sdk-rs/src/provider/endpoints/containers/tools/run/client/channel_request/frame.rs
---

The client opens each of these channels on the scope, as [Channels](../../../03_Frames/04_Channels/) provides. The payload of the channel request begins with one tag byte designating the channel; the remainder is the channel's request. The server serves each as its section states, and answers a channel request that does not decode by a channel response finish that no channel response precedes.

Each of the five MCP channels names the caller whose MCP session it
belongs to. The proxy holds one MCP session to the container's server
per caller, opened on the protocol version that the
[tools.begin channels](../../../08_Container%20Proxy%20Endpoints/02_tools.begin/03_Client%20Channels/)
state: `2026-07-28` first, on which every exchange carries the caller
under `_meta`, or else `2025-11-25`, by an `initialize` that carries
the caller under `_meta`. It sends each exchange on its caller's
session, and a notifications channel carries what the server sends to
its own session alone. The mcp-close-session channel names a caller,
and the proxy removes and closes that caller's MCP session.

| Tag | Channel |
|-----|---------|
| `0` | [cancel](01_Cancel/) |
| `1` | [filetree](02_Filetree/) |
| `2` | [read](03_Read/) |
| `3` | [write](04_Write/) |
| `4` | [transfer](05_Transfer/) |
| `5` | [postgres](06_Postgres/) |
| `6` | unused |
| `7` | [civilization](07_Civilization/) |
| `8` | [mcp-list-tools](08_MCP%20list%20tools/) |
| `9` | [mcp-list-resources](09_MCP%20list%20resources/) |
| `10` | [mcp-call-tool](10_MCP%20call%20tool/) |
| `11` | [mcp-read-resource](11_MCP%20read%20resource/) |
| `12` | [mcp-notifications](12_MCP%20notifications/) |
| `13` | unused |
| `14` | unused |
| `15` | [exec](14_Exec/) |
| `16` | [terminal-open](15_Terminal%20Open/) |
| `17` | [terminal-attach](16_Terminal%20Attach/) |
| `18` | [terminal-stdin](17_Terminal%20Stdin/) |
| `19` | [terminal-resize](18_Terminal%20Resize/) |
| `20` | [terminal-close](19_Terminal%20Close/) |
| `21` | [frontend](20_Frontend/) |
| `22` | [mcp-close-session](21_MCP%20close%20session/) |
| `23` | [api](22_Api/) |
| `24` | [filetree-cancel](23_Filetree%20Cancel/) |
| `25` | [read-cancel](24_Read%20Cancel/) |
| `26` | [exec-cancel](25_Exec%20Cancel/) |
| `27` | [terminal-detach](26_Terminal%20Detach/) |
| `28` | [frontend-cancel](27_Frontend%20Cancel/) |
| `29` | [api-cancel](28_Api%20Cancel/) |
| `30` | [mcp-notifications-cancel](29_Mcp%20Notifications%20Cancel/) |
| `31` | [write-cancel](30_Write%20Cancel/) |
| `32` | [transfer-cancel](31_Transfer%20Cancel/) |
| `33` | [memory-usage](32_Memory%20Usage/) |
| `34` | [disk-usage](33_Disk%20Usage/) |
| `35` | [authorizer](34_Authorizer/) |

The channel request is defined by `diverge-sdk-rs/src/provider/endpoints/containers/tools/run/client/channel_request/frame.rs`:

```rust
{{ frame }}
```
