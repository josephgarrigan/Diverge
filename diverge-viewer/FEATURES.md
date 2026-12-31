# Diverge Viewer — features

Every feature the world has, in plain words. This file is kept current:
a change that adds, removes or alters a feature updates it in the same
commit. Where a behaviour is a rule in the code, the file it lives in
is named, so the two can be checked against each other.

## At a glance

- A dark grid with every account, agent, tool, provider and civilization on it as a
  node, and lines for how they are connected — all of it live: what is
  made appears, what changes is redrawn, what is deleted goes. It is in
  the theme it shares with the viewer (`diverge-theme/theme.css`): the same five
  colours as every panel, nothing glowing.
- A line traces round a node while it works, and a short stroke runs
  along a line as each event happens.
- An outliner lists every node by kind — clicking one flies the view to
  it and opens its sheet — shows and hides each kind and each type of
  line, with counts. It floats where you drag
  it, folds small, and docks down the window's left.
- Clicking a node opens a sheet along the bottom: its **logs**, the
  **template** it was made from, its
  **filesystem**, a **console** into its container, and — for a tool
  that serves one — its **frontend**, its own web page.
- Files can be downloaded (right-click) and uploaded (drag and drop),
  however large.
- Another civilization our account reaches opens in a **tab** of its own,
  along the top of the window, from its civilization node's sheet — and
  everything in that tab works as at home.

---

## The board

`scenes/board.ts`, `src/grid/`

### What is on it

| Kind | Shape |
|---|---|
| Account | ◎ an open ring around a dot |
| Agent | ⬡ a hexagon inside a hexagon |
| Tool, nobody's in particular | ◇ a diamond with a bar across |
| Tool, one agent's own | □ a small square |
| Provider | ▤ a server rack of three units |
| civilization | ⊕ a globe: its ring, meridian, equator and two parallels |

- **One colour.** Every node that is up — deployed or
  connected — is in the accent, whatever its
  kind (`grid/palette.ts`); every node that is not is in the strong
  edge. The shape tells kinds apart. Gold is never a node's: it marks
  only where you are.
- **Flat.** Every shape is a flat 2px line; nothing glows at rest.
- **One kind of tool, two shapes.** A tool's shape says whose it
  is, and is the same for the tool's whole life: the small square is
  one agent's own tool (its image's `scope` is `instance`); the
  diamond with the bar is nobody's in particular (`scope` is
  `template`), the one every agent that has it shares. Both are tools: one
  chip, one section of the outliner, one column, one colour, one key.
  A tool known only from an event is shaped the same way, by the
  owner the event names.

- **Who is shown.** Every account, agent, tool (listed by `tools
  list`),
  provider (the record the civilization keeps of a provider it works with,
  listed by `providers list`) and civilization (the record the civilization
  keeps of one account of ours on another civilization, listed by `civilizations
  list`) the signed-in account may list. A party that appears
  only in an event, with no list holding it, is drawn too, but cannot
  be opened.
- **Live.** The board follows the civilization (`world/live.ts`): every list
  stays open.
  - **Appears:** something made — an agent, a tool, an account,
    a provider, a civilization — appears as a node without a reload, and so do its lines.
  - **Changes:** something renamed is relabelled; a tool an agent
    comes to have or has no longer, and
    a first message each gain or lose their line.
  - **Goes:** something deleted disappears with its lines; if its sheet
    was open, the sheet closes.
- **Where new nodes land** (`grid/place.ts`, `placeOne`): on the
  crossing below the lowest node of its kind, in that kind's column; the
  first of its kind starts a column of its own one crossing to the
  right. If that crossing is taken, the next free one down. Nodes
  already on the board stay where they are.
- **Names.** Each node has its name beneath it, in the theme's words
  font, 12px on screen at every zoom. A tool is named by its image's
  `DIVERGE.md` `name` when the image gives one, else by the first
  eight characters of its template's id. A tool's name does not
  change as it starts and stops.
- **Starting places.** Nodes first stand in one column per kind
  (`grid/place.ts`), one bold crossing between columns and one between
  nodes down a column.

### Live state (`grid/live.ts`)

- **Bright or faint.** Every node stands bright or faint, and the dot
  in its sheet is filled exactly when it is bright. Faint is a still
  shape, not a fade: the shape in the theme's strong edge, the name in
  its quietest words:

  | Kind | Bright when |
  |---|---|
  | Agent, tool | its container is deployed |
  | Account | it is connected |
  | Provider | the civilization holds a connection to it that it uses (`connected`; not one at a different version) |
  | civilization | the civilization has one connection or more open to it now (`connections` above 0) |

