# Edge cases: provider, container proxy, wire, civilization links, CLI

Read from the source on branch `1-1-13-bug-fixes`. Nothing here was run: every "bug" is an inference from
code, and each has live steps that decide it.

Path short forms: `PX` = `diverge-container-proxy/src`, `PR` = `diverge-provider/src`, `EP` =
`PR/protocol/endpoints`, `IM` = `PR/host/image_manager`, `CD` = `PR/host/container_deployer`, `CV` =
`diverge-civilization/src`, `SDK` = `diverge-sdk-rs/src`, `CLI` = `diverge-cli/src`, `SK` = `diverge-skills`.

Body short forms: `<T>` a tool reference, `<A>` an agent reference, `<P>` a provider identity, `<B>` the ID of
A's record of civilization B. `run X` is `diverge run X`. A path in a body is a list of components:
`/tmp/f` is `["tmp","f"]`. A 64 KiB piece is 65536 bytes, a value is at most 67108864 bytes
(`SDK/lib.rs:93,101`). Confirm member names with `request-schema` first.

---

# Suspected bugs

Most serious first. Confidence is that the code does what is said, not that anybody will be hurt by it.

## B1. An upload can answer `written` when its last bytes were not written

- **Trace.** `PX/serve/write.rs:93` `file.write_all(body)`, then on the finish `drop(file)` at `:118`, then the
  rename at `:131` and `Written`. There is no `flush()`. `tokio::fs::File` hands a write to a blocking thread
  and returns; that write's error is reported by the *next* operation on the file. After the last piece there is
  no next operation. The comment (`:48-55`) excuses the missing fsync, which is another thing.
- **Consequence.** (a) The last piece's `ENOSPC` or `EIO` is lost. For a file of one piece (up to 64 KiB) that is
  the only piece. The good file at the destination is replaced by a short one and the answer is success.
  (b) With no error at all, the rename and the answer can come before the bytes, so a read right after may be
  short. Transfers between containers write through the same code.
- **Live steps.** Tool with a small `disk`. Exec `dd if=/dev/zero of=/fill bs=4k` until it fails. Upload a
  60 KiB file over an existing good file. Expected an error and the old file intact; suspected success and a
  0-byte or short file. For (b): 500 times, upload a random 60 KiB file and at once exec `sha256sum`.
- **Confidence.** High for the lost error. Medium that (b) is seen without load.

## B2. A program that accepts `/register` and never answers leaks its container and its caps

- **Trace.** `PX/program/register.rs:28-35` sends with no deadline. `EP/containers/run/setup.rs` `prepare()`
  awaits the deploy, the proxy's dial and `R::begin` in a row, none raced with `scope.over()` (the first race is
  `EP/containers/run/serve/serve.rs:55`, after the begin). On a lost connection `PR/protocol/handle.rs:295` waits
  for every scope with `join_next()`, so that handler, its container, its memory and its disk stay until the
  provider stops.
- **Consequence.** Deleting the agent, cancelling or disabling the provider frees nothing. Each retry takes caps
  again until every deploy is refused with kind `memory` or `disk`.
- **Live steps.** Probe that sleeps for ever in `/register`. Start it, note `capacity.container_memory`, then
  cancel the caller, then disable the provider, then kill the civilization. After each, look for the container on
  the host and at the capacity. Only a provider stop is expected to clear it.
- **Confidence.** High.

## B3. A dial that hangs in the handshake blocks the pool, and editing the address does not free it

- **Trace.** `CV/pool/pool.rs:463` counts an open in `opening` until it ends (`:518`). `CV/pool/choose.rs:257`
  counts `opening` as had, so with `min` 1 nothing else is dialled. The opener has no deadline by design
  (`CV/civilizations/reach.rs:137` rule 3, `CV/providers/dial.rs:32` rule 2). `Remote::readdress`
  (`reach.rs:103`) retires only connections that joined, never the open under way.
- **Consequence.** A record whose address accepts TCP and never speaks holds the slot. After
  `civilizations edit` to the right address `connections` stays 0 until a relayed request opens one of its own;
  with `connections max` 1 (`pool.rs:357,378`) even that waits for ever. TCP keepalive does not help: that peer
  answers it. The skill says an edit changes where the next connection is dialled, and here there is no next.
  For a provider, only disable and enable cures it.
- **Live steps.** `nc -lk 15555`. `run civilizations add` with address `127.0.0.1:15555`. Wait 10 s. `edit` to
  B's true address. Watch `run civilizations get` for 60 s. Repeat with `connections max` 1 and
  `run info '{"relay":["<B>"]}' --timeout 30`.
- **Confidence.** High on the code. The skill does state "nothing is timed"; the failed cure by edit is the bug.

## B4. Reading a FIFO hangs, cannot be cancelled, and leaks a thread each time

