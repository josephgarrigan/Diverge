//! The request a run is: a template, as the provider protocol states a
//! container.

use diverge_sdk::civilization::endpoints::agents::create::client::request::Image as TemplateImage;
use diverge_sdk::civilization::endpoints::tools::templates::Template as ToolTemplate;
use diverge_sdk::civilization::key;
use diverge_sdk::civilization::template::Template;
use diverge_sdk::shared::containers::request;

/// The container to run: the template's image and arguments, the
/// `limits` — its memory and its disk, as
/// [`images::limits`](super::images::limits) sums what the image
/// needs and what the template adds — with the template's id and the
/// record's `index` among the records made from it, which
/// the container is told at its registration.
pub fn container<T>(template_id: &str, index: u64, template: &Template<T>, (memory, disk): (u64, u64)) -> request::Container {
    request::Container {
        image: image(&template.image),
        template: template_id.to_string(),
        which: request::Which::Index(index),
        memory,
        disk,
        arguments: template.arguments.clone(),
    }
}

/// The container a tool is: its template's image and
/// arguments, the `limits`, with the template's id and the tool's
/// `owner`, which the container is told at its registration.
pub fn tool_container(template_id: &str, owner: key::Owner, template: &ToolTemplate, (memory, disk): (u64, u64)) -> request::Container {
    request::Container {
        image: template.image.clone(),
        template: template_id.to_string(),
        which: request::Which::Owner(owner),
        memory,
        disk,
        arguments: template.arguments.clone(),
    }
}

/// A template's image as a run names it: the digest and every
/// reference, which the chooser judges a provider by before the
/// container is built — see
/// [`capable::registry`](super::capable::registry).
pub fn image(image: &TemplateImage) -> request::Image {
    request::Image {
        digest: image.digest.clone(),
        references: image
            .references
            .iter()
            .map(|reference| request::Reference {
                registry: reference.registry.clone(),
                name: reference.name.clone(),
            })
            .collect(),
    }
}
