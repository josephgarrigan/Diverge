#!/usr/bin/env python3
"""The corpus tool's HTTP surface, exercised the way the proxy exercises it.

Runs against a program started outside a container (`README.md` states
how), built with the non-default `test-database-url` feature and given
`CORPUS_TEST_DATABASE_URL`, since there is no proxy to hand out a
compartment.

    python3 tests/live.py [http://127.0.0.1:18081] [http://127.0.0.1:18082]

Two programs share one database: the first is the research corpus the
knowledge tools are exercised on, the second is the task corpus the story
ledger is — a corpus keeps one domain, so a second domain is a second
corpus, and a registration never changes.

Standard library only: one POST per step, and the streamable-HTTP answers
read as JSON or as server-sent events, whichever comes back.

The corpus registered here names who may write: agents may `admit`, and
only one client may `determine`. Both halves are exercised, and so is a
caller who may read and not write.
"""

from __future__ import annotations

import json
import sys
import urllib.error
import urllib.request

BASE = (sys.argv[1] if len(sys.argv) > 1 else "http://127.0.0.1:18081").rstrip("/")
BASE_STORIES = (sys.argv[2] if len(sys.argv) > 2 else "http://127.0.0.1:18082").rstrip("/")

URN = "urn:kb:research:hello-01"
STORY = "urn:tm:task:sm-101"
CLIENT = {"kind": "client", "identity": {"issuer": "https://identity.diverge.network", "subject": "captain"}, "scope": "3f9b0f0e-0000-4000-8000-000000000000"}

ARGUMENTS = {"domain": "research", "admit_callers": ["agent:*"], "determine_callers": ["client:captain"]}

# A second corpus: the estate's task ledger, whose urns are `urn:tm:task:…`.
# The roles are the corpus's, not the daemon's — the daemon has no
# per-method grant, so the machine's authority is stated here.
TASK_ARGUMENTS = {
    "domain": "task",
    "collection": "tm",
    "admit_callers": ["agent:*"],
    "determine_callers": ["client:captain"],
    "roles": {
        "conductor": ["agent:template-a#1", "agent:template-a#2"],
        "worker": ["agent:template-a#3"],
        "reviewer": ["agent:template-a#4"],
        "auditor": ["agent:template-a#5"],
        "captain": ["client:captain"],
    },
}


def agent(index: int) -> dict:
    """A caller label the daemon attests: one template, one index."""
    return {"kind": "agent", "image": {"digest": "sha256:" + "0" * 64}, "template": "template-a", "index": index, "name": "lookout"}


AGENT = agent(3)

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


def structured(result: dict) -> dict:
    return result.get("structuredContent", {})


print("== registration ==")
status, _, answer = post("/register", registration(ARGUMENTS))
check("a corpus registers with 200", status == 200, f"{status}: {answer}")
check("and declares nothing at all", not (answer.get("permissions") or []), json.dumps(answer.get("permissions")))

status, _, answer = post("/register", registration(ARGUMENTS))
check("a second registration is 409", status == 409 and answer.get("kind") == "registered", f"{status}: {answer}")

print("== arguments that are not a corpus's ==")
status, _, answer = post("/register", registration({**ARGUMENTS, "domain": "KB-Research"}))
check("a domain that is not one is 400, and said", status == 400 and "lower-case" in json.dumps(answer), f"{status}: {answer}")
status, _, answer = post("/register", registration({**ARGUMENTS, "colour": "blue"}))
check("an unknown member is 400, and said", status == 400 and "unknown field" in json.dumps(answer), f"{status}: {answer}")
status, _, answer = post("/register", registration({**ARGUMENTS, "admit_callers": [""]}))
check("an empty caller pattern is 400, and said", status == 400 and "empty pattern" in json.dumps(answer), f"{status}: {answer}")

