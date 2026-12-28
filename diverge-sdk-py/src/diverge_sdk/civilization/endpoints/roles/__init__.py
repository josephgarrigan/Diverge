"""Roles: named lists of grants, held by accounts.

A ROLE is a name and a list of grants, each
a permission over one kind of thing the civilization holds. An
account holds zero or more
roles, and may do what any grant of any role it holds allows: the
union, with nothing that denies, so the order of roles and of grants
never matters, and an account with no role may do nothing. A role
holds no roles. One role per name, and the name is what every
request names the role by; naming a role in an account's `roles`, at
the account's create or edit, takes the `grant` grant over the role.

`create` makes one; `get` answers one as a list would; `list`
lists them, narrowed; `delete` removes one no account holds;
`edit` changes its description or replaces its grants whole, which
every account holding it is judged by from then on; `tag` and
`untag` change its tags. What a list and a get report is a
`Role`: the role with its grants,
and the accounts that hold it."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

if TYPE_CHECKING:
    from . import (
        create as create,
        delete as delete,
        edit as edit,
        get as get,
        list as list,
        tag as tag,
        untag as untag,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ('create', 'delete', 'edit', 'get', 'list', 'tag', 'untag', ))