- **Working:** an agent or tool that is
  active (its loop running, or a call or read in flight) is traced: a
  line in ink draws itself round the node's own outline, then lets go
  from where it began, every 2.4 s. When the system asks for less
  motion it stands still, half drawn.
- These update live, as the civilization's lists change.

### Lines (`grid/edges.ts`, `grid/styles.ts`, `grid/links.ts`)

| Type | Looks like | Means |
|---|---|---|
| Call | solid line in the accent, chevron at the receiver | something sent to something else (an event ran that way) |
| Attachment | dashed line in the theme's strong edge, no mark | a tool and every agent that has it (the agent's program declares it, the agent's record lists it, or both: one line), and a provider and what it runs (every agent and tool deployed on it) |
| Creator | dotted line in the accent, open dot at the maker | who made it: the account, agent or tool that made an agent, tool, account, provider or civilization |

- **Bowed.** Every line bows a little, more the longer it is, at most
  35 px: calls and creators one way, attachments the other. Lines
  leaving one node fan apart, and a line between nodes in a row passes
  the nodes between instead of running under them.
- **Made-by on pointing.** Creator lines are hidden at first. Pointing
  at a node (or its row in the outliner), or opening it, shows who made
  it and what it made; the creators chip shows them all.
- **One dot per maker.** A maker's lines that leave it the same way
  share one open dot.
- **Lanes.** Several lines between the same two nodes run side by side
  in lanes, in a fixed order, and keep that order however the nodes are
  dragged.
- **Hidden types.** Hiding a type of line closes its lanes up.

### Pulses (`grid/pulses.ts`)

- Every new event sends a short stroke in ink along its call line and
  its bow, from sender to receiver, flat — no glow — gone as it arrives.
- A burst of events sends at most a few strokes at once, spaced out.
- Pulses follow a node while it is being dragged.

### Moving around (`scenes/camera.ts`)

- **Pan:** drag the empty board with any mouse button, or swipe two
  fingers on a trackpad.
- **Zoom:** the mouse wheel, a step a notch, around the pointer; on a
  trackpad, pinch, around your fingers. From a quarter size to three
  times.
- **Not over the outliner:** a drag that starts on the outliner, or the
  wheel, a swipe or a pinch over it, does not move the view.
- **Bounds:** the view's middle can roam twice the width and height of
  the area the nodes cover, around its middle, and no further — so you
  can always reach every node however far you zoom.
- **Sharp on every screen** (`main.ts`, `lib/density.ts`): the board
  draws in the screen's own pixels, so a Retina screen gets twice the
  detail, and moving the window to another screen keeps the view. Node
  shapes are drawn four times finer than shown, so they stay sharp
  zoomed in and steady zoomed out.
- **The grid** (`scenes/backdrop.ts`) is redrawn sharp at every zoom.
  Every line is the theme's rule: whole every fifth square, at half
  strength in between, those fading out as you zoom out rather than
  turning into a haze.

### Dragging nodes (`grid/nodes.ts`, `grid/cells.ts`)

- **Every node stands on a crossing of the bold lines**, the ones still
  shown when zoomed all the way out. It is never between two, and only
  one node stands on a crossing.
- Press a node and move it to drag it. It jumps to the free crossing
  nearest the pointer, skipping any another node stands on, hidden ones
  included. Its name, lines, trace, gold corners and pulses all go with
  it.

### Hover focus

Pointing at a node focuses it:
- its lines stay bright, and every other line goes faint;
- every node it has no shown line to dims;
- only its direct connections stay lit.

When nothing is hovered, the node whose sheet is open stays focused the
same way.

---

## Civilization tabs

`tabs/tabs.ts`, `scenes/board.ts`

- **The strip.** Along the top of the window: **Home** — our own
  civilization — first, then one tab per civilization opened. Each is named by the
  civilizations along the way to it (`A › B`); hovering it shows their IDs.
  The tab shown has a gold bar along its foot.
- **Opening one.** Click a civilization's node; its sheet's **civilization** tab has
  one button, **Open <name>**. Pressing it opens that civilization in a new
  tab and shows it. A civilization opened already is switched to instead.
- **Further on.** A civilization's tab has civilization nodes of its own, the
  civilizations it has records of; opening one of those goes one hop
  further (`A › B`).
- **The same app.** Inside a tab everything works as at Home — the
  board, the outliner, every sheet tab, downloads and uploads, consoles
  and frontends — on that civilization. Our civilization passes each request on
  (its `relay`, the route of civilization record IDs), connecting as our
  account there.