print("== MCP ==")
answer, session = rpc(None, "initialize", {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "live", "version": "1"}}, 1)
check("initialize answers, and a session is minted", session is not None and answer.get("result", {}).get("serverInfo", {}).get("name") == "corpus", json.dumps(answer)[:300])
assert session is not None
rpc(session, "notifications/initialized", None, None)

answer, _ = rpc(session, "tools/list", {}, 2)
names = [tool["name"] for tool in answer.get("result", {}).get("tools", [])]
check("nine tools, named", names == ["admit", "get", "revisions", "determine", "determination", "verify", "stories", "transition", "claim"], json.dumps(names))

print("== entries ==")
result = call(session, "admit", {"urn": URN, "body": "Hello world.", "frontmatter": {"title": "hello"}}, 3)
body = structured(result)
check("an entry is admitted as revision 1", body.get("seq") == 1 and body.get("unchanged") is False, json.dumps(result)[:300])
first = body.get("hash", "")
check("and its hash is a hash", len(first) == 64, first)

result = call(session, "admit", {"urn": URN, "body": "Hello world.", "frontmatter": {"title": "hello"}}, 4)
body = structured(result)
check("the same bytes again append nothing", body.get("unchanged") is True and body.get("seq") == 1 and body.get("hash") == first, json.dumps(result)[:300])

result = call(session, "admit", {"urn": URN, "body": "Hello world, revised.", "frontmatter": {"title": "hello"}}, 5)
body = structured(result)
second = body.get("hash", "")
check("a change appends revision 2, and a new head", body.get("seq") == 2 and second != first, json.dumps(result)[:300])

result = call(session, "get", {"urn": URN}, 6)
body = structured(result)
check("get answers the head", body.get("seq") == 2 and body.get("body") == "Hello world, revised.", json.dumps(result)[:300])
check("and names who admitted it, as the daemon attested", body.get("admitted_by") == "agent:template-a#3", json.dumps(body.get("admitted_by")))

result = call(session, "revisions", {"urn": URN}, 7)
revisions = structured(result).get("revisions", [])
check("revisions answers both, newest first", [revision["seq"] for revision in revisions] == [2, 1], json.dumps(revisions)[:300])
check("and each links to the one before it", revisions[0].get("previous") == revisions[1].get("hash"), json.dumps(revisions)[:300])

print("== determinations ==")
subject = {"subject": "ip:203.0.113.9", "kind": "network.access"}
result = call(session, "determine", {**subject, "verdict": "deny", "desired": {"middleware": "deny-ip"}}, 8, caller=CLIENT)
check("a determination is appended as its first receipt", structured(result).get("seq") == 1 and structured(result).get("verdict") == "deny", json.dumps(result)[:300])

result = call(session, "determine", {**subject, "verdict": "deny", "desired": {"middleware": "deny-ip"}}, 9, caller=CLIENT)
check("the same answer again is not a second receipt", structured(result).get("unchanged") is True and structured(result).get("seq") == 1, json.dumps(result)[:300])

result = call(session, "determine", {**subject, "verdict": "allow", "provisional": True, "expires_at": "2020-01-01T00:00:00Z"}, 10, caller=CLIENT)
check("a provisional allow is appended, with its clock", structured(result).get("seq") == 2 and structured(result).get("unchanged") is False, json.dumps(result)[:300])

result = call(session, "determination", subject, 11)
body = structured(result)
receipts = body.get("receipts", [])
check("reading lapses the expired allow to the answer before it", body.get("verdict") == "deny" and [r["seq"] for r in receipts] == [1, 2, 3], json.dumps(body)[:400])
check("the lapse is a receipt by the clock, with no name on it", receipts[2].get("basis") == "expiry" and receipts[2].get("approved_by") is None, json.dumps(receipts[2])[:300])
check("and the receipts name who gave them, as the daemon attested", [r.get("approved_by") for r in receipts] == ["client:captain", "client:captain", None], json.dumps([r.get("approved_by") for r in receipts]))

