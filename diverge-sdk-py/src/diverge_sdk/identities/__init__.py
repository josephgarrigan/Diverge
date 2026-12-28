"""The host's OpenID Connect identities: one file each, signed in, kept
fresh -- the Rust SDK's `identities`, on the same files.

An identity is one subject at one issuer, signed in once and then kept
signed in by its refresh token. Every Diverge program on a host shares
the identities under its root, Rust, Node and Python alike:

    <root>/identities/
      https%3A%2F%2Fauth.example.com/   the issuer, percent-encoded
        alice.json                      the identity, by subject
        alice.key                       its key on this host
        alice.lock                      its lock

The rules, the Rust's:

1. **Names.** The issuer's folder and the subject's file are each the
   name percent-encoded: every byte but `A-Z a-z 0-9 - . _ ~` as `%XX`,
   and the first character too where the name would otherwise be one
   Windows reserves, or a trailing `.`, which Windows drops. The issuer
   and the subject are written inside the file as well, and the file is
   the word on them.
2. **Owner-only.** The folders are made `0700` and the files `0600` on
   Unix; on Windows they take the user profile's ACL. A file holds a
   refresh token, which is a sign-in.
3. **Turns.** Every reader and writer of an identity takes its `.lock`
   first, with `file_lock.wait_exclusive` -- the operating system's own
   lock, the one the Rust programs take -- across processes and tasks
   alike, and lets it go last. A file is written whole to a staging
   file beside it and renamed over it, so a file is never half written.
4. **A token, fresh.** `access_token` and `id_token` take the lock,
   read the file, and answer the token if it is good for longer than
   the `valid_for` asked. Else they refresh -- the refresh token
   presented, the newest refresh token answered kept, the old one where
   none is -- write the file, let the lock go, and answer the new
   token. A new token good for no longer than `valid_for` is
   `too_short`. A refresh that answers no ID token leaves the identity
   with none -- `no_id_token`.

   A handshake presents the **access token**, bound to the identity's
   key on this host as RFC 9449 -- DPoP -- binds one. The key is
   ML-DSA-87, FIPS 204, and so is every proof it signs, RFC 9964. The
   token must be a JWT signed ML-DSA-87 naming its issuer, its subject
   and its expiry, as RFC 9068 lays one out. The ID token is read at the login for the
   subject, and no handshake reads it.
5. **Signed out.** A refresh the issuer refuses as `invalid_grant` is
   `signed_out`. The file is kept; a new login replaces it. Any other
   refusal is `refused`, with what the issuer said. An identity whose
   key on this host is missing, or of a former kind -- a P-256 key from
   before keys were ML-DSA-87 -- holds a refresh token no new key
   spends: its refusal is `rekeyed`, and the identity signs in again.
6. **Login.** `login` names the identity it signs in, takes its
   `.lock` before anything else, and holds it until the login ends,
   approved or not; `try_login` waits for no one, and is `held` at once
   while another holds it. It is OAuth's device authorization grant,
   RFC 8628, as a public client: the issuer's discovery document read,
   which must name the issuer exactly as given, which must be `https`,
   or `http` on a loopback host; a device code asked for; and
   `Pending.wait` polling the token endpoint at the interval, five
   seconds slower at each `slow_down`, until a person approves the code
   -- the identity written when the approval is for the identity named,
   and `other_subject` when it is for another -- or denies it
   (`denied`), or it expires (`expired`). The scope asked for gains
   `openid` and `offline_access` where it lacks them.
7. **The subject** is the ID token's `sub`, read without the signature
   checked: OpenID Connect Core §3.1.3.7 allows it for an ID token taken
   from the token endpoint itself, over TLS.
8. **The audience.** The access token is for what the login asked for
   as `resource`, RFC 8707's, asked again at every refresh.
9. **Verifying another end's access token** is `KeySets.verify` -- see
   `verify` for its own rules.
10. **A program's own side** is `Own`: what a civilization's or a provider's
    handshake is built on.
11. **A client's side** is `Presenter`: one identity presented, and the
    other end's token verified and held to its key -- a
    `wire.handshake` `Authenticator`.

`Token` is a token handed out: it has no way out but `expose`. `Key`
signs and shows its public half alone. The file's own record has no
public type at all. No token and no key is ever printed or logged here.
"""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

from .error import *
from .identities import *
from .key import *
from .login import *
from .name import *
from .own import *
from .path_name import *
from .presenter import *
from .token import *
from .verify import *

if TYPE_CHECKING:
    from . import verify as verify

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ("verify",))
