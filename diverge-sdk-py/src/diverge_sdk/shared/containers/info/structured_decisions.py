"""What an agent that makes structured decisions says of itself."""

from __future__ import annotations

from collections.abc import Iterator, Sequence

from mcp_types import ContentBlock

from diverge_sdk._model import Model, Strict

from ..structured_decisions.question import ChoiceVariant, NoulVariant, ScoreVariant
from .modalities import Modalities
from .modality import Modality

__all__ = ["StructuredDecisions", "Lacking"]


class Lacking(Model):
    """What a decision carries that an image does not take, by where it
    carries it: see `StructuredDecisions.lacking`. Every list as
    `Modalities.lacking` orders them. A chat message has a prompt and
    nothing else, so its `instruction` and `choice` are empty."""

    prompt: list[Modality]
    """Carried by the prompt and not taken there."""
    instruction: list[Modality]
    """Carried by the questions' instructions and not taken there."""
    choice: list[Modality]
    """Carried by the choices and not taken there."""

    def is_empty(self) -> bool:
        """Whether nothing is lacking: the decision may go on."""
        return not (self.prompt or self.instruction or self.choice)


class StructuredDecisions(Strict):
    """How an agent's program makes structured decisions: three
    members, all required, and no other.

    Stated by an agent's image, in the frontmatter's
    `structured_decisions`. The civilization holds a decision to it: one for
    an agent whose image states `false` is refused, and so is one
    carrying what these do not take, see `lacking`."""

    prompt_modalities: Modalities
    """What the prompt of a decision (its `content`) may carry beside
    text."""
    instruction_modalities: Modalities
    """What the instructions of a decision's questions may carry beside
    text."""
    choice_modalities: Modalities
    """What a choice of a decision may carry beside text."""

    def lacking(
        self,
        content: Sequence[ContentBlock],
        questions: Sequence[NoulVariant | ChoiceVariant | ScoreVariant],
    ) -> Lacking:
        """The modalities a decision carries that these do not take.
        The rules:

        1. The prompt is the decision's `content`, held to
           `prompt_modalities`.
        2. The instructions are every question's `instructions`, held to
           `instruction_modalities`.
        3. The choices are every option's `description` of every choice,
           and every level of every score, held to `choice_modalities`.
           An option's `value` is text and carries nothing.
        4. Each block is held as `Modalities.lacking` holds one."""

        def instruction() -> Iterator[ContentBlock]:
            for question in questions:
                yield from question.instructions

        def choice() -> Iterator[ContentBlock]:
            for question in questions:
                if isinstance(question, ChoiceVariant):
                    for option in question.options:
                        if option.description is not None:
                            yield from option.description
                elif isinstance(question, ScoreVariant):
                    for level in question.levels:
                        yield from level

        return Lacking(
            prompt=self.prompt_modalities.lacking(content),
            instruction=self.instruction_modalities.lacking_among(instruction()),
            choice=self.choice_modalities.lacking_among(choice()),
        )