result = call(session, "determine", {**subject, "verdict": "allow", "provisional": True, "expires_at": "2031-01-01T00:00:00Z"}, 30, caller=CLIENT)
body = structured(result)
check("renewing an allow is a new receipt, not `unchanged`", body.get("unchanged") is False and body.get("seq") == 4, json.dumps(result)[:300])
result = call(session, "determine", {**subject, "verdict": "allow", "provisional": True, "expires_at": "2031-01-01T00:00:00Z"}, 31, caller=CLIENT)
check("the same answer with the same clock still appends nothing", structured(result).get("unchanged") is True and structured(result).get("seq") == 4, json.dumps(result)[:300])

result = call(session, "verify", {}, 12)
body = structured(result)
check("every chain recomputes from genesis", body.get("sound") is True and body.get("breaks") == [], json.dumps(body)[:300])

print("== refusals ==")
result = call(session, "admit", {"urn": URN, "body": "Nobody said this."}, 13, caller=None)
check("a call with no attested caller is refused", result.get("isError") is True and "attested no caller" in text_of(result), text_of(result)[:300])

result = call(session, "admit", {"urn": URN, "body": "A reader writing."}, 14, caller=CLIENT)
check("a caller listed for reading but not for admitting is refused", result.get("isError") is True and "not admit into it" in text_of(result), text_of(result)[:300])

result = call(session, "determine", {**subject, "verdict": "allow"}, 15, caller=AGENT)
check("a caller listed for admitting but not for determining is refused", result.get("isError") is True and "not determine in it" in text_of(result), text_of(result)[:300])

result = call(session, "get", {"urn": URN}, 16, caller=CLIENT)
check("and the same caller may still read", result.get("structuredContent", {}).get("seq") == 2, json.dumps(result)[:300])

result = call(session, "get", {"urn": "urn:kb:research:absent"}, 17)
check("an entry that is not there is refused by name", result.get("isError") is True and "no entry" in text_of(result), text_of(result)[:300])

result = call(session, "admit", {"urn": "urn:kb:specs:crossed", "body": "Not this corpus's."}, 18)
check("an entry of another domain is refused", result.get("isError") is True and "this corpus keeps research" in text_of(result), text_of(result)[:300])

result = call(session, "admit", {"urn": "urn:hal:research:crossed", "body": "Another collection's."}, 19)
check("and a urn of another collection is refused", result.get("isError") is True and "urn:kb:<domain>:<name>" in text_of(result), text_of(result)[:300])

result = call(session, "determine", {"subject": " ", "kind": "network.access", "verdict": "deny"}, 20, caller=CLIENT)
check("a determination of nothing is refused", result.get("isError") is True and "subject is empty" in text_of(result), text_of(result)[:300])

result = call(session, "determination", {"subject": "ip:198.51.100.7", "kind": "network.access"}, 21)
check("a determination that is not there is refused by name", result.get("isError") is True and "holds no determination" in text_of(result), text_of(result)[:300])


print("== the story ledger ==")
BASE = BASE_STORIES
status, _, answer = post("/register", registration(TASK_ARGUMENTS))
check("a task corpus registers with 200, collection tm", status == 200, f"{status}: {answer}")
answer, session = rpc(None, "initialize", {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "live", "version": "1"}}, 100)
assert session is not None
rpc(session, "notifications/initialized", None, None)

story = {"urn": STORY, "title": "Port the story ledger onto the corpus", "type": "story", "project": "thought-machine", "ward": "platform", "size": "size-l"}
result = call(session, "admit", {"urn": STORY, "body": "# T1: port the story ledger\n", "frontmatter": story}, 101, caller=agent(1))
check("a story is admitted as revision 1", structured(result).get("seq") == 1, json.dumps(result)[:300])

result = call(session, "stories", {"state": "proposed"}, 102)
body = structured(result)
check("a story with no receipt is proposed, and it is in the queue", [s.get("urn") for s in body.get("stories", [])] == [STORY], json.dumps(body)[:300])