- **Switching.** Click a tab. The one left closes its sheet but keeps
  everything else — its lists stay open, its nodes where they were
  dragged, its view where it was — so switching back loses nothing.
  The outliner shows the tab shown.
- **Shared settings.** Which kinds and which types of line are shown is
  the same in every tab.
- **Closing.** **✕** on a tab closes it, its lists and its sheet; if it
  was shown, the tab to its left is shown. Home has no ✕.
- **Refused.** A civilization our civilization cannot reach, or the account may not
  relay to, stays "waiting for the civilization" in the outliner, under its
  header.
- **Through the strip:** a click on it never presses a node or the
  outliner beneath.

---

## The outliner

`outliner/outliner.ts`, `outliner/outliner.css`, `scenes/ui.ts`

The one menu, in HTML over the board: a card on the theme's ground with
the strong edge, at the top right at first, under the tab strip. It
takes focus and the keys like the rest of the page. A drag that starts
on it, or the wheel over it, does not move the view.

### Header

- **Outliner**, how many nodes the board holds, then two buttons:
  **fold** and **dock** (or **float**,
  when docked). Folded to its header, its buttons are **unfold**, **fold
  to shapes**, **fold to a button** and **dock**.
- Under it, quietly, only when there is something to say: "waiting for
  the civilization" while the world cannot reach it, or which lists this
  account may not read.

### What to show

- **The types of line** as chips, each its sample and how many the
  board holds — calls, attachments, creators. A chip pressed (tinted)
  is shown; press it to hide or show that type, which takes its lines
  and lanes off the board. Creators start hidden: pointing at a node
  shows its own.
- **The kinds** as chips, each its shape in the accent — the
  tools' chip the diamond with the bar. Press
  one to hide or show that kind: its nodes go, and their lines and
  pulses with them; an open sheet for one of them closes, and its rows
  leave the list.

### The list

- **By kind:** accounts, agents, tools, civilizations, providers —
  every kind, even one with none. Each kind's head shows how many it lists and folds its
  rows away; the groups stand a little apart.
- **Rows:** every node shown, by name, hung under its kind's head, with
  its shape in the accent — a tool's row the shape its node
  has. A node that is not bright has its shape in the strong edge
  and its name in the quietest words.
- **The open sheet's row** is bold, on a raised band, with the gold bar
  down its left.
- **Press a row** (or Enter on it): the view flies to the node, puts the
  gold corners round it, and opens its sheet — for a provider, the
  sheet's header alone.
- **Hover or focus a row:** its band lightens and its words brighten —
  no box — and the node's lines are focused, as hovering the node itself
  does. While the keys are in use the mouse marks nothing, so only one
  row is ever marked. The arrow keys, Home and End move along the list.
- **Scrolling:** the list scrolls inside the card when it outgrows it.

### Moving, folding, docking

- **Drag the header** to move the card anywhere under the strip. Let go
  near an edge and it snaps 12px in from it. While held, its edge lights
  up.
- **Fold** shrinks it to its header; there, **unfold** opens it again,
  **fold to shapes** shrinks it to the kinds' shapes — each still a
  show/hide chip, an arrow first to open it — and **fold to a button**
  shrinks it to one button, **Outliner** and how many nodes, which opens
  it where it stands. A drag moves the button; a press opens it.
- **The shapes stand or lie:** upright down a side edge, and lying along
  the top or bottom edge when let go nearest it.
- **Resizing:** the grip in an open card's lower corner resizes it, 244
  to 420 pixels wide and at least 160 tall. On a card against the
  window's right edge the grip is in the left corner and the card grows
  leftward.
- **Opening and folding keep the edges:** a card against the right edge
  or the foot keeps that edge as it opens or folds, growing left or up.
- **Docking:** let go near the window's left edge — a dashed outline
  shows where while you hold it there — or press **dock**, and it
  becomes a rail down the left, the window's height, and the sheet opens
  beside it. Folded, the rail is the column of shapes. Drag its header
  off the rail, or press **float**, and it floats again.
- **The sheet:** a floating card stops 12px above an open sheet, or the
  window's foot, and its list scrolls in what is left.
- Where it stands and how it is folded last only for the page.

### Keys

The keys are not printed.

| Key | Does |
|---|---|
| `1` | accounts |
| `2` | agents |
| `3` | tools |
| `4` | civilizations |
| `5` | providers |
| `6` | calls |
| `7` | attachments |
| `8` | creators |

---

### Requests

