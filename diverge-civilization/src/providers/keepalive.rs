//! Transport keepalive on every TCP socket the civilization holds: each it
//! dials a provider or another civilization on, and each it accepts.
//!
//! A provider that vanishes without closing — a laptop asleep, a
//! machine powered off, a cable pulled — leaves a socket that is open
//! on this end and never hears another byte. Without keepalive the
//! civilization would hold that provider connected for as long as it runs,
//! and never dial it again. TCP keepalive is the transport's own
//! answer: after `IDLE` of silence the kernel probes the peer every
//! `INTERVAL`, and a peer that answers none of the probes is a socket
//! the kernel resets, which the read side sees as the connection
//! ending — and the dial dials again. It is not a deadline on
//! anything the protocol does: a connection with nothing to say for a
//! week stays up for a week, so long as the provider is there. The
//! provider turns the same on, on its own end.
//!
//! A socket the civilization accepted is the same the other way round: a
//! client that vanished — another civilization among them — is a
//! connection that ends, and everything
//! open on it with it. See [`keepalive`].
//!
//! Every such socket also sends what it is given at once
//! (`TCP_NODELAY`): a frame held back until the peer has acknowledged
//! the last one waits on the peer's own delay, some forty milliseconds
//! at each hop, and an exchange of small frames is made of nothing
//! else.

use std::sync::Arc;
use std::time::Duration;

use rustls::{ClientConfig, RootCertStore};
use rustls_pki_types::ServerName;
use socket2::{SockRef, TcpKeepalive};
use tokio_rustls::TlsConnector;
use tokio::net::TcpStream;
use tokio_tungstenite::tungstenite;
use tokio_tungstenite::tungstenite::client::IntoClientRequest as _;
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream};

/// How long a socket is silent before the first probe.
pub const IDLE: Duration = Duration::from_secs(60);

/// How long between one probe and the next, once probing.
pub const INTERVAL: Duration = Duration::from_secs(15);

/// Turn keepalive on for `stream`, at [`IDLE`] and [`INTERVAL`], and
/// have it send at once. A socket that refuses the option is served without it: the option is
/// what notices a vanished peer sooner, and its absence is no reason
/// to refuse a connection.
pub fn keepalive(stream: &TcpStream) {
    let _ = stream.set_nodelay(true);
    let _ = SockRef::from(stream).set_tcp_keepalive(&TcpKeepalive::new().with_time(IDLE).with_interval(INTERVAL));
}

/// Dial `url` as [`connect_async`](tokio_tungstenite::connect_async)
/// does — the TCP connection to the URL's host and port, and the
/// WebSocket upgrade on it — with keepalive turned on between the
/// two. A socket that refuses the option is used without it. The
/// rules, by the URL's scheme:
///
/// 1. **`ws://`.** The port is `80` where the URL names none, and the
///    upgrade is made on the TCP connection as it is.
/// 2. **`wss://`.** The port is `443` where the URL names none, and
///    the upgrade is made beneath TLS: the provider's certificate is
///    verified for the URL's host against the roots compiled in, and
///    one that does not verify is the dial's failure. What stands
///    there is whatever answers TLS for the provider — the provider
///    itself, or a proxy in front of it — and the handshake of the
///    protocol, made within, is what says whose connection it is.
/// 3. **Any other scheme** is refused.
pub async fn connect(url: &str) -> Result<WebSocketStream<MaybeTlsStream<TcpStream>>, tungstenite::Error> {
    let request = url.into_client_request()?;
    let secure = match request.uri().scheme_str() {
        Some("ws") => false,
        Some("wss") => true,
        _ => return Err(tungstenite::Error::Url(tungstenite::error::UrlError::UnsupportedUrlScheme)),
    };
    let port = request.uri().port_u16().unwrap_or(if secure { 443 } else { 80 });
    let host = request.uri().host().ok_or(tungstenite::Error::Url(tungstenite::error::UrlError::NoHostName))?.to_string();
    let socket = TcpStream::connect(format!("{host}:{port}")).await.map_err(tungstenite::Error::Io)?;
    keepalive(&socket);
    let stream = if secure {
        // Rule 2.
        MaybeTlsStream::Rustls(secured(socket, &host).await.map_err(|error| tungstenite::Error::Io(std::io::Error::other(error)))?)
    } else {
        MaybeTlsStream::Plain(socket)
    };
    let (socket, _) = tokio_tungstenite::client_async_with_config(request, stream, Some(diverge_sdk::wire::connection::config())).await?;
    Ok(socket)
}

/// Rule 2 of [`connect`]: TLS on `socket`, the certificate verified
/// for `host` against the roots compiled in. Why it could not be
/// made, in a sentence.
async fn secured(socket: TcpStream, host: &str) -> Result<tokio_rustls::client::TlsStream<TcpStream>, String> {
    let mut roots = RootCertStore::empty();
    roots.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
    let config = ClientConfig::builder_with_provider(Arc::new(rustls::crypto::aws_lc_rs::default_provider()))
        .with_safe_default_protocol_versions()
        .map_err(|error| error.to_string())?
        .with_root_certificates(roots)
        .with_no_client_auth();
    let name = ServerName::try_from(host.to_string()).map_err(|error| format!("{host}: {error}"))?;
    TlsConnector::from(Arc::new(config)).connect(name, socket).await.map_err(|error| format!("TLS to {host} failed: {error}"))
}
