---
summary: 'What an image is at revision 1.1.4: the files an image holds, the HTTP server its program is, what the container proxy asks of that server, and what the program asks of the container proxy; an image conforms if, and only if, it satisfies every requirement of this part that applies to an image of its type.'
---

This part of the specification defines what an image is. It is the
sole normative statement, at this revision, of what an image holds
and of how the program an image runs and the container proxy beside
it deal with each other. An image conforms to this part if, and only
if, it satisfies every requirement this part states of an image of
its type.

## The subject

- **The image.** An **image** is an OCI image from which a provider
  runs a container. An image is identified by its manifest digest and
  by nothing else.
- **The type.** Every image is of exactly one of two types. An
  **agent image** is an image whose [document](02_Document/) states
  the `type` `agent`. A **tool image** is an image whose document
  states the `type` `tool`. No image is of both types, and no image
  is of neither.
- **The container.** A **container** is one running instance of an
  image. An **agent container** is a container of an agent image. A
  **tool container** is a container of a tool image.
- **The program.** The **program** is the process that the image's
  entrypoint starts in the container, together with every process it
  starts. This part uses the word for nothing else.
- **The proxy.** The **proxy** is the container proxy: the one
  program a provider places beside the entrypoint of every container
  it runs, as [Container Proxy](../01_Provider/07_Container%20Proxy/)
  provides. The image does not hold the proxy.
- **The provider and the caller.** The **provider** is the party that
  runs the container. The **caller** is the party at whose direction
  the provider runs it. Both words have the meaning the
  [Provider](../01_Provider/01_Overview/) part gives them.

The program and the proxy deal with each other in two directions, and
in no other way.

1. **The proxy dials the program.** The program is exactly one HTTP
   server on the loopback of the container. The proxy sends it
   requests, and the program answers them.
   [Program](04_Program/) defines that server and the request every
   program answers. [Agent](06_Agent/) and [Tool](07_Tool/) define
   the requests that the program of each type answers besides.
2. **The program dials the proxy.** The proxy listens on the loopback
   of the container, and the program may open connections to it.
   [Proxy](05_Proxy/) defines what the proxy offers.

## What binds

- **The image is bound.** Every sentence of this part that states
  what an image holds, or what the program does, does not do,
  answers, sends, listens on, binds, accepts or refuses, is a
  requirement on the image.
- **The provider is bound.** Every sentence of this part that states
  what the proxy does, does not do, sends, answers, relays or refuses
  is a requirement on the provider that places the proxy in the
  container, and states what the program is entitled to rely on.
- **The caller is not bound.** This part imposes no requirement on a
  caller. A sentence that states what a caller does states the input
  the program is served.
- **By type.** A requirement stated of an agent image binds an agent
  image and no tool image. A requirement stated of a tool image
  binds a tool image and no agent image. A requirement stated of an
  image, or of the program, without a type binds both.
- **Silence.** A matter this part does not state is not prescribed.
  Where this part states that a matter is not prescribed, the matter
  is reserved to the party this part names, and to the image where it
  names none.
- **Precedence.** Where a page of this part conflicts with a file it
  includes, the page governs. Where a page of this part conflicts
  with a page of the [Provider](../01_Provider/) part as to what a
  provider's server sends or does on a connection, the page of the
  Provider part governs.
- **Remarks.** A paragraph that begins with **Remark.** is
  descriptive. It imposes no requirement and grants no permission.

## The sections

| Section | Defines |
|---------|---------|
| [Image](01_Image/) | the image as a whole: its type, the directory `/.diverge`, the program, the ports and the paths that are the proxy's, and the life of a container |
| [Document](02_Document/) | the file `/.diverge/DIVERGE.md`, which every image holds: its form, every member of each type, and its size |
| [Icons](03_Icons/) | the three icon files an image may hold: their names, their sizes, and what makes each valid |
| [Program](04_Program/) | the program's HTTP server: its address, its only caller, the form of a refusal, and the registration every program answers, what a tool is made from and how an agent comes to have one, and the authorizers that decide which requests of the civilization a program is served |
| [Proxy](05_Proxy/) | what the proxy offers the program: an MCP server, the civilization, a run of the program's own, and Postgres |
| [Agent](06_Agent/) | what an agent image is besides: the two requests of the loop, the stream of chunks, the structured decision, what its `mode` determines, and the run it asks for itself |
| [Tool](07_Tool/) | what a tool image is besides: its MCP server, its frontend, its API, its answers as an authorizer, and what its `mode` and its `scope` determine |

## Not defined

- **The civilization protocol.** The frames that cross the connection at
  [`/civilization`](05_Proxy/02_Civilization/) above the Frames layer,
  among them the path and the body of every request that an
  [authorizer](04_Program/03_Authorizers/) is asked about,
  are defined by the `civilization` module of the reference crate,
  [`diverge-sdk`](https://docs.rs/diverge-sdk). This revision of the
  specification does not define them.
- **The means of deployment.** How a provider runs a container, on
  what operating system and through what runtime, is not prescribed,
  as the [Provider](../01_Provider/09_Endpoints/01_containers.agents.run/)
  part provides.
- **What the program is made of.** The language, the libraries and
  the internal structure of the program are not prescribed.
