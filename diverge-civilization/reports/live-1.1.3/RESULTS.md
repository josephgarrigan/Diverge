# Live test of 1.1.3: results

What `PLAN.md` set out was run on a Linux test host, against a provider, two civilizations that record each other and, for some checks, a second provider, with agents and tools made for the purpose. The checks are numbered as in `EDGE_LIFECYCLE_LOGS.md` (L), `EDGE_RECORDS_ACCESS.md` (R) and `EDGE_PROVIDER_WIRE.md` (P).

Every fix is on `1-1-13-bug-fixes`, each a commit that says what was wrong. All were built and run on the test host.

## Outcome

- Every check passes on the last build, or is listed below as not run or as a behaviour left as it is.
- The lifecycle, log, record, access and relay checks were run a second time on the last builds, and pass. Seven of them (L15, L17, L28, R44, R46, R51, R57) first failed for faults of the checks, which waited fixed times or compared the wrong text, and pass corrected.

## The worst that was found, all fixed

| What | Commit subject |
|---|---|
| A relayed request with a repeated key skipped the authorizer and the command log | `a request that is no request is never relayed…` |
| A link in an image's `/.diverge` could be followed on the host | `a link in an image's /.diverge is never followed on the host…` |
| A container whose caller left while it started was never stopped | `a container whose caller left while it was starting is stopped…` |
| One provider that did not answer held up the exposures of all | `a provider that does not answer holds up its own exposures…` |
| The image cache was never trimmed | `the image cache makes room again…` |
| 50,000 small requests at once took 8.2 GB; now 0.65 GB | `a request takes the memory its own handler needs…` |
| An answer cut off by its container's stop was told as whole | `an answer cut off by its container stopping is told as broken off…` |

## Known, and left as it is

1. **Numbers of more than about 17 digits are changed.** `serde_json::Value` holds a number as `f64`. Measured: in a template's `arguments` as read back and as the program gets them, and in a tool call's arguments, both delivered and logged. An authorizer's copy of a request, and the command log, are made the same way. `RawValue` would keep them; it changes public types of the SDK.
2. **A network that drops packets silently** is noticed after about 195 s when nothing is in flight, and after the kernel's own 15 minutes or so when something is.
3. **For 2 to 4 s after a program crashes**, a new request to it is answered with an error: the end of a container is known only once podman has told it.
4. **Many starts at once wait in turn** on podman's store, about 2 s each on a host with spinning disks.
5. **Two providers on one host** share podman's run directory and break each other's starts. This is not supported.
6. **A file tree of more than 64 MiB** cannot be answered: 700,000 files took 57 MB.
7. **Unknown members** are ignored in some bodies and refused in others.
8. **A crash loses the command-log entry** of a request still waiting for its authorizer.
9. **A power loss while podman makes a container** may leave a half-made record that keeps its image undeletable.
10. **When several providers refuse a start**, only the last one's reason is told.
11. Podman's own list of an image's former names grows by one for each start of the provider.
12. After a flood, the memory freed stays with the process: it is in use again by the next flood, and is no leak (1 MiB live).

## Not run

- P16, a publish with refusals: needs a registry of its own. P23, an image for another platform: the image was not in a Store. P31 and P101.
- L67, L68, L69 and L77.
- R18 was not truly tested, and R68 only in part.
- macOS and Windows providers, and the viewer, were not part of this.