- **Trace.** `PX/filesystem/tree/walk.rs:67` reports everything that is not a directory or a symlink as a
  `File`: FIFOs, sockets, devices. `PX/serve/read.rs:39` awaits `File::open` before the regular-file check at
  `:46` and outside the race with `scope.over()` at `:57`. Opening a FIFO to read blocks for a writer.
- **Consequence.** The download hangs. A cancel does not free the scope in the proxy. One blocking thread leaks
  for each try; at tokio's 512 every file operation in the container stops. One FIFO in a directory hangs the
  download or transfer of the directory.
- **Live steps.** Exec `mkfifo /tmp/d/f`. Download `/tmp/d/f` with `--timeout 5`, then `/tmp/d`. In a loop of
  520, then try a normal download and a filetree.
- **Confidence.** High. The thread count is medium.

## B5. A terminal with a background writer never ends; background jobs outlive the terminal

- **Trace.** `PX/serve/terminal.rs:117-130`: when the shell exits, `killpg(group)` kills the shell's own group,
  then a loop reads the master for as long as there is anything. An interactive shell gives each job a group of
  its own, so jobs survive. The comment "a job left holding it is gone with the group" is not so.
- **Consequence.** `yes &` then `exit` never sends `Exited`. `sleep 5000 &` (or `nohup`) survives a close and a
  cancel (`:179 stop` has the same kill).
- **Live steps.** Terminal, `yes &`, `exit`: the command must end with code 0. Then terminal, `sleep 5000 &`,
  close; exec `ps`.
- **Confidence.** Medium-high. The hangup of the session leader kills some jobs, `SIGHUP` ignored ones not.

## B6. `diverge run … --timeout` does not end while stdin is open

- **Trace.** `CLI/run/mod.rs` `run()` returns `Error::Timeout`; `CLI/main.rs:33-38` then drops the runtime,
  which waits for blocking tasks. `tools frontend`, `tools api` and the terminals keep a read of the process's
  stdin blocked. `CLI/run/emit.rs` `exit()` says exactly this and leaves by `process::exit` for that reason, but
  the timeout does not pass there, and neither does the error path `ended?` in `CLI/run/shape/frontend.rs:94` and
  `CLI/run/shape/terminal.rs:98`.
- **Live steps.** `sleep 600 | diverge run tools api '<stalling request>' --timeout 3`. Expected exit 1 after 3 s
  with the timeout line. Suspected: the command stays until `sleep` ends. Same with the civilization killed in
  the middle of the request.
- **Confidence.** High.

## B7. A download of a directory with many files fails with "too many open files"

- **Trace.** `CLI/run/shape/download.rs:78,100-107` keeps every file's handle open in a map until the stream
  ends. A usual soft limit is 1024.
- **Live steps.** `ulimit -n 1024`; exec a loop that makes 2000 small files; `run tools download … --path out`.
- **Confidence.** High. (The same loop finds its record by a linear search for each chunk: slow at 50,000 files.)

## B8. Any download or transfer needs the container's whole tree

- **Trace.** `CV/containers/files.rs:23` `entry_at` takes the snapshot of the whole filesystem for one path.
  `PX/serve/tree.rs:67-75` answers `TooLarge` for a snapshot over 64 MiB. Each call also walks and watches the
  whole filesystem.
- **Consequence.** In a container of several hundred thousand files (a `node_modules`, a conda image) no file can
  be downloaded, however small. Exclusions of the tree are exclusions of download: what `Ignore` leaves out is
  `not_found` though `exec cat` reads it.
- **Live steps.** Exec that makes 700,000 empty files with 60-character names; download `/etc/hostname`. Also
  time a 1-byte download in a fresh container and in this one.
- **Confidence.** High on the code; the file count that reaches 64 MiB is an estimate.

## B9. The Store's capacity can be passed by two pushes at once

- **Trace.** `IM/store.rs:484` `make_room` compares what is used *now* and reserves nothing. The caller then
  fetches (`IM/push.rs:159,176`), so two pushes each see the same room. `IM/merge.rs:91` is alike.
- **Live steps.** Capacity 1 GiB, two different images of 700 MiB pushed at once. Expected one
  `insufficient_capacity`. Then `provider images capacity_used`.
- **Confidence.** High.

## B10. `memory` 0 or `disk` 0 is an unlimited container that takes nothing from the caps

- **Trace.** The document allows "from 0" (`SDK/shared/containers/info/document.rs` rule 5). `CD/deploy.rs:185-203`
  passes `--memory 0 --memory-swap 0 --storage-opt size=0`; podman reads 0 as no limit. `PR/host/limit.rs`
  `take(0)` takes no permit.
- **Live steps.** Image with `memory: 0`, `disk: 0`; exec `cat /sys/fs/cgroup/memory.max`, and write more than the
  provider's `container_overlay_disk`.
- **Confidence.** High for memory. Medium for disk: `size=0` may be refused instead.

## B11. A held terminal's master leaks into every process started beside it

