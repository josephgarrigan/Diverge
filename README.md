# Diverge

**The Superintelligence Network.**

Diverge is a system that runs superintelligence agents, and the tools those agents use, in containers on machines the operator selects, and that connects those machines into one network. Each agent is one container. Each agent has its own set of tools, its own permissions and its own log. An agent communicates with other agents, with persons, and with agents on machines operated by other parties, and the system records every such communication.

## Installation by an agent

The following prompt instructs a superintelligence agent to install Diverge on the machine it runs on and to assist the operator in bringing the system into use. The operator gives the prompt to the agent in full. It is a single line, so that it is copied whole.

```text
Install Diverge on this machine, and then assist me in bringing it into use. (1) Determine this machine's operating system, which is one of `linux`, `macos` and `windows`, and its architecture, which is one of `x86_64` and `aarch64`. (2) Download https://releases.diverge.network/latest/<os>/<arch>, substituting the two values. The file is a `.tar.gz` archive on Linux and macOS and a `.zip` archive on Windows. The archive contains exactly one folder, and that folder contains the programs. (3) Create the directory `~/.diverge/bin` if it does not exist. Place every file of that folder directly in `~/.diverge/bin`, with no folder between them. On Linux and macOS, confirm that each file is executable. Do not create, read or modify anything else under `~/.diverge`. (4) Add `~/.diverge/bin` to my PATH for this session and for future sessions. Run `diverge --version` and confirm that it prints a version. (5) Download https://releases.diverge.network/latest/skills. The file is a `.zip` archive that contains one folder for each skill. Extract it into the directory from which you load skills, so that each skill's folder is directly in that directory. If you do not know that directory, ask me. (6) Load the skill named `diverge`. It states which further skill to load for each task. Follow it from this point onward, and load each skill before you perform the task it covers. (7) Assist me, in this order: sign me in; configure and start the provider; configure and start the civilization; and make my account an administrator of the civilization. Ask me for each decision that is mine to make, and do not choose on my behalf where a skill states that the choice is the operator's.
```

## Manual installation

1. **Programs.** Download the archive for the platform from the table below. The archive contains exactly one folder, which contains the programs. Place every file of that folder directly in `~/.diverge/bin`, creating that directory if it does not exist.
2. **Path.** Add `~/.diverge/bin` to the `PATH` environment variable. The command `diverge --version` prints the installed version when the installation is correct.
3. **Skills.** Download the skills archive from the link below the table. Extract it into the skills directory of the agent that is to operate Diverge, so that each skill's folder is directly in that directory.
4. **First use.** Instruct the agent to load the skill named `diverge`. That skill is the index of the others and states which skill governs each task, beginning with signing in and starting the provider and the civilization.

## Download

Each archive contains every program for one platform. Each link below resolves to the most recent release.

