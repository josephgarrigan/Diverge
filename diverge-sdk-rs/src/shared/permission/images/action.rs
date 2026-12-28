//! What is done with images.

use serde::{Deserialize, Serialize};

/// The actions over images, each the endpoint of the same name under
/// [`images`](crate::civilization::endpoints::images). Snake case on the
/// wire: `"push"`, `"get"`, `"list"`, `"delete"`, `"publish"`, `"merge"`. Reading an image is none of
/// them: [`images::read`](crate::civilization::endpoints::images::read) is
/// held over the providers and the civilizations it asks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Action {
    /// Push an image into the civilization's Store on a provider, as
    /// [`images::push`](crate::civilization::endpoints::images::push) does.
    Push,
    /// Get one image in a Store of the civilization's, as
    /// [`images::get`](crate::civilization::endpoints::images::get) does.
    Get,
    /// List the images in the civilization's Stores, as
    /// [`images::list`](crate::civilization::endpoints::images::list) does;
    /// the list sends what the grant reaches.
    List,
    /// Delete an image in a Store of the civilization's, or some of its
    /// platforms, as
    /// [`images::delete`](crate::civilization::endpoints::images::delete)
    /// does.
    Delete,
    /// Publish images to a registry from a provider, as
    /// [`images::publish`](crate::civilization::endpoints::images::publish)
    /// does: judged by the provider the publish is done on.
    Publish,
    /// Make one image of one or more in a Store of the civilization's, as
    /// [`images::merge`](crate::civilization::endpoints::images::merge)
    /// does: judged by the provider the image is made on.
    Merge,
}