- **Trace.** `PX/serve/terminal.rs:188-194` uses `libc::openpty`, which sets no close-on-exec; both descriptors
  are inheritable, and execs and other terminals spawn from the same process.
- **Consequence.** An exec run while a terminal is open can read what the terminal's user should have seen, and
  holds the pty open after the terminal is closed.
- **Live steps.** Open a terminal; exec `ls -l /proc/self/fd` and look for `/dev/ptmx`; exec `head -c 20 <&N`.
- **Confidence.** High.

## B12. Terminal input is not served while output waits for a slow reader

- **Trace.** `CV/serve/files/terminal.rs:60-72` is one loop: while `reply::reply` waits for room, no channel
  request is taken. Rule 3 (`:25`) says input is served beside the output. `CV/serve/files/door.rs:166-172` was
  split into two directions for exactly this.
- **Consequence.** Ctrl-C does not reach `yes` while the client reads slowly. A client that waits for the end of
  its stdin channel before it reads output deadlocks.
- **Live steps.** SDK client: open a terminal, run `yes`, stop reading, send `0x03`, then see whether the channel
  finishes with nothing read. From the CLI: `diverge run tools terminal … | (sleep 30; cat)`.
- **Confidence.** Medium-high.

## B13. One silent provider stops every exposure sync

- **Trace.** `CV/exposures/sync.rs:58` holds `syncing` through every ask, and the asks (`expose url`,
  `expose run`) have no deadline.
- **Consequence.** While one provider's process is stopped but its socket lives, no tool on any other provider is
  exposed or taken down, and whatever awaits a sync waits too.
- **Live steps.** Two exposing providers; `kill -STOP` one; create an exposed tool on the other with `provider`
  named; watch its `expose` URL; then `kill -CONT`.
- **Confidence.** Medium.

## B14. A publish longer than the registry's token life fails in the middle

- **Trace.** `IM/../registry_client/writer.rs:62-84` gets one Bearer token at the start; `send` (`:178`) puts the
  same one on every request and renews nothing on a 401.
- **Live steps.** Publish to a registry whose token service gives 60-second tokens, an image that takes longer.
  Suspected `registry_unauthorized` after several `uploaded` lines.
- **Confidence.** High on the code; depends on the registry.

## B15. After a cancelled push from a registry the image can be in the Store and the lists not told

- **Trace.** `IM/push.rs:94` and `IM/publish.rs:86` run on detached tasks; `EP/images/push/handle.rs:72` leaves
  on `scope.over()`, and only that handler says `changes.changed` (`:85`). The civilization states "the provider
  stops pulling and keeps nothing" (`CV/serve/images/bring.rs:264-267`). The skill says only that a push cannot
  be cancelled.
- **Live steps.** Push a large image from a registry with `run images list --watch` open; kill the connection of
  civilization to provider half way (or stop the civilization). When the provider is done, start again and
  compare `images list` with `capacity_used`; without a restart of the connection the list lacks the image.
- **Confidence.** High that the task goes on. Medium for the missed list line.

## B16. The CLI takes a body with more after it

- **Trace.** `CLI/run/body.rs` `json()` deserializes and never calls `end()`. `{"id":"a"} {"id":"b"}` or
  `{} garbage` is read as the first value. A mistaken quote drops members in silence.
- **Live steps.** `run agents list '{"count":1} trailing'`: expected exit 1, "the body is not what the request
  takes".
- **Confidence.** High.

## B17. Long file names cannot be uploaded

- **Trace.** `PX/serve/write.rs:160` names the temporary `.<name>.diverge-write-<n>`: over 255 bytes for a name of
  about 238 or more. The error is kind `create`, `ENAMETOOLONG`.
- **Related.** Parents made for an upload that fails stay (rule 2 makes them first), and a watcher of the filetree
  sees the temporary.
- **Confidence.** High. Small.

## B18. An aborted run or superseded generation can leave things behind

- **Trace.** `IM/serve.rs:402` a registry-served image leaves its attempt only in `close()`, so a handler that is
  aborted keeps its blobs pinned until the provider restarts. In `CD/deploy.rs:82,117` an image is counted as
  starting before the container has an owner to end it.
- **Live steps.** Civilization killed with -9 twenty times in the middle of deploys and `images read`s, provider
  left up. Then no containers with the provider's label, the capacity full again, and an unused image deletable.
- **Confidence.** Medium.

## B19. Smaller ones

