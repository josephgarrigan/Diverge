//! One run of the program.

use super::Error;
use crate::arguments::{Arguments, Command, Civilization, Own, Server, Viewer};
use crate::config;
use crate::lifecycle::{self, Program};

/// Run `diverge` as told: the root found; then, for `run`, `cli.yaml`
/// read, the civilization and the account selected, and the request put —
/// see [`run`](crate::run); for `identities`, the root's identities
/// signed in, listed or removed — see [`identities`](super::identities);
/// for `civilization` and `provider`, the program started on the root or
/// stopped — see [`lifecycle`]; for `civilization port`,
/// `civilization idle_seconds`, `civilization filesystem_identities`,
/// `civilization admins`, `civilization identity`,
/// `civilization postgres` and `civilization connections`, the one setting read
/// or written — see
/// [`setting`](super::setting); for `provider port`,
/// `provider identity`, `provider incoming`, `provider outgoing` and
/// `provider podman registries`, likewise — see [`provider`](super::provider);
/// for `viewer civilization` and for `cli civilizations` and `cli default`, the
/// one setting of the viewer's document or of the CLI's own — see
/// [`viewer`](super::viewer) and [`own`](super::own).
/// With no command the root is found and the run ends.
pub async fn run(arguments: Arguments) -> Result<(), Error> {
    let root = config::root(arguments.config).await?;
    match arguments.command {
        None => Ok(()),
        Some(Command::Run(run)) => {
            let config = config::load(&root).await?;
            let (civilization, account) = (run.civilization.clone(), run.account.clone());
            let selected = config::select(&config, civilization.as_deref(), account.as_deref())?;
            crate::run::run(&root, &selected, run).await?;
            Ok(())
        }
        Some(Command::Identities(command)) => super::identities::run(&root, command).await,
        Some(Command::IdentityDivergeNetwork(command)) => super::identity_diverge_network::run(&root, command).await,
        Some(Command::Civilization(Civilization::Lifecycle(action))) => {
            Ok(lifecycle::run(&root, Program::Civilization, action).await?)
        }
        Some(Command::Civilization(Civilization::Port(action))) => super::setting::port(&root, action).await,
        Some(Command::Civilization(Civilization::IdleSeconds(action))) => {
            super::setting::idle_seconds(&root, action).await
        }
        Some(Command::Civilization(Civilization::FilesystemIdentities(action))) => {
            super::setting::filesystem_identities(&root, action).await
        }
        Some(Command::Civilization(Civilization::Admins(action))) => super::setting::admins(&root, action).await,
        Some(Command::Civilization(Civilization::Identity(action))) => {
            super::setting::identity(&root, action).await
        }
        Some(Command::Civilization(Civilization::Postgres(action))) => {
            super::setting::postgres(&root, action).await
        }
        Some(Command::Civilization(Civilization::Connections(action))) => {
            super::setting::connections(&root, action).await
        }
        Some(Command::Provider(Server::Lifecycle(action))) => {
            Ok(lifecycle::run(&root, Program::Provider, action).await?)
        }
        Some(Command::Provider(Server::Port(action))) => super::provider::port(&root, action).await,
        Some(Command::Provider(Server::Identity(action))) => {
            super::provider::identity(&root, action).await
        }
        Some(Command::Provider(Server::Incoming(action))) => {
            super::provider::incoming(&root, action).await
        }
        Some(Command::Provider(Server::Outgoing(action))) => {
            super::provider::outgoing(&root, action).await
        }
        Some(Command::Provider(Server::Podman(action))) => {
            super::provider::podman(&root, action).await
        }
        Some(Command::Provider(Server::Containers(action))) => {
            super::provider::containers(&root, action).await
        }
        Some(Command::Provider(Server::Images(action))) => {
            super::provider::images(&root, action).await
        }
        Some(Command::Provider(Server::Expose(action))) => {
            super::provider::expose(&root, action).await
        }
        Some(Command::Provider(Server::Logging(action))) => {
            super::provider::logging(&root, action).await
        }
        Some(Command::Viewer(Viewer::Start { civilization, account })) => {
            // Handed on as the viewer's own arguments, after the root.
            let mut arguments = Vec::new();
            for (flag, value) in [("--civilization", civilization), ("--account", account)] {
                if let Some(value) = value {
                    arguments.push(flag.into());
                    arguments.push(value.into());
                }
            }
            Ok(lifecycle::start(&root, Program::Viewer, &arguments).await?)
        }
        Some(Command::Viewer(Viewer::Stop)) => Ok(lifecycle::stop(&root, Program::Viewer).await?),
        Some(Command::Viewer(Viewer::Port(action))) => super::viewer::port(&root, action).await,
        Some(Command::Viewer(Viewer::Redial(action))) => super::viewer::redial(&root, action).await,
        Some(Command::Viewer(Viewer::Civilizations(action))) => {
            super::own::civilizations::<config::Viewer>(&root, action).await
        }
        Some(Command::Viewer(Viewer::Default(action))) => {
            super::own::default::<config::Viewer>(&root, action).await
        }
        Some(Command::Cli(Own::Civilizations(action))) => super::own::civilizations::<config::Config>(&root, action).await,
        Some(Command::Cli(Own::Default(action))) => super::own::default::<config::Config>(&root, action).await,
        Some(Command::Update(asked)) => super::update::update(&root, asked).await,
    }
}
