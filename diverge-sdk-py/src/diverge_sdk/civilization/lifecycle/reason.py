"""Why a run ended unexpectedly."""

from __future__ import annotations

from typing import Literal

__all__ = ["Reason"]

Reason = Literal[
    "provider_lost",
    "provider_disabled",
    "provider_edited",
    "civilization_stopped",
    "civilization_died",
    "exited",
    "failed",
]
"""Why a run ended without anyone asking it to, as its `Undeployed`
says. Exactly one per unexpected end; an expected end carries none.
Snake case on the wire.

- `provider_lost`: the connection the run was on ended: one of those
  the civilization keeps to the run's provider, whether or not it has others
  to that provider still.
- `provider_disabled`: the provider was disabled, and every connection
  to it closed.
- `provider_edited`: the provider's record was edited so that it no
  longer admits the connection the run was on, and that connection
  closed.
- `civilization_stopped`: the civilization stopped.
- `civilization_died`: the civilization ended without stopping, so the run's end was
  kept at its next start, and stamped then.
- `exited`: the container exited on its own.
- `failed`: the run's stream failed; the `error` item kept before this
  one says how."""
