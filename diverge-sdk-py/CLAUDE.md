# diverge-sdk-py

The Diverge SDK for Python, published as `diverge-sdk`, imported as
`diverge_sdk`. It is the mirror of `diverge-sdk-rs` (normative) and of
`diverge-sdk-js` (its JSON-form decisions already made): the same module
tree, the same names, the same bytes on the wire.

## Build and check

From `diverge-sdk-py/`: the local environment is `.venv` (made with
`py -3.13 -m venv .venv`, ignored by git, dependencies installed by
`pip install` at the versions in `pyproject.toml`, plus `pyright` and
`build`). Check with `.venv/Scripts/python -m pyright` (strict, from
`pyproject.toml`); build with `.venv/Scripts/python -m build`. Parity
with the Rust is `python ../scripts/parity.py --lang py [prefix] [v]`.

## Module path is import path

`src/diverge_sdk/` is the Rust crate's `src/` tree. A Rust `pub mod x`
is a subpackage or submodule `x`; a Rust `mod x; pub use x::*;` is a
file `x.py` flattened into its package's `__init__.py` with
`from .x import *`. Every leaf module states `__all__`, so a flattening
import carries the module's own names and nothing it imported.

A package's own subpackages and submodules are loaded lazily, so
`import diverge_sdk` does not build every model of every protocol:

```python
"""The package's docstring: the Rust mod.rs's doc."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

from .frame import *  # flattened files, if any

if TYPE_CHECKING:
    from . import client as client, server as server

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ("client", "server"))
```

The `__getattr__` is hidden from the type checker on purpose: a
module-level `__getattr__` makes every name of the package look present
to pyright, so a wrong relative-import depth would type-check and fail
only at run time. Hidden, the children are what the `TYPE_CHECKING`
import names, and nothing else.

A consumer writes `diverge_sdk.civilization.endpoints.info.client.execute(...)`
or imports the module it wants.

## A Rust type is a pydantic model

Every struct and enum that crosses the wire is a pydantic v2 type under
the Rust's name, in the Rust's member order. The model states the JSON
FORM of the type, what serde writes, never the wire bytes.

- A struct is a class of `diverge_sdk._model.Model` (unknown members
  ignored, as serde does) or `diverge_sdk._model.Strict` (unknown members
  refused: `deny_unknown_fields`).
- `Option<T>` that serde writes as `null` is `T | None` with no default
  unless serde has one (`#[serde(default)]` is `= None`). `Option<T>`
  with `skip_serializing_if = "Option::is_none"` is
  `T | None = Field(default=None, exclude_if=is_none)`.
- A `Vec` or map skipped when empty is `Field(default_factory=list,
  exclude_if=is_empty)`; one written always has no default unless serde
  has one.
- A member whose name is a Python keyword or a builtin that would shadow
  something used is renamed with `Field(alias="<wire name>")`; models
  serialize by alias and validate by name or alias.
- An externally tagged enum (`rename_all` alone) is a union: each data
  variant a `Strict` model of one member named as the variant
  (`class Found(Strict): found: Agent`), each unit variant a
  `Literal["not_found"]`. The union is a type alias under the Rust name,
  with a module-level `TypeAdapter`:
  `Frame = Found | Literal["not_found", "unauthorized"] | UnauthorizedWithError | Error`,
  `FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)`. Variant model class
  names are the variant's own; where one would collide with an imported
  type, suffix the variant class with `Variant`.
- An internally tagged enum (`tag = "x"`) is a discriminated union on
  `x`, each variant a `Model` with `x: Literal[...]`.
- An untagged enum with `deny_unknown_fields` is a union of `Strict`
  models in declaration order (pydantic's left-to-right mode where the
  order matters: `Field(union_mode="left_to_right")`).
- `flatten` puts the members in the parent (inheritance or repetition);
  a flattened tagged enum is a union of the parent extended per variant.
