//! An agent template: what an agent is made from, held by its hash.
//!
//! A template is everything about an agent that is the
//! same for every one made from it and that its image does not say of
//! itself: the image, what a container of it is given beyond what the
//! image needs, the arguments, and, where the template names them, the
//! provider it runs on with the volumes it mounts there and its FUSE
//! mounts. What the image says of itself, in its
//! [document](crate::shared::containers::info::Document), no template
//! says again: the memory and the disk it needs. The shape is
//! [`Template`], written once here and typed by what it is for: its
//! `type`, the first member, is `"agent"` for an [agent
//! template](crate::daemon::endpoints::agents::templates). A [tool
//! template](crate::daemon::endpoints::tools::templates) is another
//! shape, the
//! [`dependencies::Template`](crate::shared::containers::dependencies::Template)
//! an agent's program declares, which carries no `type`: the two kinds
//! never hash the same, and each family makes, lists and deletes its
//! own. A
//! template that names no provider and no mount is the same template
//! on any daemon, hashing the same; one that names either is the
//! daemon's that knows the provider. What an agent's
//! create names is added beside the template's, and replaces none of
//! it.
//!
//! # The id is the template's hash
//!
//! The lowercase hexadecimal SHA-256 of the template's
//! [`canonical`](crate::shared::canonical) bytes — its compact JSON,
//! absent members omitted, the image's `references` absent too, since
//! one image under different names is one template, no whitespace,
//! every object key sorted at every depth, the `arguments` and every
//! map inside them included; see
//! [`Template::hashed`]. Sixty-four
//! characters. The daemon computes it on a create and
//! answers it; a caller may compute it the same way and need not.
//!
//! # The arguments are shown only where asked, and allowed
//!
//! A get and a list answer a template as a [`Shown`]: the template,
//! its `arguments` present only where the request said
//! `"arguments": true`, which takes the `arguments` action over the
//! template beside the `get` or the `list`.

mod shown;
mod template;

pub use shown::*;
pub use template::*;
