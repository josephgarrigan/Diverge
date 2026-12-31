"""The list response: the civilizations, one value each, or a failure.

`Frame` is what a response frame holds - one `Civilization`,
unauthorized, or a failure. `Civilization` is what one is."""

from diverge_sdk.civilization.endpoints.civilizations.civilization import Civilization as Civilization

from .frame import *  # noqa: F403