result = call(session, "get", {"urn": STORY}, 103)
check("state is not in the entry: the story still stands at revision 1", structured(result).get("seq") == 1, json.dumps(result)[:300])

result = call(session, "transition", {"urn": STORY, "action": "Approve"}, 104, caller=agent(1))
check("an action the state does not allow is refused, and says so", result.get("isError") is True and "no such door" in text_of(result), text_of(result)[:300])

result = call(session, "transition", {"urn": STORY, "action": "Mark Ready"}, 105, caller=agent(3))
check("an actor without the door's role is refused by the ledger", result.get("isError") is True and "does not hold conductor" in text_of(result), text_of(result)[:300])

result = call(session, "transition", {"urn": STORY, "action": "Mark Ready"}, 106, caller=agent(1))
check("the conductor marks it ready, as a receipt", structured(result).get("state") == "ready" and structured(result).get("seq") == 1, json.dumps(result)[:300])

result = call(session, "transition", {"urn": STORY, "action": "Assign"}, 1061, caller=agent(1))
check("Assign is a claim, not a transition: a story is never assigned to nobody", result.get("isError") is True and "is a claim" in text_of(result), text_of(result)[:300])

result = call(session, "claim", {"urn": STORY}, 107, caller=agent(2))
claimed = structured(result).get("claim") or {}
check("a claim takes it, with a lease", claimed.get("subject") == STORY and claimed.get("claimant") == "agent:template-a#2" and bool(claimed.get("lease_until")), json.dumps(result)[:300])

result = call(session, "claim", {"urn": STORY}, 108, caller=agent(1))
check("a second claim is refused, and names the holder and its lease", result.get("isError") is True and "held by agent:template-a#2" in text_of(result), text_of(result)[:300])

result = call(session, "stories", {"state": "assigned"}, 109)
body = structured(result)
check("the queue shows who holds it", [s.get("claimed_by") for s in body.get("stories", [])] == ["agent:template-a#2"], json.dumps(body)[:300])

result = call(session, "transition", {"urn": STORY, "action": "Start"}, 110, caller=agent(3))
check("the worker starts it, and the lease is released", structured(result).get("state") == "running", json.dumps(result)[:300])

result = call(session, "determine", {"subject": STORY, "kind": "story.state", "verdict": "allow"}, 111, caller=CLIENT)
check("determine does not open onto story state, even for a caller allowed to determine", result.get("isError") is True and "never by determine" in text_of(result), text_of(result)[:300])

# Three requeues are the loop's budget; the fourth act is Dead-letter.
for round_ in range(3):
    result = call(session, "transition", {"urn": STORY, "action": "Requeue"}, 120 + round_, caller=agent(1))
    if result.get("isError"):
        break
    call(session, "claim", {"urn": STORY}, 130 + round_, caller=agent(1))
result = call(session, "transition", {"urn": STORY, "action": "Requeue"}, 140, caller=agent(1))
check("a fourth requeue is refused: the cycle cap is the corpus's", result.get("isError") is True and "Dead-letter is the act" in text_of(result), text_of(result)[:300])

result = call(session, "transition", {"urn": STORY, "action": "Dead-letter", "reason": "three cycles without converging"}, 141, caller=agent(5))
check("the auditor dead-letters it", structured(result).get("state") == "dead", json.dumps(result)[:300])

result = call(session, "stories", {"state": "dead"}, 142)
check("and it stands in dead, in the queue", [s.get("urn") for s in structured(result).get("stories", [])] == [STORY], json.dumps(result)[:300])

result = call(session, "verify", {}, 143)
check("every chain still recomputes from genesis", structured(result).get("sound") is True, json.dumps(result)[:300])

print()
print(f"{len(passed)} passed, {len(failed)} failed")
if failed:
    print("failed: " + ", ".join(failed))
    raise SystemExit(1)