- **Requests** is a second card over the board: every request made of
  the account you are signed in as, on every tab you have open, newest
  first. Each row shows who asked, which tab it came in on, how long
  ago, and how it begins.
- **Who asked** is named as a log names a sender: an account by its
  subject, an agent by its name, and a tool by its image's name, as
  the board of the tab it came in on knows it. A tool that board has no
  name for is shown by the start of its template's id.
- Each open tab keeps the list of requests made of you on the civilization
  it shows: Home on your own, a civilization's tab on that civilization. Closing a
  tab stops its list. A list that drops is opened again by itself.
- Every list of yours is shown the same requests, whoever else lists
  as you: another tab, another viewer, the command line.
  If two tabs reach the same civilization as the same account, a request
  made of you is listed once for each; answer it on one and it
  leaves the other.
- **A new request** flashes the card, and flashes the window's taskbar
  button when the window is not the one in use.
- **Click a request** to open it along the bottom: what it says, and a
  box to answer in. Enter sends. The sheet says whether your answer was
  taken, or that someone else answered first.
- **A request that takes no answer** opens the same way, with a line
  saying so in place of the answer box. It stays in the list until
  whoever made it takes it back, or you put it aside with ✕.
- **A `diverge://` link in a request** closes the request's sheet as it
  opens what it points to, so that is not left behind the sheet. The
  request stays in the list, to open again and answer.
- **✕ on a row** puts it aside without answering. A request answered
  elsewhere or cancelled leaves the list by itself.
- Drag the card by its header; fold it with the button. Where it
  stands and whether it is open are remembered.

### Links

`lib/links.ts`, `world/link.ts`

- **A link** is a `diverge://` address written into text: a message in
  a log, or what a request says. It names one tab of one thing, for
  example `diverge://agents/<template>/<index>/logs` or
  `diverge://tools/<template>/frontend`. It is drawn in the
  accent, underlined.
- **Click a link** (or press Enter on it) to go there: the board shows
  that node, opens its sheet and turns to that tab.
- **A link names no civilization.** One in a log goes to the civilization that log
  is on; one in a request goes to the civilization the request came from,
  switching to its tab first.
- Things are named by what never changes, not by name: an agent by its
  template and index; a tool by its template alone where it is
  nobody's in particular (`diverge://tools/<template>/<tab>`), or by
  its template and the agent it is for
  (`diverge://tools/<template>/<agent template>/<agent index>/<tab>`). The tabs are
  `logs`, `filesystem`, `console` and `frontend`.
- It works written bare or as a Markdown link, `[words](diverge://…)`.
- If the thing is not on that civilization, is hidden by the outliner, or has
  no such tab, a line at the top of the window says so and nothing
  else happens.
- **Hover over a link** to see its address in full.
- **A web link**, a Markdown link to an `http://` or `https://`
  address, opens in your own browser when clicked, never inside the
  viewer. Hovering shows where it goes.
- A link to anything else, and a `diverge://` address that is not
  well formed, is drawn as underlined words that go nowhere; hovering
  shows what it was written to go to.
- Text whose only Markdown is a link is still read as Markdown, so
  `[words](…)` alone in a message is a link and not brackets.

### What is remembered

- **Where you put each node.** A node stays on the crossing you dragged
  it to, across reloads and restarts. It is saved once you let go, not
  while you drag. A node you never moved, or a new one, is placed
  automatically, beside the ones already standing. A node that is gone
  keeps its crossing for when it comes back; if another node has taken
  it by then, it stands on the free crossing nearest it. Positions saved
  before nodes stood on the grid are deleted. Places are kept per civilization: each tab's by the
  civilization it shows, and Home's by the civilization and account the viewer was
  started on.
- **What the outliner shows:** which kinds and which line types are on.
  All three line types, creators included, are on until you turn one off.
- **How the outliner stands:** open or folded, floating or docked, where
  it floats, its size, and which of its groups are folded.
- It is kept in the viewer's own storage on this machine, separately
  for a development viewer and an installed one.

---

## The sheet

`src/sheet/`

### Opening and closing

- **Open:** click any node. Gold corners mark it, the view glides to
  centre it, and its sheet opens along the bottom of the window.
- **Swap:** click another node to switch the sheet to it.
- **Through the sheet:** a click on the sheet never selects a node
  beneath it.
- **Close:** click the same node again, or press **✕**.
- **Resize:** drag the handle at the top, from 20% to 90% of the window
  height.
- **Fill the window:** press **⤢** beside ✕ and the sheet, whatever tab
  is shown, covers the whole window; press **⤡** to put it back at the
  height it was. Closing the sheet puts it back too.
