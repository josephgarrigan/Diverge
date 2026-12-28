---
summary: 'Tag 24: a client states the generation its connection is in; the server sends exactly one response, current, before which it begins to end every other connection of the identity that is in a lesser generation, or stale, which carries the greater generation of the identity and after which the server ends the connection that stated the lesser one, and the scope finishes.'
---

A client opens the scope with a request whose payload is the tag byte
`24` followed by exactly one **generation**, as JSON. The request is a
**statement**: the connection on which the scope is opened states the
generation, and is the **stating connection**. The server sends
exactly one response: the current response, which states that the
server took the statement, or the stale response, which carries the
generation of the identity of the connection. The response finish
follows the response, and no frame follows the finish. Before it sends
the current response, the server begins to end every other connection
of the identity that is in a lesser generation. After it has sent the
response finish that follows the stale response, the server ends the
stating connection.

- **The request.** The request carries exactly one generation.
  [Request](01_Request/) states its form.
- **The response.** The current response, or the stale response.
  [Response](02_Response/) states its form.
- **No channel and no cancel.** Neither party opens a channel on the
  scope. The request defines no
  [cancel](../../03_Frames/06_Cancels/).
- **The identity.** The identity of a statement is the identity of
  the connection on which the scope was opened, as the
  [authorization](../../04_Authorization/) established it. The
  request names no identity and no connection.
- **A connection of an identity.** On this page, a connection of an
  identity is a connection on which the handshake is complete at the
  server under that identity and which has not ended.
- **Always served.** The server serves the endpoint on every
  connection. No capability governs the endpoint.

## The generation

- **Digits and nothing else.** A generation is a string of one or
  more of the ASCII digits `0` to `9`. It holds no sign, no space, no
  separator and no other character.
- **No bound.** This revision bounds neither the number of digits of
  a generation nor its value. No generation is the greatest.
- **The value.** The value of a generation is the number that its
  digits write in decimal. A leading `0` adds nothing to the value:
  the strings `007` and `7` are one generation.
- **Compared by value.** The server compares two generations by
  value, whatever the lengths of their strings: the generation `10`
  is greater than the generation `9`. Two generations are equal if,
  and only if, their values are equal.
- **A string on the wire.** A generation is carried as a JSON string.
  It is never carried as a JSON number.

## Who is in a generation

- **A connection begins in none.** A connection is in no generation
  from the completion of its handshake until the server takes a
  statement made on it. The handshake states no generation.
- **The last statement taken.** From the moment the server takes a
  statement, the stating connection is in the generation stated, and
  in no generation it stated before. A connection is in at most one
  generation at a time.
- **The generation of an identity.** The generation of an identity is
  the greatest generation that any connection of the identity is in.
  An identity none of whose connections is in a generation has no
  generation.
- **Nothing else is kept.** The server keeps no generation other than
  the generation each connection is in. When the last connection of
  an identity that is in a generation ends, the identity has no
  generation, and the server takes the next statement of the identity
  whatever generation it states.
- **Only an identity's own.** A statement bears on the connections of
  its identity and on no other connection. The server compares a
  statement with the generation of no other identity, and ends no
  connection of another identity because of it.

## The order

1. **The server reads the request.** A request whose payload does not
   decode is answered by a response finish that no response precedes,
   as [Endpoints](../) provides. Such a request is not a statement:
   the connection remains in the generation it was in, or in none,
   and the server ends no connection because of it.
2. **The server compares.** Where at least one other connection of
   the identity is in a generation, the server compares the
   generation stated with the greatest generation that any other
   connection of the identity is in. For a stating connection that is
   in no generation, that greatest generation is the generation of
   the identity. The generation that the stating connection itself is
   in takes no part in the comparison: a statement of a generation
   less than the generation the stating connection is in is not stale
   for that reason.
3. **The server takes a generation that is not less.** The server
   takes the statement in exactly two cases: no other connection of
   the identity is in a generation; or the generation stated is equal
   to, or greater than, the greatest generation that any other
   connection of the identity is in. From that moment the stating
   connection is in the generation stated, and the generation stated
   is the generation of the identity.
