//! The requests over images, served: [`read`], the image itself and
//! everything read of it — its manifests, blobs, proof and DIVERGE.md
//! — from a provider or a remote civilization; [`push`], one built already
//! put into the civilization's Store on a provider, the provider's asks for it carried to the client; and
//! [`list`], what the civilization owns in its Stores, [`get`], one image
//! of them, [`delete`], one of them taken out, or some of its
//! platforms, and [`publish`], one or more sent to a registry as one
//! image, what the provider lacks brought onto it first as a push
//! brings it.

mod bring;
pub mod delete;
pub mod get;
pub mod join;
pub mod list;
pub mod merge;
pub mod publish;
pub mod push;
pub mod read;
