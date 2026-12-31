# diverge-viewer — read this first

Diverge Viewer: the one Tauri desktop app, empty up-front. It was `diverge-world`, and took this name and place when the earlier viewer was removed; "the world" in these notes and in `src/` is the board the app draws. The product's owner sets the product and its words.

## The seams
- **The page is a Phaser game, no React**: `src/main.ts` makes one `Phaser.Game` filling the window, one scene per
  file under `src/scenes/`. `ui` takes the keys only. **The look is the shared theme**: `main.ts` imports
  `diverge-theme/theme.css` first, `main.css` holding the world's own page rules beside it — every colour, size and space comes from its roles — and `lib/theme.ts`
  resolves a role (`int`, `css`) for the canvas and xterm, since a role is often a `color-mix` only the page can resolve;
  `data-input` on the root says whether the keys or the mouse are in use, so hover marks nothing while the keys do and
  focus looks as hover does (no ring, no box round a row). The one menu is the outliner (`outliner/outliner.ts`), HTML
  over the canvas: a card that floats where its header is dragged, snaps to edges, folds to its header, to the kinds'
  shapes (upright at a side edge, lying along the top or bottom) or to one button, resizes by its corner's grip, and docks as a rail down the left (`--outliner-left` on the root, which the sheet starts beside) —
  fold and dock in its header, line types and kinds as show/hide chips (`LINES`, `KINDS`), then every node by kind,
  a row's press (`FOCUS`) flying the board's camera to it and opening its sheet, its hover or focus (`HOVER`) focusing
  it; the board tells it the nodes (`OUTLINE`) and the open one (`SELECTED`) through the registry, and it tells the
  board its bounds (`OUTLINER`). Text panels are HTML over the canvas too: clicking an
  agent opens its bottom sheet (`src/sheet/`), the agent's log held by `sheet/history.ts` — its last 25 entries asked
  first and followed live (`logs list` with `last`, `watch` and the kinds drawn for nothing excluded), the 25 before asked
  each time it is scrolled to its top (`last` with `logs_index_to`), one load at a time, the whole held log drawn again
  by a fresh fold when a batch arrives — and folded
  into messages (`sheet/fold.ts`): assistant chunks join into one message (text contiguous, an image breaking it), each
  tool call a card holding its response, user parts join per sender and are labelled by the sender (one with no sender on record is `anonymous`, in italics). Under an agent's
  log, its composer (`sheet/composer.ts`) writes to it (`agents message`): text, then files attached by its Attach button or a paste,
  each known by its bytes (`file-type`, `sheet/attach.ts`) and sent as an MCP image, audio or resource block in base64;
  a message sent waits greyed at the log's bottom, one request and one answer with no cancel, in the page's outbox
  (`sheet/outbox.ts`, by route and agent, outliving every sheet); it stays greyed, delivered or not,
  until the log shows an account's user part matching it (first text block, else first block), which takes it out; a
  refusal leaves it red until clicked. A listed tool
  opens its own log the same way (folded by `sheet/tool_fold.ts`); both are read through the one `logs list` endpoint,
  each entity carrying its `Subject`. A tool's sheet also holds the commands its container put to the civilization, and
  clicking an account opens its command log — every request it put to the civilization, marked authorized or refused, over the authorizer it was put to:
  every call and read the civilization routed into it, a card each with its answer, joined per caller, and each
  notification under the caller whose MCP session it came on (the proxy opens one session per caller). Clicking another
  agent or tool swaps the sheet to it; clicking it again, or ✕, closes it. The sheet has tabs, `logs`, `template` (an agent's or a tool's, as JSON: `sheet/template.ts`) and
  `filesystem` (`sheet/files.ts`, `sheet/filetree.ts`): an agent's or tool's container tree watched
  live (`<family> filetree`) — columns of name, size, created
  and modified, directories first, sortable headers, changed rows glowing. Right-clicking a row opens a menu that downloads it — a file, or a folder whole — where the
  system's dialog says; files dragged onto the tree upload into the directory they are aimed at (its rows glow, a line
  says where). The app's Rust moves the bytes (`src-tauri/src/transfer.rs`), disk to wire in
  64 KiB pieces at most 64 frames ahead, never through the page; the strip at the window's corner (`sheet/strip.ts`) shows
  each transfer and stops it. A third tab, `console` (`sheet/console.ts`), is one interactive shell in an agent's
  or tool's container (`<family> terminal`), drawn by xterm (`@xterm/xterm`, `@xterm/addon-fit`):
  keys go to its stdin one write in flight, the rest held and sent as one; the pane's size, settled, is its size;
  closing or swapping the sheet closes it, which kills the shell. A fourth tab, `frontend` (`sheet/frontend.ts`), shows
  a tool's own web frontend (never an agent's; its image's DIVERGE.md says `frontend: true`; `Entity.frontend`, from `world/names.ts`'s
  `imageInfo`) in an `<iframe>`: the app's Rust (`src-tauri/src/frontend.rs`, commands `frontend_open`/`frontend_close`)
  serves it from `127.0.0.1:<fresh port>` (axum), each request one civilization `tools frontend` scope over the page's
  connection, bodies streamed, a `101` piped both ways; gated by Host, `Sec-Fetch-Site` and a key on the first load;
  closed with the sheet, on a swap, and on every page load. Two paths on that origin are the app's own, never sent on
  (`src-tauri/src/theme.rs`): `/diverge/theme.css` and `/diverge/theme.js` (`diverge-theme/`), which a page may take to
  wear the person's theme, the pane answering its `theme?` with the root's `data-theme`; and its `clipboard?` with the
  clipboard's text, read by the app's Rust (`src-tauri/src/clipboard.rs`, command `clipboard_text`) and told again on the
  window's focus and the pointer entering the frame. An account
  has only logs, a provider (`providers list`, the
  record the civilization keeps of one; no log subject) one tab of its own, `capacity` (`sheet/capacity.ts`: the three
  amounts of its list's `capacity`, `Entity.capacity`, which the board hands the open sheet on every later world —
  `Sheet.capacity`), and a civilization (`civilizations list`, the record of one account
  of ours on another civilization; no log subject; `Entity.civilization` its record's ID) one tab of its own, `civilization`, a single
  button "Open <name>" that opens that civilization's tab of the window — a provider's header's second line its direction and
  status, a civilization's `as <our subject> · <n> connections`; each tab starts reading the first time it is shown, and
  the tab last chosen carries to the next sheet.
- **Links** (`lib/links.ts`, `world/link.ts`, `lib/notice.ts`): markdown (`sheet/markdown.ts`) makes a `diverge://`
  link the SDK reads (`civilization.link.parse`) a `<span data-diverge>`, bare or as a markdown link's target; every other
  link stays words. A link names no civilization: it is relative to the nearest `data-board` around it, a scene key — a
  sheet's root says its board's, a request's body its tab's. A press reaches `followed` (the tab strip), which shows
  that board and sends `GO`; the board (`go`) selects the node whose subject the link `names` and opens its sheet on
  the tab, or says why not in a `notice`.
- **A board per civilization, by its route** (`src/tabs/tabs.ts`, `scenes/board.ts`): the tab strip, HTML along the top
  (`TABS` tall; the outliner starts beneath it), is Home — the `board` scene, route `[]` — then one tab per civilization
  opened (`OPEN` from a civilization's sheet, with `{ route, labels }`): a `Board` added at runtime as `board:<id>/<id>…`,
  given the route, with its own follow, nodes, camera and sheet, and `ui` brought back to the top. Switching sleeps the
  board shown (its sheet closes; its lists stay open), sets `ACTIVE` and wakes the target; ✕ stops and removes the
  board. Only the `ACTIVE` board writes `STATUS`, `OUTLINE` and `SELECTED` (`say` keeps the last of each and writes it
  again on wake) and takes `FOCUS`, `HOVER` and pulses; `KINDS` and `LINES` are shared, set by the first;
  only Home launches `ui`; the backdrop follows the `ACTIVE` board's camera. **The route is on every request**: each
  frame is spread with `relayed(route)` (`lib/wire.ts`) — `{}` for `[]`, so Home's frames carry no `relay`, else
  `{ relay: route }` — in `world/live.ts`, `world/names.ts` and every sheet tab (`Opened.route`); our civilization takes the
  first ID off and relays the rest. The hex world (`world/snapshot.ts`, `world/watch.ts`) stays Home's.
- **The board is what opens** (`scenes/backdrop.ts`, `scenes/board.ts`, `src/grid/`): the theme's grid on its ground, every agent,
  tool, account, provider and civilization a flat node, in the accent while it is up and in the strong edge while not,
  whatever its kind (`grid/palette.ts`; gold only for where you are) — a tool one kind in two shapes, by whose it is
  (`Form` and `formOf` in `world/model.ts`: `template_tool`, nobody's in particular, the diamond with the bar; `agent_tool`, one agent's own, the small square): a texture, a reach, a hit area, a line's end, the trace, the gold corners and an outliner row go by the form, a chip, a section, a column, a colour and a count by the kind — every node on a bold crossing
  of the grid (`grid/cells.ts`: `STEP` × `BOLD`, the backdrop's own numbers), one to a crossing, first standing in a column
  per kind (`grid/place.ts`) and then on whichever free crossing it is dragged to (`nearestFree`) — the links have no
  say; each board keeps its nodes' crossings (`cells:<civilization id>`), and the pixel places kept before (`places:`)
  are deleted. Each way an event ran is a line in the accent with a chevron at the receiver, an attachment
  dashed in the strong edge, every line bowed a little so none runs under a node (`grid/links.ts`); a made-by line
  shows only for the node pointed at or open, unless its chip is on; a tool is attached to every agent that has it, declared, listed or both (`grid/edges.ts`, rule 2a), a provider to every agent and tool deployed on it (rule 2b); a working agent or tool is traced, a line in ink drawn round its outline and let go (`grid/live.ts`, still and half drawn under reduced motion); the open node has gold corners (`grid/here.ts`); a node is bright only while deployed (an account: connected; a provider: `connected`; a civilization: `connections` above 0), and the sheet's dot is that brightness; a container
  that is down makes its node faint, a still shape in the strong edge (`grid/live.ts`); every rise in an event's count runs a short ink stroke along its link
  (`grid/pulses.ts`, the events list kept open). The backdrop tiles the grid under the board's camera, as the sea does
  for the hex map. The game draws in the screen's own pixels (`lib/density.ts`: the canvas is the window times the
  density, shown at the page's size), so a size meant on screen — a name, a grid line, a press's slack, the outliner's
  bounds, the zoom's limits — is multiplied by `density()`; node textures are drawn `DETAIL` times finer and mipmapped. The hex map below (`Sea`, `World`) is kept, unlisted in `main.ts`.
- **Live lights** (`render/lights.ts`, `world/watch.ts`): the accounts, agents, tools, providers and civilizations lists stay open after the
  snapshot, and each entity's state lights it: a pulsing green halo and a plate dot while an agent or tool is `active`
  (working), a steady halo for a `connected` account. The map itself is not rebuilt.
- **The board follows the civilization** (`world/live.ts`, `follow`): the eight lists (agent templates, providers and civilizations among them) kept open for the page's life, a list
  that reopens reconciled against what it held, the world handed to `scenes/board.ts` at most once a frame once every
  list was whole once. The board draws the first world, then diffs every later one by key (`apply`; a tool's key is its template and its owner, `toolAt`): new entities are
  nodes at `placeOne`, gone ones are removed (their sheet closed), kept ones relabelled; the edges are replaced
  (`links.setEdges`), the lights reapplied (`light`), the outliner's counts reset; pulses take the same events stream
  (`pulses.told`) after the world holding their line is drawn.
- **The hex world is the civilization drawn once** (`scenes/world.ts`, unlisted): eight lists read to their `listed` (`world/snapshot.ts`),
  retried every 5 seconds until a read succeeds, never read again; then each tool's image is asked its
  `images read` once (`world/names.ts`), and a tool is named by its image's DIVERGE.md `name` where it said one. Every account, agent, tool,
  provider and civilization is an entity; every event a directed link between two (`world/model.ts`). Each connected group is an island
  (`islands.ts`). The grid is pointy-top hexes (`hex.ts`). `place.ts` puts an island's entities on slots 3 hexes apart
  whose rings join into one island, and anneals them so lines avoid entities, plates, each other and tight fans.
  `land.ts` is every hex within 2 of an entity, nothing more; `pack.ts` packs the islands; `map.ts` puts
  it together. `render/` draws it procedurally, no art files: hexes of sea and land with sand coasts, then links (one
  arrowed line per direction, a two-way pair two parallel lines), then the entity tiles (each filling its hex) and name plates. The rules are
  numbered beside each piece. The sea has no edge: `scenes/sea.ts`, the first scene, draws one tiling sprite of sea
  hexes (`render/sea.ts`, the map's own grid) under the world, moved and scaled to the world camera every frame;
  the map itself draws only land.
- **The page speaks the civilization's protocol itself**, with the TypeScript SDK (`@diverge/sdk`, a path dependency through
  the pnpm workspace, built by the `sdk` script before `dev`, `build` and `typecheck`). Its one handle is
  `src/lib/wire.ts`: `wire.proxy.handle(...)` over the app's Rust. Every civilization endpoint is
  `civilization.endpoints.<family>.<request>.client.execute(handle, frame)`.
- **Rust holds the one connection** — the address, the identity, the socket — through the SDK's own `tauri_proxy`
  runner (the `tauri-proxy` feature): main.rs manages one `TauriProxy` and registers its eight commands, the four sends,
  `wire_took`/`wire_dropped` (a frame crosses to the page only after it took the last) and
  `wire_status`/`wire_reset`. The content security policy connects only to Tauri's IPC. The app's own commands that
  make civilization requests — `frontend_open`, `files_download`, `files_upload` — take `relay: Option<Relay>`
  (`diverge_sdk::shared::relay::Relay`), absent at Home, and put it on every frame they send (a frontend keeps it on
  `Served`).
- **The root and the config**: `--config <dir>`, else `DIVERGE_CONFIG`, else `~/.diverge`, and
  `<root>/viewer.yaml` read with the app's own type (`src-tauri/src/config/`, a folder as the civilization's and the
  provider's `config` are). The CLI reads and writes the same document with a type of its own
  (`diverge-cli/src/config/viewer.rs`), which states the same fields; change both together: `port`, `redial`,
  `default` and `civilizations` — the civilizations by name, each an `address`, its own `identity` where stated, `accounts` by
  name (each one of `<root>/identities/`, signed in by `diverge identities login`) and a `default` account, member
  for member what the CLI keeps for itself. The default is one civilization, `local`, on this host, with no account; a
  start whose civilization has no account to dial as is refused. `diverge viewer port|redial|civilizations|default …` read and
  write each.
- **A start picks the civilization** (`config/arguments.rs`, `config/select.rs`): `--civilization <name>` and
  `--account <name>`, else the defaults, and the window's title is `Diverge Viewer — <civilization name>`.
- **One viewer per root, started and stopped by the CLI**: the app holds `<root>/viewer.lock` for its life, its
  process id written in it once the start cannot fail any more, and hears `POST /stop` on `127.0.0.1:<port>`
  (`src-tauri/src/stop.rs`), which exits the app. `diverge viewer start|stop` use both as the civilization's and the
  provider's do, and a setting is refused while the lock is held.
- **The link dials again by itself**: as `redial` says — every 5 seconds when absent, as the civilization redials a
  provider, a whole number of seconds, or `never` — after a failed dial and after a connection that ended, dialling at
  start. `wire_reset` dials at once. The rules are the SDK's (`diverge-sdk-rs/src/wire/proxy/link.rs`).
- **The app keeps no files.**

## Run it
`pnpm install` (from the repo root) then `cd diverge-viewer && pnpm tauri dev`. The page is on port 1440 (HMR 1441), so
it runs beside the viewer (1430). A second copy on its own root: `DIVERGE_CONFIG=/some/root pnpm tauri dev`.

## Working on it
**`FEATURES.md` lists every feature, in plain words, and is kept current:** a change that adds, removes or
alters one updates it in the same commit.
Plain words, few of them, tl;dr first. **GitHub: this work lives on the `viewer-edge-graph` branch**, pushed after
every chunk. **Nothing private enters this repo**, in files or commit messages.