| | What | Where | Confidence |
|---|---|---|---|
| a | A blob longer than its descriptor is written whole to disk before it is refused, so a lying source can fill the disk | `IM/fetch.rs:262-278`, `IM/store.rs:283` | High; needs a lying source |
| b | Relay re-writes the JSON through a `Value`: integers beyond u64 become floats, duplicate keys merge, so a request may differ from the direct one | `CV/serve/relay/peel.rs:15-17` | Medium |
| c | The CLI joins components sent by the civilization onto a local path unchecked, both for download and upload: a hostile remote, reached by relay, could name `..` | `CLI/run/shape/download.rs:137`, `upload.rs:54` | High on the code; needs a hostile civilization |
| d | A file whose name is not UTF-8 is listed lossily and cannot be downloaded; a directory holding one fails half way | `PX/filesystem/tree/walk.rs:47` | High |
| e | Two pieces of stdin sent without waiting may be swapped: each is a task of its own | `CV/serve/files/terminal.rs` (`serving.push`) | Low-medium; the CLI waits |
| f | A search for a digest nobody has, among civilizations that all record each other, has only the `ignore` list against loops and grows steeply | `CV/containers/images/locate.rs:136-164` | Low |
| g | The proxy holds a lock while it sends `ACTIVE`/`INACTIVE`, so a tool's traffic can stop behind a stalled run scope | `PX/tool/activity.rs:25-40` | Low |
| h | `podman cp` of a `/.diverge/DIVERGE.md` that is a symlink may be followed on the host | `CD/info.rs:36-46` | Low; test P22 |

---

# Tests

Priority: 1 must, 2 should, 3 nice. "Capacity" is `run providers get` → `capacity`, polled every 10 s
(`CV/providers/capacity.rs:16`), so wait 11 s before reading it.

## Images

