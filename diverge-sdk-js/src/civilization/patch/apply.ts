// Applying a patch to a document.

import { z } from "zod";
import { Error, type Kind } from "./error.js";
import type { Operation } from "./operation.js";

/** A JSON value, as a document and an operation's `value` are. */
type Json = z.infer<ReturnType<typeof z.json>>;

/** One operation's failure, carried out of `step` to be placed. */
class Failed {
  constructor(readonly kind: Kind) {}
}

/**
 * `document` with `patch` applied, operation by operation in order;
 * the first operation that fails is the `Error`, thrown. The document
 * handed in is never changed: it is copied first, so the caller still
 * holds it as it was.
 */
export function apply(document: Json, patch: readonly Operation[]): Json {
  let current = structuredClone(document);
  patch.forEach((operation, index) => {
    try {
      current = step(current, operation);
    } catch (failure) {
      if (failure instanceof Failed) {
        throw new Error(index, operation.op, failure.kind);
      }
      throw failure;
    }
  });
  return current;
}

/**
 * Whether the patch writes at `path` or beneath it: an `add`, a
 * `remove`, a `replace` or the `path` of a `move` or a `copy` there,
 * or the `from` of a `move` there, since a move takes away. A `test`
 * writes nothing. What a civilization asks to know whether a member was
 * touched, where touching it has an effect beyond its value — a
 * credential rewritten mints a key.
 */
export function writes(patch: readonly Operation[], path: string): boolean {
  const under = (candidate: string) => candidate === path || (candidate.startsWith(path) && candidate.slice(path.length).startsWith("/"));
  return patch.some((operation) => {
    switch (operation.op) {
      case "add":
      case "remove":
      case "replace":
      case "copy":
        return under(operation.path);
      case "move":
        return under(operation.from) || under(operation.path);
      case "test":
        return false;
    }
  });
}

/** One operation applied. */
function step(document: Json, operation: Operation): Json {
  switch (operation.op) {
    case "add":
      return add(document, tokens(operation.path), operation.path, structuredClone(operation.value));
    case "remove":
      remove(document, tokens(operation.path), operation.path);
      return document;
    case "replace": {
      const path = tokens(operation.path);
      const last = path[path.length - 1];
      if (last === undefined) {
        return structuredClone(operation.value);
      }
      get(document, path, operation.path);
      return add(document, path, operation.path, structuredClone(operation.value), true);
    }
    case "move": {
      const from = tokens(operation.from);
      const path = tokens(operation.path);
      if (path.length > from.length && from.every((token, at) => token === path[at])) {
        throw new Failed({ kind: "descendant", from: operation.from, path: operation.path });
      }
      const value = remove(document, from, operation.from);
      return add(document, path, operation.path, value);
    }
    case "copy": {
      const value = structuredClone(get(document, tokens(operation.from), operation.from));
      return add(document, tokens(operation.path), operation.path, value);
    }
    case "test":
      if (!equal(get(document, tokens(operation.path), operation.path), operation.value)) {
        throw new Failed({ kind: "test", path: operation.path });
      }
      return document;
  }
}

/**
 * The pointer's reference tokens, unescaped: none for the empty
 * pointer, else one per `/`-led part, `~1` read as `/` and `~0` as
 * `~`, any other `~` the pointer's refusal.
 */
function tokens(path: string): string[] {
  if (path === "") {
    return [];
  }
  if (!path.startsWith("/")) {
    throw new Failed({ kind: "pointer", path });
  }
  return path
    .slice(1)
    .split("/")
    .map((token) => {
      if (/~(?![01])/.test(token)) {
        throw new Failed({ kind: "pointer", path });
      }
      return token.replace(/~1/g, "/").replace(/~0/g, "~");
    });
}

/** The index a token names in a list of `length`, for a place that exists; `-` is none. */
function index(token: string, length: number, path: string): number {
  if (!/^(0|[1-9][0-9]*)$/.test(token)) {
    throw new Failed({ kind: "index", path });
  }
  const at = Number(token);
  if (at >= length) {
    throw new Failed({ kind: "index", path });
  }
  return at;
}

/** Whether the value is a JSON object. */
function isObject(value: Json): value is { [key: string]: Json } {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

/** What is at the tokens. */
function get(document: Json, path: readonly string[], pointer: string): Json {
  let at = document;
  for (const token of path) {
    if (isObject(at)) {
      if (!Object.hasOwn(at, token)) {
        throw new Failed({ kind: "missing", path: pointer });
      }
      at = at[token] as Json;
    } else if (Array.isArray(at)) {
      at = at[index(token, at.length, pointer)] as Json;
    } else {
      throw new Failed({ kind: "container", path: pointer });
    }
  }
  return at;
}

/**
 * `value` put at the tokens: the whole document for none; else into
 * the parent, which must exist and be an object or a list. `replace`
 * puts it in place of an element of a list rather than before it.
 * The document, which is the value itself where the tokens are none.
 */
function add(document: Json, path: readonly string[], pointer: string, value: Json, replace = false): Json {
  const last = path[path.length - 1];
  if (last === undefined) {
    return value;
  }
  const parent = get(document, path.slice(0, -1), pointer);
  if (isObject(parent)) {
    parent[last] = value;
  } else if (Array.isArray(parent)) {
    if (replace) {
      parent[index(last, parent.length, pointer)] = value;
    } else if (last === "-") {
      parent.push(value);
    } else {
      // One past the end is a place for an add, and `index` refuses
      // it: the end is asked for separately.
      const at = last === String(parent.length) ? parent.length : index(last, parent.length, pointer);
      parent.splice(at, 0, value);
    }
  } else {
    throw new Failed({ kind: "container", path: pointer });
  }
  return document;
}

/** What was at the tokens, taken away; the whole document is nobody's to take. */
function remove(document: Json, path: readonly string[], pointer: string): Json {
  const last = path[path.length - 1];
  if (last === undefined) {
    throw new Failed({ kind: "root" });
  }
  const parent = get(document, path.slice(0, -1), pointer);
  if (isObject(parent)) {
    if (!Object.hasOwn(parent, last)) {
      throw new Failed({ kind: "missing", path: pointer });
    }
    const value = parent[last] as Json;
    delete parent[last];
    return value;
  }
  if (Array.isArray(parent)) {
    return parent.splice(index(last, parent.length, pointer), 1)[0] as Json;
  }
  throw new Failed({ kind: "container", path: pointer });
}

/** Whether two JSON values are equal: members in any order, elements in order. */
function equal(a: Json, b: Json): boolean {
  if (Array.isArray(a)) {
    return Array.isArray(b) && a.length === b.length && a.every((item, at) => equal(item, b[at] as Json));
  }
  if (isObject(a)) {
    if (!isObject(b)) {
      return false;
    }
    const keys = Object.keys(a);
    return keys.length === Object.keys(b).length && keys.every((key) => Object.hasOwn(b, key) && equal(a[key] as Json, b[key] as Json));
  }
  return a === b;
}
