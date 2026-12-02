#!/usr/bin/env python3
"""The corpus tool's HTTP surface, exercised the way the proxy exercises it.

Runs against a program started outside a container (`README.md` states
how), with `CORPUS_TEST_DATABASE_URL` naming a Postgres the tool may use
where a proxy would hand one out.

    python3 tests/live.py [http://127.0.0.1:18080]

Standard library only: one POST per step, and the streamable-HTTP answers
read as JSON or as server-sent events, whichever comes back.
"""

from __future__ import annotations

import json
import sys
import urllib.error
import urllib.request

BASE = (sys.argv[1] if len(sys.argv) > 1 else "http://127.0.0.1:18080").rstrip("/")

URN = "urn:kb:research:hello-01"
AGENT = {"kind": "agent", "image": {"digest": "sha256:" + "0" * 64}, "template": "template-a", "index": 3, "name": "lookout"}
CLIENT = {"kind": "client", "identity": {"issuer": "https://identity.diverge.network", "subject": "captain"}, "scope": "3f9b0f0e-0000-4000-8000-000000000000"}

passed: list[str] = []
failed: list[str] = []


def check(name: str, condition: bool, detail: str = "") -> None:
    if condition:
        passed.append(name)
        print(f"  ok   {name}")
    else:
        failed.append(name)
        print(f"  FAIL {name}{(': ' + detail) if detail else ''}")


def registration(arguments: dict) -> dict:
    """A `POST /register` body, as the proxy sends one."""
    return {"arguments": arguments, "template": "template-c", "index": 0, "image": {"digest": "sha256:" + "1" * 64}}


def post(path: str, body: dict, headers: dict | None = None) -> tuple[int, dict, dict]:
    data = json.dumps(body).encode()
    request = urllib.request.Request(BASE + path, data=data, method="POST")
    request.add_header("Content-Type", "application/json")
    request.add_header("Accept", "application/json, text/event-stream")
    for key, value in (headers or {}).items():
        request.add_header(key, value)
    try:
        with urllib.request.urlopen(request, timeout=30) as response:
            raw = response.read()
            return response.status, dict(response.headers), parse(raw)
    except urllib.error.HTTPError as error:
        raw = error.read()
        return error.code, dict(error.headers), parse(raw)


def parse(raw: bytes) -> dict:
    """A body that is JSON, or a server-sent event stream carrying one message."""
    text = raw.decode("utf-8", "replace").strip()
    if not text:
        return {}
    if text.startswith("{"):
        return json.loads(text)
    for line in text.splitlines():
        if line.startswith("data:"):
            payload = line[5:].strip()
            if payload:
                return json.loads(payload)
    return {"_raw": text}


def rpc(session: str | None, method: str, params: dict | None, ident: int | None) -> tuple[dict, str | None]:
    body: dict = {"jsonrpc": "2.0", "method": method}
    if ident is not None:
        body["id"] = ident
    if params is not None:
        body["params"] = params
    headers = {"Mcp-Session-Id": session} if session else {}
    status, response_headers, answer = post("/mcp", body, headers)
    if status >= 400:
        raise SystemExit(f"{method} answered {status}: {answer}")
    return answer, response_headers.get("mcp-session-id") or session


def call(session: str, name: str, arguments: dict, ident: int, caller: dict | None = AGENT) -> dict:
    params: dict = {"name": name, "arguments": arguments}
    if caller is not None:
        params["_meta"] = {"diverge.network": caller}
    answer, _ = rpc(session, "tools/call", params, ident)
    return answer.get("result", answer)


def text_of(result: dict) -> str:
    return " ".join(block.get("text", "") for block in result.get("content", []) if isinstance(block, dict))


print("== registration ==")
status, _, answer = post("/register", registration({"domain": "research"}))
check("a corpus registers with 200", status == 200, f"{status}: {answer}")
check("and declares nothing at all", not (answer.get("permissions") or []), json.dumps(answer.get("permissions")))

status, _, answer = post("/register", registration({"domain": "research"}))
check("a second registration is 409", status == 409 and answer.get("kind") == "registered", f"{status}: {answer}")

print("== arguments that are not a corpus's ==")
status, _, answer = post("/register", registration({"domain": "KB-Research"}))
check("a domain that is not one is 400, and said", status == 400 and "lower-case" in json.dumps(answer), f"{status}: {answer}")
status, _, answer = post("/register", registration({"domain": "research", "colour": "blue"}))
check("an unknown member is 400, and said", status == 400 and "unknown field" in json.dumps(answer), f"{status}: {answer}")