4. **The server ends the lesser.** The server ends every other
   connection of the identity that is in a generation less than the
   generation stated. It ends no connection that is in the generation
   stated, and no connection that is in no generation. Before it
   sends the response to the statement, the server has taken each
   connection that it ends out of its generation and has begun to end
   it. The server does not wait for the scopes open on such a
   connection to end before it sends the response: for a time after
   the current response, a container, a path or a listing that a
   scope of such a connection held may still be held.
5. **The server answers current.** The server sends exactly one
   response, the byte `0`, and the response finish.
6. **The server answers a lesser generation stale.** Where the
   generation stated is less than the greatest generation that any
   other connection of the identity is in, the server does not take
   the statement. From that moment the stating connection is in no
   generation. The server sends exactly one response, the byte `1`
   followed by that greatest generation, which is then the generation
   of the identity, and the response finish. The server ends no other
   connection because of the statement.
7. **The server ends the stale connection.** After it has sent the
   response finish of item 6, and not before, the server ends the
   stating connection.

Items 3 to 5 state what follows a statement that the server takes.
Items 6 and 7 state what follows a statement that the server does not
take. The server **judges** a statement by items 2, 3 and 6: it
compares the generation stated, and it takes the statement or does
not take it.

## The rules that hold throughout

- **A connection that states none.** A connection that makes no
  statement is in no generation for as long as it is open, and the
  server serves every request on it as this specification states.
  Such a connection ends no other connection, and no statement of
  another connection ends it.
- **The same generation.** Any number of connections of one identity
  may be in one generation at once. A statement of a generation equal
  to the generation of the identity is taken, and ends no connection.
- **Any number of statements.** A connection may make any number of
  statements. The server judges each as [The order](#the-order)
  states, except a statement that it reads on a connection that is
  ending.
- **Ended as a connection that was lost.** A connection that the
  server ends under item 4 ends as a connection that was lost ends.
  Every scope open on the connection ends with the connection, as the
  page of the scope's endpoint states for the end of the client's
  connection. The server sends no frame on the connection that states
  why the connection ends.
- **The end of a stale connection.** Every scope open on a connection
  that the server ends under item 7 ends with the connection in the
  same way. The stale response is the only statement of why the
  connection ends.
- **One statement at a time.** The server judges a statement as one
  step. Of every two statements, the server judges exactly one first,
  and judges the other against the generations that the first left.
- **Judged when it is read.** The server judges a statement when it
  reads the request, and before it reads the next request on the
  stating connection. A request that the client sends on the stating
  connection after a statement, without waiting for the response, is
  read after the statement is judged.
- **A connection that is ending.** From the moment the server takes
  a statement, every connection that item 4 ends because of it is in
  no generation. From the moment the server answers a statement
  stale under item 6, the stating connection is in no generation. The
  server judges no statement that it reads on either connection
  after that moment: it answers such a statement with a response
  finish that no response precedes, takes no generation from it, and
  ends no connection because of it.
- **No other response.** This endpoint defines no error frame, and no
  refusal other than the stale response.

## What a client states

- **Greater at each beginning.** A client states a generation that is
  greater each time the client begins again from no connection to the
  server, and states that one generation on every connection it makes
  until it next begins again from no connection.
- **A clock suffices.** The reading of a clock at the moment the
  client had no connection is such a generation. A client that states
  such a reading stores no generation.
- **After a stale response.** A client that receives the stale
  response reads in it the generation that its next statement
  exceeds.
- **Before what is kept.** A client states its generation on a
  connection before it sends, on that connection, a request whose
  scope keeps anything at the server: a run, an exposure, a listing.
  An [info](../23_info/) request keeps nothing at the server, and a
  client sends it before the statement or after it. Nothing binds a
  client to state a generation: the server serves a connection that
  makes no statement as
  [the rules that hold throughout](#the-rules-that-hold-throughout)
  state.

**Remark.** A server serves one identity over any number of
connections at once, and a connection whose end the server has not
observed keeps every scope that was opened on it: the containers it
ran, the paths it exposed and the listings it held. A client that
lost every connection in that way, and that states a greater
generation on its next connection, has every connection that it left
in a lesser generation ended by the server, and every such scope with
it.