| Id | Do | Expect (rule) | Pri |
|---|---|---|---|
| P1 | `run images push` of a two-platform image from a listed registry, `source:"civilization"`; the same again | `added` lines, `pushed`; then `exists` and nothing moved (`IM/push.rs:41-74`) | 1 |
| P2 | Push only `linux/amd64`, then only `linux/arm64`; `images get` after each | `platforms` grows, digest the same, `manifest_platforms` constant (`SK/diverge-images`, Pushing) | 2 |
| P3 | Push naming a platform the image lacks; with `platforms: []`; with one named twice; with `Linux/AMD64` | first `platform_not_found`, nothing added; the others fail to parse, exit 1 (`SDK/shared/platform.rs` `some`) | 2 |
| P4 | Push a digest `sha256:zz`, one nobody has, and one of the right form with a wrong last character | `malformed` for the first, `unavailable` for the others, all in bounded time (`IM/push.rs:41`) | 1 |
| P5 | Provider X holds amd64, civilization B holds arm64; on A push both to provider Y | two `added` groups, then `pushed` with both (`CV/serve/images/bring.rs:130-139`) | 2 |
| P6 | As P5 with B stopped | `unavailable`, nothing added on Y (`bring.rs:126`) | 2 |
| P7 | Capacity a little under the image: push. Then capacity enough for one of two images: push both at once | `insufficient_capacity`, `capacity_used` as before; then exactly one lands (B9) | 1 |
| P8 | Deploy an image A must supply (in A's Store on X, run on Y; no references) | runs; source `client`; the nonce proof passes (`CD/deploy.rs:93`, `CD/mod.rs:79`) | 1 |
| P9 | As P8, remove X's Store blob file for one layer on the host first | the start fails with a clear error (`unavailable` or `proof_failed`), caps return, no container left | 2 |
| P10 | `image_cache_disk` that fits two of three images. Run A, B, C in turn, each stopped. Then A | the oldest unused is trimmed, never one in use nor one labelled `diverge.network/keep`; A is pulled again (`CD/images.rs:34,61-70`) | 1 |
| P11 | `image_cache_disk` smaller than the one image that runs | error kind `image_cache`, caps back (`CD/error.rs:206`) | 2 |
| P12 | Delete an image while its container runs; delete the other platform; stop; delete again | `in_use`; `deleted`; `deleted`; the shared layers of other images still there (`SK/diverge-images`, Deleting) | 1 |
| P13 | Two civilizations push one digest to one provider; one deletes it; the other runs it | the other's is untouched (`IM/store.rs:86,106`) | 2 |
| P14 | `run images list --watch` through push, publish, delete, provider stop and start | `added`, `changed`, `removed`; no doubles, nothing lost across the reconnect (`EP/images/list/handle.rs:27-48`) | 1 |
| P15 | `images merge` of two single-platform images; again; then with overlapping platforms | `merged created:true`; same digest `created:false`; `platform_repeated` (`IM/merge.rs:35-94`) | 2 |
| P16 | `images publish` with two tags to a scratch registry; then wrong password, a read-only credential, tag `-bad`, an unlisted registry | `published`; then `registry_unauthorized`, `denied`, `malformed`, `registry_unlisted` or `no_provider`; the password in no log (`IM/publish.rs:40-66`) | 2 |
| P17 | `images read --prove-nonce` with 64 zeros, twice, and with another nonce; `--manifest` and `--blob` of a digest the image does not reach | equal proofs, another proof, `not_held` (`CLI/run/images/read.rs`) | 2 |
| P18 | `images read --blob` of a layer over 100 MiB; compare its sha256 | equal; memory of civilization and provider flat | 2 |
| P19 | Images with DIVERGE.md: missing; no fence; CRLF fence; unknown member; `type` wrong; agent with neither `chat` nor `structured_decisions`; negative memory. `images read --info` and template create for each | a precise error that names the fault for each, no hang (`SDK/shared/containers/info/document.rs` rules 1-8) | 1 |
| P20 | DIVERGE.md of exactly 1048576 bytes, and of one more; icon the same | the first read; the second refused or `too_large` (`SDK/shared/containers/info/limit.rs:23`) | 2 |
| P21 | Images whose entrypoint: does not exist; exits at once with 1; exits 0; listens only after 10 s; listens on another port | each start fails with kind `run`, `proxy` or `program` and leaves no container. Record whether the slow one is refused at once: nothing in the proxy retries (`PX/program/register.rs:28-39`) | 1 |
| P22 | Image where `/.diverge/DIVERGE.md` is a symlink to `/etc/hostname`, and one where it is a directory | never the host's file; missing or an error (`CD/info.rs:36-46`) | 2 |
| P23 | Image for a platform the provider cannot run | refused before a deploy, saying so (`CV/containers/provider.rs`) | 2 |

## Containers, caps, provider life

| Id | Do | Expect (rule) | Pri |
|---|---|---|---|
| P24 | Probe allocates past `memory` | OOM kill, `undeployed` with a reason, caps back, next use deploys again | 1 |
| P25 | Fill the disk to `disk` with exec, then: upload, agent run, `disk-usage`, delete the file, upload | writes fail with an error and nothing hangs; usage at the cap; then works. Other containers unaffected | 1 |
| P26 | B1: upload 60 KiB onto a full disk over an existing file; transfer the same | an error, the old file whole | 1 |
| P27 | Containers whose sum is exactly `memory`; one more; stop one; the one more again | runs; refused kind `memory`; runs (`CD/deploy.rs:40-43`) | 1 |
| P28 | As P27 for disk; and memory one byte over the room | kind `disk`; takes count in 4096-byte units, rounded up (`PR/host/limit.rs`) | 2 |
| P29 | 20 starts at once where 5 fit | exactly 5 run; when they stop the capacity is the first figure to the byte | 1 |
| P30 | `memory: 0` and `disk: 0` (B10) | limited, or refused; not unlimited | 1 |
| P31 | B2: `/register` that hangs; cancel, disable, kill the civilization | the container goes and caps return within seconds each time | 1 |
| P32 | `/register` answers 500 with a 64 MiB body; with a body one byte over | the image's own words in the error; then too large; no container (`PX/program/upstream.rs:42-54`) | 2 |
| P33 | `diverge provider stop` with 5 containers, a push, a download and an open terminal | ends within seconds, no labelled container left, the lock free; each stream ends with an error (`PR/host/serve/run.rs:50-60,103-108`) | 1 |
| P34 | `kill -9` the provider with containers up; start again | orphans removed before it serves, `tmp/` of the Store empty, capacities full, runs `undeployed` with `provider_lost`, eager agents up again (`CD/container_deployer.rs:121-125`, `IM/store.rs:94`) | 1 |
| P35 | Second provider on the same root; on another root and the same port; `expose` port equal to `port` | refused naming the process id; a bind error and exit non-zero; refused (`run.rs:69-74`) | 2 |
| P36 | Two providers on one host with two roots, one stops | only its own containers go: the label holds its folder (`CD/container_deployer.rs:114`) | 2 |
| P37 | Kill one container on the host by hand | `undeployed`, caps back, next use deploys | 2 |
| P38 | `POST /stop` from the host's outside address, and from loopback | 403; 204 (`PR/host/serve/stop_route.rs:35-38`), the same on the civilization | 2 |

## Provider records

| Id | Do | Expect (rule) | Pri |
|---|---|---|---|
| P39 | `providers add` outgoing to a dead port; watch `status.reason`; start the provider there | `disconnected` with why; dialled about every 5 s; `connected` without help (`CV/pool/mod.rs:96`) | 1 |
| P40 | Address of a live provider with another identity; provider without our identity in `incoming` | never `connected`, the reason says which; the provider's log shows the refusal | 1 |
| P41 | A provider of another version | `different_version` with info, one connection held, nothing deployed there; when replaced by 1.1.3 it becomes `connected` alone (`CV/providers/dial.rs:41`) | 1 |
| P42 | `disable` with a run, a terminal and a watch on it; `enable` | runs end `provider_disabled`; streams end; after `enable` next use works (`CV/serve/providers/disable.rs:29`) | 1 |
| P43 | `delete` when enabled; when disabled but named by a template's `expose`; then without | `enabled`; `in_use`; `deleted` | 2 |
| P44 | Incoming provider with `ips` that admit it; `edit` to ips that do not; to `null` | connected; that connection closed and runs `provider_edited`; connected again (`CV/serve/providers/edit.rs:42`) | 1 |
| P45 | `edit` with `ips` on an outgoing record; with `address`; an incoming record's provider that is also `outgoing` | an error and nothing changed; a parse error; an outgoing record's provider that dials in is refused | 2 |
| P46 | Drop packets between civilization and provider (firewall, no reset) for 3 minutes in the middle of a run; restore | the connection ends by keepalive (60 s idle, then every 15 s: `CV/providers/keepalive.rs:35-38`), run `provider_lost`, the provider sweeps the container, both reconnect | 1 |
| P47 | `kill -STOP` the provider 30 s, then `-CONT` | nothing lost; streams go on | 2 |
| P48 | Kill the civilization with -9 with 5 runs up, provider left alone; start it | the old containers are gone, no doubles, stale generation refused (`PR/protocol/generations.rs:18-34`) | 1 |
| P49 | Repeat P48 twenty times in the middle of deploys and reads (B18) | no containers left, capacity whole, the images deletable | 1 |

## Files, exec, terminal, usage

| Id | Do | Expect (rule) | Pri |
|---|---|---|---|
| P50 | Upload then download, compare sha256: 0, 1, 65535, 65536, 65537 bytes, 200 MiB | equal; the empty file exists (`PX/serve/read.rs:23`, one empty piece) | 1 |
| P51 | Names: a space, a newline, `'`, `"`, unicode, a leading `-`, 200 and 250 characters, `a\b` | round trips on Linux; 250 is B17 | 1 |
| P52 | Paths with `..`, `.`, `""`, `a/b` inside one component, `[]` for a file | refused, nothing written (`PX/paths.rs`, `CV/content/paths.rs`) | 1 |
| P53 | Upload onto a symlink; onto a file of mode 0755; onto a directory | the link is replaced, its target untouched; the mode kept; an error of kind `finish` and the directory whole (`PX/serve/write.rs:48-55`) | 2 |
| P54 | Download a symlink, a missing path, an empty directory, a directory with a FIFO (B4) | `not_found`; `not_found`; ends with no files; does not hang | 1 |
| P55 | Download a directory of 2000 files with `ulimit -n 1024` (B7) | every file | 1 |
| P56 | 700,000 files, then download `/etc/hostname`, `filetree` (B8) | the file; the tree says it is too large and the container lives on | 2 |
| P57 | Kill the CLI half way through a 1 GiB upload over an existing file; a 1 GiB transfer | the old file whole, no `.diverge-write-` left, no wedge (`write.rs:56`, `CV/transfers/copy.rs:17`) | 1 |
| P58 | Transfer a directory: within one provider; between two providers; to itself; to an agent that does not exist | equal both ways; no damage; `no_destination` | 1 |
| P59 | Two uploads to one path at once | one of the two, whole | 2 |
| P60 | `filetree --watch`; create, change, rename, delete, and 20,000 creates at once | each change once, and the last state equal to a fresh snapshot | 2 |
| P61 | Exec: `exit 3`; `kill -9 $$`; stdout and stderr mixed, with and without `--raw`; argv `[]`; `["nope"]`; a wrong cwd; env set | 3; 137; streams apart; error kinds `argv`, `spawn`, `cwd` (`PX/serve/exec.rs:22-41`, `CLI/run/shape/exec.rs`) | 1 |
| P62 | Exec `yes` into a reader that stops for 60 s; meanwhile another exec, a download and a message to the same container | the others go on; `yes` waits on its pipe; memory flat (`exec.rs:31`, `SDK/wire/credit.rs`) | 1 |
| P63 | Kill the client of `sleep 1000`; of `sh -c 'sleep 1000 & wait'`; of `setsid sleep 1000` | first two gone within a second; the detached one lives | 1 |
| P64 | Exec `sh -c 'setsid sleep 60 & exit 0'` with stdout kept | documented to read the pipes to their end (rule 4): the answer comes only after 60 s. Record it | 3 |
| P65 | Exec that prints 1 GiB; count the bytes | exact | 2 |
| P66 | Terminal: `stty size` before and after a resize; exit 5; `kill -9 $$`; stdin at its end; an image with no shell | sizes right; 5; 137; ends; kind `shell` (`PX/serve/terminal.rs:32-46`) | 1 |
| P67 | B5: `yes &` and `exit`; `sleep 5000 &` and close | the command ends; nothing left in `ps` | 1 |
| P68 | B12: `yes` with the reader stopped, then Ctrl-C | the interrupt lands with nothing read | 2 |
| P69 | B11: exec `ls -l /proc/self/fd` beside an open terminal | no `/dev/ptmx` | 2 |
| P70 | `memory-usage` and `disk-usage` before and after 100 MiB allocated and written; with each switched off; on a tool that is down | the difference is near 100 MiB; `unsupported`; the documented answer, no crash | 2 |

## Frontend, API, public exposures

| Id | Do | Expect (rule) | Pri |
|---|---|---|---|
| P71 | `run tools api` GET, POST with 200 MiB on stdin echoed; compare | head on stderr, body equal, exit 0 (`CLI/run/shape/frontend.rs`) | 1 |
| P72 | Paths `/apix`, `/api/../x`, `/api/%2e%2e/x`, `/api\x`, `/api?q=1`, `/api` | the first four refused, the last two served (`SDK/shared/containers/frontend/request.rs:53-73`) | 1 |
| P73 | Bad method, bad header name, 500 headers, repeated headers, a `diverge.network` header of the client's own | error kinds `method`, `header`; repeats and order kept; the client's header removed and the true caller set (`CV/serve/files/door.rs:138`) | 1 |
| P74 | A tool with `api: false`; an agent | `no_api`; not a request it has | 2 |
| P75 | Program answers: 204; a head then nothing for 60 s; a head, 1 MiB, then resets; a server-sent stream of one event a second | right; not cut; an error after the bytes, exit 1; each event as it is made | 1 |
| P76 | Cancel in the middle of a streamed answer and of an upload | the program sees its connection close within a second | 2 |
| P77 | WebSocket through an exposure: 1000 messages each way, a 10 MiB message, both sides flooding, each side closing first | all in order, no deadlock, closes both ways (`PX/serve/door.rs:221-229`) | 1 |
| P78 | Exposure: the URL alone, `/x?y=1` beneath it, a wrong path, a prefix of the path with more letters | `/`, `/x?y=1`, 404, 404 with an empty body (`PR/host/expose/listen.rs:42-49`) | 1 |
| P79 | Request an exposure while: the tool is down; the image does not start; the civilization is stopped; the provider is disabled | starts it and answers; 502 empty; 404; 404. No reason in any body (`listen.rs:53-63`) | 1 |
| P80 | Program dies in the middle of an exposed answer | the caller's connection is cut, not a clean end (`PR/host/expose/forward.rs:221`) | 1 |
| P81 | Two templates with one explicit `path` on one provider; an odd path (`a/b`, `..`, empty) | the second refused; refused (`CV/exposures/check.rs:19-71`) | 2 |
| P82 | Restart the provider; restart the civilization; both | the same URLs answer again unaided; an `AlreadyExposed` from the old connection is got over (`CV/exposures/sync.rs:46`) | 1 |
| P83 | 200 exposed requests at once, 10 callers that never read | the 190 finish; memory flat | 1 |
| P84 | Outside caller sends `Diverge.Network: {"admin":…}` twice in odd case | the program sees one, `public` (`listen.rs:50`) | 1 |
| P85 | B13: two providers, one stopped with `-STOP` | the other's exposures still change | 2 |

## Limits and the wire

| Id | Do | Expect (rule) | Pri |
|---|---|---|---|
| P86 | `run agents message` whose body is exactly 67108864 bytes, and one more (SDK client; a shell argument is too short) | the first delivered; the second refused by the SDK with nothing sent, or `too_large` from the civilization, and the connection lives (`SDK/wire/client/handle.rs:1016`, `CV/serve/dispatch.rs:45,76`) | 1 |
| P87 | Tool answers MCP results of exactly 64 MiB and one over; an agent emits one chunk of each | delivered; an error in its place and the run goes on (`CV/containers/pump.rs:168`, `CV/containers/run.rs:633`) | 1 |
| P88 | Raw client sends a content frame of 65537 bytes | that scope or connection refused, others unhurt, the server up (`SDK/wire/decode.rs:75-79`) | 2 |
| P89 | Raw client that ignores room and sends 65 frames ahead; that sends rubbish after the handshake; an unknown tag; a finish twice | its connection ends or the scope is finished; nothing else (`SDK/wire/credit.rs:31`) | 2 |
| P90 | TCP to each port that sends nothing, 500 of them, for 10 minutes | the servers serve others; record whether they are ever closed (no deadline by design) | 2 |
| P91 | One connection: a stopped `download`, then 200 `info` on it | all answered at once (`SDK/wire/credit.rs:8-14`) | 1 |
| P92 | Open and cancel 10,000 scopes on one connection (watch, exec, download by turns) | no growth in memory, threads or descriptors in all three processes | 1 |
| P93 | Postgres from a container: `SELECT repeat('x',70000)`, an INSERT of 20 MiB, COPY of 200 MiB in and out, 50 connections, a cancel, `kill -9` of the client in a transaction | all right; the cancel stops only its own query; no session left in `pg_stat_activity` (`PX/inside/postgres.rs:30-35`) | 1 |
| P94 | Postgres refusals: no user; the instance database from a template-scoped tool; a civilization whose Postgres is stopped | `28000`; `3D000`; `08006`, and well again after (`CV/database/connect/run.rs:113,143,194`) | 2 |

## Civilizations, pool, relay

| Id | Do | Expect (rule) | Pri |
|---|---|---|---|
| P95 | A records B; `run info '{"relay":["<B>"]}'`; `civilizations get` | B's version; `connections` 1 or more (`CV/civilizations/reach.rs:43`) | 1 |
| P96 | Record with a dead address; with the address of a civilization that is not the one named; where our account is not on B. Relay to each | an error that says why, at once in the 5 s after a failure (`reach.rs:140`, `CV/pool/mod.rs:44`) | 1 |
| P97 | B3: a silent address, then `edit` | connected soon after the edit | 1 |
| P98 | `edit` the address while a relayed terminal is open; again with `connections max` 1 | the terminal lives on and new uses go to the new one; with max 1 it is cut | 2 |
| P99 | `delete` the record in the middle of a relayed watch; add it again | the watch ends with an error; the ID is the same | 2 |
| P100 | 200 relayed requests at once right after A starts; look at `connections` for 60 s | never over `max`; all answered; falls after 15 s idle (`CV/pool/mod.rs:101-104`) | 1 |
| P101 | `connections min` 3, `max` 2 | three are kept; no churn (`SK/diverge-config`, connections) | 3 |
| P102 | Through relay: each family once, and `--watch`, upload and download of 200 MiB, exec, terminal with resize, `connect call-tool`, WebSocket by `api` | the same as direct, sums equal (`CV/serve/relay/conduit.rs:131`) | 1 |
| P103 | The 64 MiB message of P86 by relay | delivered: the relay member adds nothing beyond the limit; or a clear `too_large` | 2 |
| P104 | 50 messages numbered, sent on one connection without waiting, by one hop and by two | in order in the agent's log (`CV/serve/relay/order.rs:31-62`) | 1 |
| P105 | As P104, one message cancelled in the middle, and one refused by B's authorizer | the others in order, nothing stuck (`order.rs:53-62`) | 1 |
| P106 | Relay `["<unknown>"]`; `["<B>","<unknown>"]`; A→B→A; A→B→A→B | "no remote civilization's record has the ID"; the same in B's words; served by A as B's account; served (`CV/serve/relay/serve.rs:75`) | 1 |
| P107 | `kill -9` B in the middle of a relayed watch, message and terminal; start B | each ends with "the connection to the civilization ended before the request was answered"; A reconnects unaided (`serve.rs:67`) | 1 |
| P108 | Kill the client of a relayed `exec sleep 1000`, two hops | the process in C's container is gone within a second | 1 |
| P109 | Relay a body with an integer of 25 digits and with a doubled key; compare with direct (B19b) | the same | 3 |
| P110 | Civilizations A, B, C that all record each other; `images read` of a digest nobody has | ends, in seconds; count the asks (B19f) | 2 |

## CLI and `info`

| Id | Do | Expect (rule) | Pri |
|---|---|---|---|
| P111 | For every request in the tree: `request-schema` and `response-schema`, with everything stopped | exit 0, one line each, valid JSON Schema, titled with the command; nothing dialled (`CLI/run/request_schema.rs`) | 1 |
| P112 | Validate every answer line of this whole run against its `response-schema` | all valid | 2 |
| P113 | Bodies: not JSON; an unknown member; a missing one; the wrong type; trailing text (B16); none | exit 1 and the path of the wrong member; `{}` for none (`CLI/run/body.rs`) | 1 |
| P114 | `--jq` that does not parse; that fails on the second frame; `.x?`; `halt`; `empty` | exit 1 before a dial; the first value printed, then exit 1; nulls left out; exit 1 (`CLI/jq.rs`) | 2 |
| P115 | `--timeout 2` on a watch; with stdin open (B6); `--timeout 0` | exit 1 near 2 s in each; what was printed stays | 1 |
| P116 | Civilization stopped; an account that is none; an identity not signed in; the wrong `identity` expected | exit 1 with four different sentences (`CLI/run/error.rs`) | 1 |
| P117 | `unauthorized`, `not_found` and `{"error":…}` answers | printed on stdout, exit 0: scripts must read the line | 1 |
| P118 | A list `--watch` piped to `head -1`; Ctrl-C of a watch, an exec and an upload | ends; the civilization shows nothing left open | 2 |
| P119 | `diverge civilization start` twice; with its port taken; `stop` when it is down; `stop` while it starts | refused naming the process; the log in the error; "is not running" and exit 0; a clear error (`CLI/lifecycle/start.rs`, `stop.rs`) | 1 |
| P120 | `images push` with `"source":"client"` | refused, nothing dialled (`CLI/run/images/push.rs` rule 1) | 3 |

## Order to run in

1. P95, P50, P61, P1, P71 and P111 first: they show the rig works.
2. Then the bug steps: P26, P31, P97, P54, P67, P115, P55, P30, P113.
3. P34, P46, P48, P49, P107 last in each session: they disturb everything else.
4. After each group, check the leaks: labelled containers on the host, the three capacity figures, descriptors and
   threads of each process, and `pg_stat_activity`.
