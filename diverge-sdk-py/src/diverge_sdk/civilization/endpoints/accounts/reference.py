"""Naming an account."""

from __future__ import annotations

from diverge_sdk.shared.identity import Identity

__all__ = ["Reference"]

Reference = Identity
"""Which account a request means: its identity, `{"issuer":...,
"subject":...}`. One account per identity, so each names exactly one."""