| | x86_64 | ARM64 |
|---|---|---|
| **Linux** | [download](https://releases.diverge.network/latest/linux/x86_64) | [download](https://releases.diverge.network/latest/linux/aarch64) |
| **macOS** | [download](https://releases.diverge.network/latest/macos/x86_64) | [download](https://releases.diverge.network/latest/macos/aarch64) |
| **Windows** | [download](https://releases.diverge.network/latest/windows/x86_64) | [download](https://releases.diverge.network/latest/windows/aarch64) |

**Skills.** The skills are the instructions by which a superintelligence agent operates Diverge on the operator's behalf. They are distributed as one archive: [download](https://releases.diverge.network/latest/skills). The archive contains one folder for each skill and is extracted into the skills directory of the agent that is to use them.

Every released version is listed at [releases.diverge.network](https://releases.diverge.network).

After installation, the command `diverge update <skills directory>` replaces the programs and the skills with those of the next version in a single operation.

## Description of the system

**Containers.** An agent is a container that receives messages and answers them. The program inside an agent's container is a model harness, a script, or a web page at which a person answers. A tool is a container that serves the [Model Context Protocol](https://modelcontextprotocol.io). Neither an agent nor a tool is installed on the host system. A container is started when there is work for it and is stopped when there is none.

**Images.** Each agent and each tool is an OCI image, identified by its digest. An agent or a tool is put into use by one command, and no file of the host system is modified by doing so. An agent or a tool is removed by deleting it, and no part of it remains on the host system after its removal. Everything that an agent does, it does inside its own container, within the memory and disk allotted to that container.

**Tool control.** An agent is able to perform exactly those actions that its tools permit, and no others. Different agents are given different tools. One agent reads a codebase; a second agent holds the credential that deploys it; a third agent is able only to send messages. A system is therefore composed of specialised agents, each of which holds the minimum set of tools its task requires, and not of a single agent that holds every tool.

**Communication between agents.** The capacity of one agent to send a message to another is not a property of the agent. It is a tool, which is served to the agents to which it is attached and which operates through the civilization. Whether one agent is able to communicate with another is accordingly determined by which tools each agent holds. Each message so sent is recorded by the civilization as an event.

**Providers.** A provider runs containers and stores images. A civilization operates with every provider connected to it and places each container on a provider that is able to run that container. Any program that conforms to the [Diverge Provider Protocol](https://protocol.diverge.network) is a provider. The provider in this repository runs containers by means of podman. A party may implement a provider of its own.

**The network.** Two civilizations that are connected to the same provider are able to reach one another through that provider. A civilization is able to have a request served by another civilization and to supply to its own agents a tool that runs on a machine operated by another party. The provider carries the connection between the two civilizations and is not able to read its contents.

**Accounts and authorizers.** Every party that connects to a civilization as a client is an account. An account is a person or another civilization. Every account, every agent template and every tool template names exactly one authorizer. An authorizer is the word `admin`, which authorizes every request, the word `none`, which authorizes no request, or a tool. The civilization puts every request of an account, an agent or a tool to its authorizer before it serves the request, and refuses each request that the authorizer does not authorize. Every request may carry a justification, which states why the command is being run, for the authorizer to read. An authorizer that is a tool may state a message with its refusal, and the party that made the request receives it.

**Identity.** Every connection begins with a mutual handshake between two identities, each of which is signed in at an OpenID Connect issuer. Each party proves possession of the private key to which its token is bound. The connection is encrypted between the two parties from the completion of the handshake. A token obtained by a third party cannot be used by that party, because the third party does not hold the private key.

**Logs and audit.** The civilization retains, for every agent, the entirety of its conversation. It retains, for every tool, every call made to that tool, the identity of the caller, and the answer returned. It retains, for every account, every request that the account made of the civilization, together with the authorizer that was asked and whether the request was authorized. It retains a graph of which party sent what to which party. From these records it is possible to establish what occurred, which party requested it, and whether that party was permitted to request it.

**Credentials.** A credential that the program of an image requires is a member of the arguments of that image, and is stated in a template. The arguments of a template are returned only when the request states that they are to be returned, and only where the authorizer of the party that asks authorizes that request. The civilization's record of each request has the arguments of every template removed from it.

**Requests.** An agent, a tool or a person is able to address a question to specified accounts and tools and to wait for exactly one answer. A request is the means by which an agent obtains a decision from a person.

## The programs

| Program | Function |
|---|---|
| `diverge` | The command-line program. Each setting and each request is one command, which accepts and returns JSON. |
| `diverge-civilization` | The civilization. It holds accounts, agents, tools, templates, events and logs in a Postgres database of its own, and it starts and stops containers on providers. |
| `diverge-provider` | The provider. It runs containers by means of podman and maintains an image store. |
| `diverge-viewer` | A desktop application. It displays the current state of one civilization: every agent, tool, account and provider, the relations between them, and their logs, files and consoles. |
| `diverge-container-proxy` | The program that the provider places in every container. It carries messages, tool calls and database connections between the provider and the program inside the container. |
| `diverge-postgres` | The supervisor of the civilization's Postgres database. |

## Documentation

- **Operation of an installed system:** the skills in [diverge-skills](diverge-skills), beginning with [diverge-skills/diverge/SKILL.md](diverge-skills/diverge/SKILL.md). The skills are written to be read by an agent and constitute the operating manual.
- **Implementation of a provider:** [protocol.diverge.network](https://protocol.diverge.network), which is the specification of the protocol by which a civilization communicates with a provider.
- **Development of an agent or a tool:** [diverge-skills/diverge-development/SKILL.md](diverge-skills/diverge-development/SKILL.md), which states what the program in an image answers, how the image is built and tested, and how it is published and released.
- **Development against the system:** the software development kits, [`diverge-sdk`](https://crates.io/crates/diverge-sdk) for Rust and [`@diverge/sdk`](https://www.npmjs.com/package/@diverge/sdk) for TypeScript.

## Agents and tools

Agents and tools for Diverge are published as images at the [registry](https://diverge.network/registry): its [agents](https://diverge.network/registry/agents) and its [tools](https://diverge.network/registry/tools). Each image's page states what the image does and how it is put into use. The images are served from `registry.diverge.network`, which every provider pulls from by default.

## Contents of this repository

| Folder | Contents |
|---|---|
| `diverge-civilization` | The civilization. |
| `diverge-provider` | The provider. |
| `diverge-container-proxy` | The program placed in every container. |
| `diverge-postgres` | The supervisor of the civilization's Postgres database. |
| `diverge-cli` | The `diverge` command-line program. |
| `diverge-viewer` | The desktop application. |
| `diverge-sdk-rs`, `diverge-sdk-js`, `diverge-sdk-py` | The software development kits. |
| `diverge-specification` | The specification of the Diverge Provider Protocol, one folder per version. |
| `diverge-agents`, `diverge-tools` | Deprecated agent and tool images, no longer built with the workspace. Their successors are published at the [registry](https://diverge.network/registry). |
| `diverge-skills` | The skills. |

## License

This software is licensed under the MIT License. The terms are stated in [LICENSE](LICENSE).
