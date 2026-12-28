---
summary: 'Forms and procedures that more than one endpoint carries, each defined once in its own section and linked from every endpoint that carries it.'
---

A form or a procedure that more than one endpoint of the
[Endpoints](../09_Endpoints/) layer carries is defined once, in its own
section of this layer. Each section states the form or the procedure
and the rules that are its own. Which endpoint carries it, on which
stream and at which tag, is stated by the pages of the endpoints
that carry it, which link the section.

| Section | Defines |
|---------|---------|
| [Document](02_Document/) | an image's `/.diverge/DIVERGE.md`: the file, its two types, its size, the JSON object a server sends for it, and what is not a document |
| [Icon](03_Icon/) | an image's icons: the three of them, the fixed name and the size of each one's file, what makes a file a valid icon, and the frame a server sends for it |
| [Possession](01_Possession/) | the nonce check: the nonce, the image bytes, the proof, the `prove` ask and its answer, and the comparison |