- A `transparent` newtype is the inner type, named by a type alias.
- `u64` and the other unsigned integers are `int` with `ge=0` (and `le`
  where the width matters); `DateTime<Utc>` is `datetime` (aware, UTC);
  `serde_json::Value` is `diverge_sdk.shared.error.JsonValue`;
  `IpAddr` is `ipaddress.IPv4Address | ipaddress.IPv6Address` serialized
  as text; `IndexMap<String, String>` is `dict[str, str]`.
- A generic Rust type is a generic model, or a function of its
  parameters, as the TS SDK made it.
- A rule across members is a `model_validator` whose message names it.
- `bytes` on the wire inside JSON are what serde writes them as
  (base64 text where the Rust uses a base64 helper).

## MCP's shapes are MCP's

Where the Rust uses rmcp, this package uses `mcp_types` (the official
MCP SDK's types alone), imported where used and never renamed. They
serialize with `by_alias=True, exclude_none=True`, as rmcp skips its
`None`s. What this SDK adds to MCP is `shared.mcp`, as in the other SDKs.

## The wire codec sits beside the type

Where the Rust type implements `Encode` and `Decode`, the module has
`encode(value) -> bytes` and `decode(data: bytes) -> value`, built from
the module's own tag constants and `diverge_sdk.wire.encode`,
`diverge_sdk.wire.decode` and `diverge_sdk.wire.postcard`. JSON is
compact and UTF-8, exactly serde_json's output for the same value:
`wire.encode.json(value)`. A decoded frame is a validated one. A decode
failure raises `diverge_sdk.wire.decode.DecodeError` (`kind`: `empty`,
`unexpected_tag`, `body`), with the parser's error as its cause: there
is no per-frame error class.

## An endpoint is a package of functions

`civilization/endpoints/<family>/<request>/`, as the Rust has it, and the same
under `provider/endpoints/` and `container_proxy/outside/endpoints/`:

- `client/request/frame.py`: the request `Frame`, its `TAG`, `encode`,
  `decode`.
- `client/channel_request/frame.py` where the request has channels.
- `client/execute.py` (or `client/execute/` where the Rust's is a
  directory): `async def execute(handle, request)`, over
  `civilization.client`'s shapes: a one-shot returns the response `Frame`, a
  stream returns an async iterator (and its cancel where the Rust has
  one), a channelled scope returns a handle object. The handle is
  `diverge_sdk.wire.client.handle.Handle`, a protocol both makers
  (`dial` and, later, any other) satisfy.
- `server/response/frame.py`: the response `Frame` in its JSON form, its
  tags, `encode` and `decode`.
- Every directory has an `__init__.py` barrel, lazy as above.
- `civilization/endpoints/info/` is the pattern: copy its shape.

## Errors

One shared error per kind of failure, not one per frame: `DecodeError`
for bytes that are not the type; an endpoint's `ExecuteError` (with a
`kind` per Rust variant) where the Rust's execute error is more than a
one-shot alias; `OpenError`, `SendError` from the wire. Each is an
exception class with a `kind` and the cause. Nothing raises a bare
string.

## Parity

Every public item of the Rust SDK has its counterpart here, at the same
module path, under the same name. What is left out is left out for a
reason of the language, and each is one of these, as in the TS SDK:

- a frame's own decode-error enum (`FrameError`, `FrameEncodeError`,
  `FrameDecodeError`) and an execute's one-shot error alias;
- what a destructor or a reference count does in Rust (`WeakHandle`, a
  dropped guard): an explicit `close()`, `release()` or `cancel()`, or
  an `async with`, said on each class;
- `tauri_proxy`, the Rust host side of the TS SDK's `wire.proxy`.

A Rust function keeps its snake-case name exactly.

## House rules

- Asyncio only. Every function that waits is `async`.
- One topic per file; the file is named for the type it holds.
- Docstrings are the Rust doc comments' substance, present tense, what a
  thing is and why it is shaped so.
- Host-bound code (`fcntl`, `msvcrt`, `ctypes`, the filesystem,
  processes) imports its platform module inside the function or behind
  `sys.platform`, so `import diverge_sdk` works on every OS.
- Dependencies are pinned exact.
- No tests in the repository. Verification is pyright, the parity
  checker, byte comparison against the TS SDK, and the product used live.