- **The header:** the node's name, a second line of detail (an agent's
  template and index, a tool's template and whose it is — the agent it
  is for, or `template` for nobody in particular — an account's issuer, a provider's direction —
  outgoing to its address, or incoming — and where the civilization stands
  with it, a civilization's account of ours there and how many connections
  the civilization has open to it: `as <subject> · 2 connections`),
  and a dot, filled exactly while the node is bright on the board and a
  ring while it is not
  (see [Live state](#live-state-gridlivets)).

### Tabs by kind

| Kind | Logs | Template | Filesystem | Console | Frontend | Database | Civilization |
|---|---|---|---|---|---|---|---|
| Agent | yes | yes | yes | yes | — | each compartment that exists | — |
| Tool | yes | yes | yes | yes | when its image declares one | each compartment that exists | — |
| Account (and admin) | yes | — | — | — | — | — | — |
| Provider | — | — | — | — | — | — | — |
| civilization | — | — | — | — | — | — | yes |

- The tab bar always shows, even for a node with one tab (an account's
  logs).
- **A provider's tab** is **capacity**: it has no log, files or
  container of its own here. It shows what this civilization could still use
  on that provider right now, a row each for images, container
  memory and container disk. Container disk is the room a
  container's own disk comes out of.
  - The amounts follow the provider: the civilization asks it every ten
    seconds, and at once after anything that changes them, and the tab
    changes as the answer does. Nothing is reloaded.
  - A row the provider does not offer says **Not offered**.
  - A provider that is not connected says **Not connected**; one that
    has not answered yet says it is waiting.
  - The provider reports what is free, never a total, so there are no
    bars and no percentages.
  - The amounts can be selected and copied.
- **A civilization's tab** holds one button, **Open <name>**, which opens
  that civilization in a tab of the window (see
  [Civilization tabs](#civilization-tabs)).
- A tab starts reading the first time it is shown, and keeps running
  until the sheet closes, so switching back finds it current.
- The tab you last chose is remembered, and the next node opens on it
  if it has it.

---

## The database tabs

`sheet/compartments.ts`, `sheet/database.ts`, `src-tauri/src/compartment.rs`

An agent or a tool reaches up to three Postgres compartments, each a
database of its own: its own (**db · instance**; a tool nobody in
particular owns has none), its template's (**db · template**), and its
image's (**db · image**). A tab shows for each that exists.

- **Live:** the sheet follows the civilization's list of them while it is
  open. A compartment made (its program first used its database) gets
  its tab at once; one deleted loses it. The sheet stays on the tab you
  are on: a compartment deleted while its tab is on screen says so, and
  its tab goes once you leave it.
- **The head** names the compartment, its database, what shares it (a
  template's is shared by every container of that template, an image's
  by every container of that image), and how the connection stands.
- **The tree** shows every schema but Postgres's own, each opening to its
  tables and views with their estimated rows, each opening to its columns
  with their types. **refresh** reads it again. Pressing a table's name
  runs its first 100 rows, each long value cut to 2000 characters in the
  database, before it is sent (the query says so; `SELECT *` has them
  whole): a value can be megabytes.
- **The editor** is CodeMirror, SQL in Postgres's dialect, completing
  the tree's schemas, tables and columns. **Ctrl+Enter** or **Run** runs
  what is selected, or else all of it, as one statement.
- **The answer** is a table: each column's name over its type, NULL a dim
  `null`, numbers to the right; the command, how many rows and how long it
  took above it; at most the first 1000 rows. An error is the database's
  own words, and puts the cursor where it points. A value over 100,000
  characters is cut, and says so. A query asked for while one runs runs
  next.
- **Read-only:** every statement runs in a read-only transaction that is
  then rolled back, so nothing is ever changed. A statement runs for at
  most 60 seconds; **Stop** ends one sooner.
- **Permission:** listing a container's compartments, and connecting to
  one, each need their grant; an account without them sees no database
  tabs, or is told it may not connect.

---

## The logs tab

`sheet/log.ts`, `sheet/fold.ts`, `sheet/tool_fold.ts`

The log opens on its newest 25 entries and is then followed live.
Older entries are loaded 25 at a time as you scroll up.

### An agent's log

- **Messages:** the conversation as messages. The assistant's text
  joins into one message per turn, and an image breaks it.
- **Text:** rendered as Markdown. Reasoning is folded away under its
  own heading.
- **Tool calls:** each is a card of its own kind, closed until
  opened: a wrench, dim while the call runs, grey once answered, red
  when it failed; the tool's name, its server's prefix dimmed; and a
  line of what was asked and, once answered, what came back. Opened, its
  arguments and its result. A result that comes only after the agent
  went inactive is not put in the call's card: it stands alone.
- **JSON** — a call's arguments, a structured result, a command's
  request, an error — is coloured wherever a log shows it: keys,
  strings, numbers, `true`/`false`/`null` and the punctuation each in
  a colour of their own. Inside a failed call's response or a failed
  message it is all red, as the words beside it are.
- **Senders:** user parts are grouped per sender and labelled with who
  sent them (an account, another agent or a tool). A user part with no
  sender on record is drawn the same way, labelled *anonymous* in
  italics.
- **Sections:** commands, errors and notifications each come as a
  section: a run of one kind within one stretch of time, with when it
  began at its head. Anything else drawn, or a quiet of more than five
  minutes, starts another; a run of the agent starting and stopping
  does not.
  - **Commands:** every request the agent's container put to the
    civilization, a card each with a prompt (`>_`): grey when the civilization let
    it through, red when it refused.
  - **Errors:** on the theme's danger colours, a card each, saying the
    error in a line; opened, the whole of it. The same error kept many
    times in a row is one card, `×N` at its end, the count rising live
    as it happens again; its time is the first. A run that ended
    unexpectedly is one too.
  - **Notifications:** the agent loop's own word on its run, in the
    theme's yellow, a card each with a bell, closed until opened, showing its
    first line; red when fatal.
- **Refusals:** the model's refusals are shown in red.
- **Structured decisions:** a section of their own in a muted green,
  each decision a card with a rank: who asked and the first line of
  what was asked, closed; opened, the content and each question, and
  the agent's answers beneath once they come, however many decisions
  it is answering at once. Answers to no decision shown stand alone in
  the section. The world sends chat only; it has no way to put a
  decision.

### Messaging an agent

`sheet/composer.ts`, `sheet/attach.ts`, `sheet/outbox.ts`

- **Writing:** an agent's log has a box under it. Enter sends;
  Shift+Enter starts a new line.
- **Files:** **Attach** adds files, any number; pasting a file, such as a
  screenshot, attaches it too. Each shows as a chip — an image as a
  thumbnail, a sound as "sound ·" and its name, anything else as
  "file ·" and its name — with ✕ to take it off.
- **What is sent:** the text first, then the files in the order they
  were attached. A file is known by its bytes, not its name, and goes
  as an image, a sound, or a file.
- **Waiting:** a message sent waits greyed at the bottom of the log
  until the log shows it — a part an account sent whose text matches
  the message's first text (or, with no text, its first block) — and
  is then gone from there, shown in the log itself. Delivery is not
  shown. Once sent, it cannot be taken back.
- **Failing:** a message the civilization refuses stays in red with why,
  until it is clicked.
- **Kept:** closing or swapping the sheet neither withdraws nor loses a
  message; it shows again when the agent's sheet next opens.
- **What the agent takes:** a message carrying an image, audio or a
  file the agent's image says it does not take is refused by the
  civilization before it is sent, and so is any message to an agent whose
  image does not chat. It stays in red, saying which.
- **Permission:** the account needs the grant to message the agent.

### A tool's log

- **Callers:** every call and resource read routed into the tool, as a
  card per request with its answer, grouped by caller.
- **Notifications:** shown under the caller whose session they arrived
  on.
- **Commands:** every request the tool's own container put to the
  civilization, marked allowed or refused, as a section.
- **Errors:** as a section on the danger colours, as an agent's are.

### An account's log

Every request the account put to the civilization, marked allowed or
refused, in sections by stretch of time, each with when it began.

### Scrolling

- The log opens at the bottom and stays there as new entries arrive.
- A log shorter than the sheet starts at the top, under the tabs.
- Scroll up and the view holds still while entries keep arriving
  below.
- Scroll back to the bottom and it follows again.
- While the first entries are still loading, the log cannot be
  scrolled, so it always lands at the bottom.
- **Scroll to the top** to load the 25 entries before the ones shown.
  A line at the top says they are loading. What you were reading stays
  where it was.
- **One load at a time.** Scrolling while a load is under way asks for
  nothing more; scroll up again once it has arrived.
- A log too short to fill the sheet loads older entries by itself
  until the sheet is full or the log's start is reached.
- If a load fails, the line says so and the next scroll to the top
  tries again. Entries arriving live are not affected.
- Entries the sheet has no use for (an agent or a tool going active, a
  tool going inactive) are never loaded. An agent going inactive is,
  though nothing is drawn for it, since it ends the agent's tool calls:
  so each 25 of an agent's may show a few less.
- Loading older entries closes any tool-call card you had opened.

---

## The template tab

An agent's or a tool's sheet has it, after **logs** and before
**filesystem** (`sheet/template.ts`).

- **Its head** says whether it is an agent's template or a tool's, and
  the template's id in full. The head stays put while the template
  under it scrolls. The id is not inside the JSON: it is the hash of
  the template, and no member of it.
- It shows the template the agent or the tool was made from, as JSON:
  its image, its arguments and every other member it was made with.
  One member a line, indented, and a long line wraps under its own
  indent. Keys, strings, numbers, `true`/`false`/`null` and the
  punctuation are each in a colour of their own, as JSON is
  everywhere a sheet shows it.
- It is read once, when the tab is first shown. A template never
  changes: its id is the hash of what it holds.
- **The arguments are shown, whatever they hold**, a credential among
  them where the template carries one.
- An account that may read the template and not its arguments is
  shown it without them, and a line says so.
- The text can be selected and copied.

---

## The filesystem tab

`sheet/files.ts`, `sheet/filetree.ts`

### The tree

- **Columns:** name, size, created, modified. Directories come first at
  every level, shown as `name/`. Symbolic links show as
  `name → target`.
- **Sorting:** click a column header to sort by it ascending, again for
  descending, again to stop. Missing values show as `—` and sort last.
- **Folders:** click a directory to open or close it. What is open
  stays open through every change. An open empty directory says
  "empty".
- **Live changes:** a file or directory that changes glows briefly. A closed directory glows for changes inside it.
- **Possibly stale:** a part of a container the civilization cannot watch is
  dimmed, with a tooltip saying it may be stale.
- **Selection:** clicking or right-clicking a row selects it, like a
  file manager. One row at a time, highlighted more strongly than the
  hover light (a selected row does not change on hover). Clicking empty
  space clears the selection.

### Containers (agents, tools)

- **Live:** the whole container's filesystem is watched, and updates
  live.
- **Starting it:** opening an agent's or tool's filesystem starts its
  container if it is stopped.
- **Keeping it up:** an open filesystem tab keeps the container running.
  The idle timer only starts once no file tree is open and no upload or
  download is in progress.
- **When it stops:** the tab says "the container stopped" and keeps the
  last tree.
- **Gone:** a tool that is on record no more says "not found".

### Download

1. Right-click a row and choose **Download** (or **Download folder** on
   a directory).
2. The system dialog asks where to save. A folder is saved as a new
   folder of its own name, and is refused if one is already there.
3. The transfer shows in the transfers panel.

### Upload

- Drag files or folders from your desktop onto the tree.
- **Where they land:** the directory under the pointer, a file's own
  directory, or the root on empty space. The target directory and its
  open contents light up, and a banner says where they will land.
- Files of the same name are replaced.
- The tree updates by itself.

### The transfers panel (`sheet/strip.ts`)

- It stands at the bottom right of the window, above the sheet, and
  stays after the sheet closes.
- **Each transfer:** its direction and name, a progress bar when the
  total is known, and the bytes moved.
- **✕** stops a running transfer, or dismisses a finished one.
- **Results:** a finished transfer says so and leaves after a few
  seconds. A failed one says why and stays until dismissed.

### How transfers work (`src-tauri/src/transfer.rs`)

- The app's own Rust moves the bytes between your disk and the civilization,
  over the page's connection. They never pass through the page.
- **Memory stays flat, however large the file.** Files move in pieces
  of at most 64 KiB, and every hop holds at most 64 pieces ahead (the
  wire's flow control).
- Stopping a transfer tells the civilization at once.

---

## The frontend tab

`sheet/frontend.ts`, `src-tauri/src/frontend.rs`, `src-tauri/src/theme.rs`

- **What it is.** The web page a tool's own program
  serves, beneath
  `/frontend`, shown in a frame filling the sheet: every page, form,
  stream and live connection (WebSocket) it uses works as on any
  website.
- **Which ones.** A tool
  whose image's `DIVERGE.md` says `"frontend": true`. Others have no
  frontend tab, and an agent never has one. At the registry, `diverge/messenger` is one: its frontend
  is where a person reads and writes its conversations.
- **How it reaches the program.** The app's Rust serves the frame from
  an address of its own on this machine (`127.0.0.1`, a new port for
  every tab), and sends every request the page makes to the program
  through the civilization. Nothing passes through the world's page.
- **Who you are to it.** Every request is stamped by the civilization with
  the account the world is signed in as; the program reads it, and
  nothing the page sends can pass for it.
- **Frontends are kept apart.** Each frontend is a web origin of its
  own, so one page cannot read another's cookies or storage, nor reach
  into the world.
- **Only the frame gets in.** The address answers only requests from
  the frame itself (or programs on this machine, which could reach the
  civilization as you anyway); another website in a browser is refused.
- **↻** loads the frontend again from its start.
- **Your theme, if the page wants it.** The app answers two addresses
  on every frontend itself: `/diverge/theme.css` (the shared theme) and
  `/diverge/theme.js` (which asks the app which theme you have on, and
  follows it when it changes). A page that loads them takes the theme's
  colours, sizes and square edges; one that doesn't keeps its own look.
  The frame round a page is the app's; the page is its maker's.
- **Copying.** A frontend may put text on your clipboard, so its copy
  buttons work.
- **Pasting.** A frontend cannot read your clipboard itself, but one
  that asks the app for it is told its text: when it asks, whenever you
  come back to the app's window, and whenever the pointer enters the
  frame. A remote desktop in a frame uses this so that a paste from a
  menu inside it has what you copied outside. **Any frontend may ask,
  and none is asked about**: while its tab is open, a tool's page can
  learn what you last copied. Text only, up to 1 MiB; a page that never
  asks is never told.
- **Links that open a new window** — a link with a target, or
  `window.open` — open in your own browser when they are `http` or
  `https`, and open nothing otherwise. The app never makes a second
  window.
- **Starting it.** Opening a tool's frontend starts its container if
  it is stopped. One that cannot be started says so in the frame.
- **Keeping it up.** While a request or a live connection of the
  frontend is open, it keeps the container running.
- **Closing it.** Closing the sheet, opening another node, the node
  being deleted, or reloading the page ends the frontend: every
  connection it had open is closed, so it holds the container up no
  more. Switching to another tab of the same sheet keeps it.

## The console tab

`sheet/console.ts`

- **A real terminal.** One interactive shell in the container (`bash`,
  or `sh` where there is no bash), drawn by xterm: colours, cursor
  movement and full-screen programs work. `cd`, variables and running
  programs carry on from one command to the next, because it is one
  shell.
- **Starting it:** the shell opens the first time the tab is shown,
  starting the container if it is stopped;
  it keeps the container running while it is open.
- **Typing:** keys and pastes go straight to the shell, in order, even
  while it is printing.
- **Size:** the terminal fills the sheet; resizing the sheet or the
  window tells the shell its new size.
- **Switching tabs** keeps the shell; closing the sheet or opening
  another node kills it.
- **When it ends:** the tab says how (`exited 0`, killed by a signal,
  not found, forbidden, the container stopped), and any key opens a new
  shell.
- **Permission:** the account needs the `exec` grant over the node.

---

## Behind the scenes

- **The civilization is followed.** The world keeps the civilization's eight lists
  open for as long as it runs (`world/live.ts`), and redraws from them
  whenever one changes, at most once a frame. It waits until every list
  has been read whole once. A list that drops is opened again 5 seconds
  later, and anything deleted while it was closed is taken off the
  board when it comes back. Every civilization tab keeps its own eight, and
  a tab not shown keeps them open too.
- **Home's requests are unchanged.** A request at Home carries no
  `relay`; one in a civilization's tab carries the route to it.
- **The outliner's counts are live**, as the board is.
- **Reconnecting.** The connection is held by the app's Rust and redials
  by itself as the viewer's `redial` setting says.
- **A civilization chosen at start.** The viewer keeps its own list of civilizations,
  each with accounts, as the CLI does. A start dials the default civilization
  as its default account, or the ones `--civilization` and `--account` name.
- **The title names the civilization.** The window's title is `Diverge Viewer —
  <civilization name>`.
- **One viewer per root, started and stopped by the CLI.** `diverge
  viewer start` opens it and `diverge viewer stop` closes it. A second
  start on the same root is refused, and a viewer setting is not written
  while it runs.
- **Nothing is saved.** The app keeps no files of its own.

## Limits

These are the gaps as they stand:

- **Opening a file** in place is not possible: files can be browsed,
  downloaded and uploaded, but not viewed in the app.
- **Attaching by dragging** is not possible in the log: use **Attach**
  or paste. A file is sent whole, inside the one message, however large.
- **One console per sheet.** A shell lives only while its node's sheet
  is open; there is no reattaching to an earlier one.
- **Desktop only.** Downloading and uploading need a desktop window.
