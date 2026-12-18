---
{
  "type": "tool",
  "name": "antigravity",
  "description": "Hosts the Google Antigravity App desktop, noVNC frontend, and exposed MCP proxy.",
  "schema": {
    "$schema": "https://json-schema.org/draft/2020-12/schema",
    "title": "Arguments",
    "description": "Which Antigravity Google account this tool hosts, and which agent image\ndigest it serves.",
    "type": "object",
    "properties": {
      "account_name": {
        "description": "Operator-chosen label for the Google account shared by attached agents.",
        "type": "string",
        "minLength": 1
      },
      "agent": {
        "description": "Digest (`sha256:...`) of the `antigravity` agent image allowed to call `/api`.",
        "type": "string",
        "minLength": 1
      }
    },
    "additionalProperties": false,
    "required": [
      "account_name",
      "agent"
    ]
  },
  "memory": 4294967296,
  "disk": 4294967296,
  "mode": "eager",
  "scope": "template",
  "frontend": true,
  "api": true
}
---
# Antigravity App Tool

A template-scoped eager Diverge tool that hosts the Google Antigravity desktop App inside an Openbox/Xvfb session served over noVNC (`/frontend`), manages persistent account state in Postgres, and exposes `/api/mcp` for attached `diverge-agent-antigravity` instances.