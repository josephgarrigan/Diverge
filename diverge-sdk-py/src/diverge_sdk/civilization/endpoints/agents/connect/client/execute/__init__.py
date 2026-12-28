"""Performing an agents connect: `execute` opens the scope and reads the
one answer; what it hands back is an `ExecuteHandle`, the scope held,
with every channel a client may open on it as a method."""

from .execute import *  # noqa: F403
from .execute_handle import *  # noqa: F403

__all__ = ["execute", "ExecuteError", "ExecuteErrorKind", "ExecuteHandle", "End", "McpNotificationsStream"]
