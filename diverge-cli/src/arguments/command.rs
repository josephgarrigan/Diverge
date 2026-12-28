//! What `diverge` does.

use clap::Subcommand;

use super::{Civilization, Identities, IdentityDivergeNetwork, Own, Server, Update, Viewer};
use crate::run::Run;

/// The commands. Every request of the civilization's wire goes under
/// [`Run`](Self::Run). Each program is its own command, and its
/// settings are worked on one at a time, each
/// setting a command beneath [`Civilization`](Self::Civilization),
/// [`Provider`](Self::Provider), [`Viewer`](Self::Viewer) or
/// [`Cli`](Self::Cli); none is worked on whole. The civilization and the provider on this host
/// are also started and stopped under their commands. The host's identities are
/// [`Identities`](Self::Identities).
#[derive(Debug, Clone, PartialEq, Eq, Subcommand)]
pub enum Command {
    /// Put one request to a civilization, as an account of it: see
    /// [`run`](crate::run).
    Run(Run),
    /// Sign in, list or remove an OpenID Connect identity under the
    /// root, the one store of identities every Diverge program on the
    /// host shares, or print one's access token: `token` prints a
    /// token, and no other command does.
    #[command(subcommand)]
    Identities(Identities),
    /// Work on this host's accounts at `identity.diverge.network`,
    /// Diverge's own OpenID Connect provider, and ask it as one: see
    /// [`identity_diverge_network`](crate::cli::identity_diverge_network).
    #[command(name = "identity.diverge.network", subcommand)]
    IdentityDivergeNetwork(IdentityDivergeNetwork),
    /// Start or stop the civilization on the root, or read or write one
    /// setting of it: see
    /// [`lifecycle`](crate::lifecycle) and
    /// [`setting`](crate::cli::setting).
    #[command(subcommand)]
    Civilization(Civilization),
    /// Start or stop the provider on the root, or read or write one
    /// setting of it: see
    /// [`lifecycle`](crate::lifecycle) and
    /// [`provider`](crate::cli::provider).
    #[command(subcommand)]
    Provider(Server),
    /// Start or stop the viewer on the root, or read or write one
    /// setting of it: see [`lifecycle`](crate::lifecycle),
    /// [`viewer`](crate::cli::viewer) and [`own`](crate::cli::own).
    #[command(subcommand)]
    Viewer(Viewer),
    /// Read or write one setting of the CLI itself — its
    /// civilizations, what each is, and which is the default: see
    /// [`own`](crate::cli::own).
    #[command(subcommand)]
    Cli(Own),
    /// Replace the Diverge programs on this host with another
    /// version's: the next one up, or the one named. Refused while
    /// the civilization, the provider or the viewer is running. See
    /// [`update`](crate::cli::update).
    Update(Update),
}