print("== MCP ==")
answer, session = rpc(None, "initialize", {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "live", "version": "1"}}, 1)
check("initialize answers, and a session is minted", session is not None and answer.get("result", {}).get("serverInfo", {}).get("name") == "corpus", json.dumps(answer)[:300])
assert session is not None
rpc(session, "notifications/initialized", None, None)

answer, _ = rpc(session, "tools/list", {}, 2)
names = [tool["name"] for tool in answer.get("result", {}).get("tools", [])]
check("five tools, named", names == ["admit", "get", "revisions", "determine", "determination"], json.dumps(names))

result = call(session, "admit", {"urn": URN, "body": "Hello world.", "frontmatter": {"title": "hello"}}, 3)
structured = result.get("structuredContent", {})
check("an entry is admitted as revision 1", structured.get("seq") == 1 and structured.get("unchanged") is False, json.dumps(result)[:300])
first = structured.get("hash", "")
check("and its hash is a hash", len(first) == 64, first)

result = call(session, "admit", {"urn": URN, "body": "Hello world.", "frontmatter": {"title": "hello"}}, 4)
structured = result.get("structuredContent", {})
check("the same bytes again append nothing", structured.get("unchanged") is True and structured.get("seq") == 1 and structured.get("hash") == first, json.dumps(result)[:300])

result = call(session, "admit", {"urn": URN, "body": "Hello world, revised.", "frontmatter": {"title": "hello"}}, 5)
structured = result.get("structuredContent", {})
second = structured.get("hash", "")
check("a change appends revision 2, and a new head", structured.get("seq") == 2 and second != first, json.dumps(result)[:300])

result = call(session, "get", {"urn": URN}, 6)
structured = result.get("structuredContent", {})
check("get answers the head", structured.get("seq") == 2 and structured.get("body") == "Hello world, revised.", json.dumps(result)[:300])
check("and names who admitted it, as the daemon attested", structured.get("admitted_by") == "agent:template-a#3", json.dumps(structured.get("admitted_by")))

result = call(session, "revisions", {"urn": URN}, 7)
revisions = result.get("structuredContent", {}).get("revisions", [])
check("revisions answers both, newest first", [revision["seq"] for revision in revisions] == [2, 1], json.dumps(revisions)[:300])
check("and each links to the one before it", revisions[0].get("previous") == revisions[1].get("hash"), json.dumps(revisions)[:300])

result = call(session, "determine", {"subject": "ip:203.0.113.9", "kind": "network.access", "verdict": "deny", "desired": {"middleware": "deny-ip"}}, 8)
structured = result.get("structuredContent", {})
check("a determination is appended as its first receipt", structured.get("seq") == 1 and structured.get("verdict") == "deny", json.dumps(result)[:300])

result = call(session, "determine", {"subject": "ip:203.0.113.9", "kind": "network.access", "verdict": "allow"}, 9, caller=CLIENT)
check("another answer is a later receipt, by another caller", result.get("structuredContent", {}).get("seq") == 2, json.dumps(result)[:300])

result = call(session, "determination", {"subject": "ip:203.0.113.9", "kind": "network.access"}, 10)
structured = result.get("structuredContent", {})
receipts = structured.get("receipts", [])
check("the determination answers its head and every receipt", structured.get("verdict") == "allow" and [receipt["seq"] for receipt in receipts] == [1, 2], json.dumps(structured)[:400])
check("each receipt names who gave it", [receipt.get("approved_by") for receipt in receipts] == ["agent:template-a#3", "client:captain"], json.dumps([receipt.get("approved_by") for receipt in receipts]))
check("and links to the receipt before it", receipts[1].get("seq") == 2 and receipts[0].get("seq") == 1, json.dumps(receipts)[:300])

print("== refusals ==")
result = call(session, "admit", {"urn": URN, "body": "Nobody said this."}, 11, caller=None)
check("a call with no attested caller is refused", result.get("isError") is True and "attested no caller" in text_of(result), text_of(result)[:300])

result = call(session, "get", {"urn": "urn:kb:research:absent"}, 12)
check("an entry that is not there is refused by name", result.get("isError") is True and "no entry" in text_of(result), text_of(result)[:300])

result = call(session, "admit", {"urn": "urn:kb:specs:crossed", "body": "Not this corpus's."}, 13)
check("an entry of another domain is refused", result.get("isError") is True and "this corpus keeps research" in text_of(result), text_of(result)[:300])

print()
print(f"{len(passed)} passed, {len(failed)} failed")
if failed:
    print("failed: " + ", ".join(failed))
    raise SystemExit(1)
