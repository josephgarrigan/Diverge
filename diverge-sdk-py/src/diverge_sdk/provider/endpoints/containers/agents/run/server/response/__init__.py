"""What a provider sends back on an agent container run: the id, the
agent's conversation, or a failure.

`Frame` is what carries it; everything else here is what goes inside a
`Chunk`. The conversation is a **stream** of `AgenticLoopChunk`s. Each
chunk is one event (content, reasoning, a tool call, a refusal, a tool
result, a notification, or one block of a message of the
caller's landing) rather than a partially-filled record of everything
that could have happened.

Content, tool calls and tool results are MCP's own types, flattened:
one content vocabulary across the whole conversation, so what a model
produces and what a tool returns need no translation between them. The
chunks are defined here, beside the frame that carries them, because
this stream is where they are read; the proxy's own wire names them
from here.

Its own files are flattened into it, so everything is named through
this module and not through the file it lives in."""

from .assistant_audio_content_chunk import *  # noqa: F403
from .assistant_image_content_chunk import *  # noqa: F403
from .assistant_reasoning_chunk import *  # noqa: F403
from .assistant_refusal_chunk import *  # noqa: F403
from .assistant_text_content_chunk import *  # noqa: F403
from .assistant_tool_call_chunk import *  # noqa: F403
from .chunk import *  # noqa: F403
from .frame import *  # noqa: F403
from .logprobs import *  # noqa: F403
from .notification_chunk import *  # noqa: F403
from .push import *  # noqa: F403
from .structured_decisions_response_chunk import *  # noqa: F403
from .tool_response_chunk import *  # noqa: F403
from .user_audio_content_chunk import *  # noqa: F403
from .user_image_content_chunk import *  # noqa: F403
from .user_parts import *  # noqa: F403
from .user_resource_chunk import *  # noqa: F403
from .user_resource_link_chunk import *  # noqa: F403
from .user_structured_decisions_chunk import *  # noqa: F403
from .user_text_content_chunk import *  # noqa: F403
