//! An identity's key: the private half of what its tokens are bound
//! to.

use std::io;

use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use ml_dsa::{B32, ExpandedSigningKey, MlDsa87};
use rand::Rng as _;
use serde::{Deserialize, Serialize};
use tokio::io::AsyncWriteExt as _;
use zeroize::{Zeroize as _, Zeroizing};

use super::Error;
use super::name::Paths;
use crate::wire::frame::auth::{PUBLIC_KEY_LEN, SIGNATURE_LEN, THUMBPRINT_LEN};
use crate::wire::handshake::{Signer, thumbprint};

/// An identity's key on this host: an ML-DSA-87 key pair, FIPS 204,
/// whose public half every access token of the identity is bound to —
/// by its thumbprint, in the token's `cnf.jkt` — and whose private
/// half signs each proof sent to the issuer and each handshake the
/// identity is presented in. The rules:
///
/// 1. **One per identity, per place it is kept.** The key is kept with
///    the identity — beside its file, as `<subject>.key` — and never
///    leaves. The same identity signed in on another host, or in a
///    program's own [`Storage`](super::Storage), has another key there.
/// 2. **Made by itself, when first needed.** A login makes the key
///    where the identity has none, and so does the first token asked
///    for of an identity that was signed in before it had one. It is
///    kept once the issuer has answered a token bound to it. Nothing
///    else makes a key, and nobody is asked to.
/// 3. **Never replaced.** A key that exists is the identity's for as
///    long as the identity is on the host: the issuer binds the
///    identity's refresh token to it at the login, and no other key
///    spends that refresh token. An identity whose key file was taken
///    away signs in again.
/// 4. **A key of another kind is none.** A key file that holds a
///    P-256 key or an Ed25519 key — `kty` `EC` or `OKP`, what a key
///    was before keys were ML-DSA-87 — is read as no key, and replaced
///    by a new one. The refresh token the issuer bound to the former
///    key is spent by no other, so the identity signs in again — see
///    [`Error::Rekeyed`].
/// 5. **Sent only as its public half.** The public half goes to the
///    issuer inside each proof, and to a peer in each handshake. The
///    private half is read by this module, to sign, and by the storage
///    that keeps it.
/// 6. **Kept as the file is.** Written whole to a staging file, made
///    owner-only, and renamed over the key, under the identity's lock.
///    The file is the key as a private JSON Web Key of RFC 9964,
///    pretty-printed: `kty` `AKP`, `alg` `ML-DSA-87`, `pub` the public
///    key's 2592 bytes and `priv` the 32-byte seed of FIPS 204
///    Algorithm 1 the key is made from, each as unpadded base64url. A
///    file whose `pub` is not its `priv`'s is not a key this module
///    wrote.
/// 7. **Gone with the identity.** Removing an identity removes its
///    key.
/// 8. **Hedged signatures.** Each signature is FIPS 204 Algorithm 2,
///    `ML-DSA.Sign`, pure, with the empty context, hedged with 32
///    fresh bytes of the system's randomness.
///
/// It has no `Serialize` and no `Display`, its `Debug` prints
/// `Key(<hidden>)`, and its memory is zeroed when it is dropped.
#[derive(Clone)]
pub struct Key {
    /// The seed the key is made from, what the file keeps.
    seed: Zeroizing<[u8; 32]>,
    /// The private key, expanded from the seed.
    signing: ExpandedSigningKey<MlDsa87>,
    /// The public key, encoded.
    public: Box<[u8; PUBLIC_KEY_LEN]>,
}

/// The key's file: a JSON Web Key with its private part. A key of a
/// former kind has no `alg`, `pub` or `priv`, and its `kty` is all
/// this reads of one.
#[derive(Serialize, Deserialize)]
struct Stored {
    kty: String,
    #[serde(default)]
    alg: String,
    /// The public key, as unpadded base64url.
    #[serde(default, rename = "pub")]
    public: String,
    /// The seed, as unpadded base64url.
    #[serde(default, rename = "priv")]
    private: String,
}

/// The private part is zeroed as the file's contents are let go.
impl Drop for Stored {
    fn drop(&mut self) {
        self.private.zeroize();
    }
}

/// The key type every key here is, RFC 9964.
const KTY: &str = "AKP";

/// The algorithm every key here is for, RFC 9964.
const ALG: &str = "ML-DSA-87";

/// The key types of the keys of former kinds — rule 4: P-256, and
/// Ed25519.
const FORMER: [&str; 2] = ["EC", "OKP"];

impl Key {
    /// The key the 32-byte `seed` makes: FIPS 204 Algorithm 6,
    /// `ML-DSA.KeyGen_internal`.
    pub fn from_seed(seed: Zeroizing<[u8; 32]>) -> Key {
        let signing = ExpandedSigningKey::<MlDsa87>::from_seed(&B32::from(*seed));
        let public = Box::new(signing.verifying_key().encode().into());
        Key { seed, signing, public }
    }

    /// The seed the key is made from: the key itself, for a
    /// [`Storage`](super::Storage) to keep, and for nothing else.
    pub fn seed(&self) -> &[u8; 32] {
        &self.seed
    }

    /// A new key, from 32 bytes of the system's randomness.
    pub(super) fn generate() -> Key {
        let mut seed = Zeroizing::new([0u8; 32]);
        rand::rng().fill_bytes(seed.as_mut());
        Key::from_seed(seed)
    }

    /// The public half: the encoded ML-DSA-87 public key, 2592 bytes.
    pub fn public(&self) -> [u8; PUBLIC_KEY_LEN] {
        *self.public
    }

    /// The public half as the JSON Web Key a proof carries, RFC 9964:
    /// `{"kty":"AKP","alg":"ML-DSA-87","pub":"…"}`, those three members
    /// and no other.
    pub fn jwk(&self) -> String {
        format!(r#"{{"kty":"{KTY}","alg":"{ALG}","pub":"{}"}}"#, URL_SAFE_NO_PAD.encode(*self.public))
    }

    /// The public half's RFC 7638 thumbprint: what a token bound to
    /// this key carries as `cnf.jkt`.
    pub fn thumbprint(&self) -> [u8; THUMBPRINT_LEN] {
        thumbprint(&self.public)
    }
}

impl Signer for Key {
    fn sign(&self, message: &[u8]) -> [u8; SIGNATURE_LEN] {
        self.signing
            .sign_randomized(message, &[], &mut rand::rng())
            .expect("the empty context and the system's randomness sign any message")
            .encode()
            .into()
    }
}

impl std::fmt::Debug for Key {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Key(<hidden>)")
    }
}

/// The key at `paths`, or `None` when there is no such file, or the
/// file holds a key of a former kind — rule 4. Any other file that is
/// not a key this module wrote is [`Error::Key`]. The caller holds the
/// lock.
pub(super) async fn read(paths: &Paths) -> Result<Option<Key>, Error> {
    let bytes = match tokio::fs::read(&paths.key).await {
        Ok(bytes) => Zeroizing::new(bytes),
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(source) => return Err(Error::Io { path: paths.key.clone(), source }),
    };
    let not_one = |why: &str| Error::Key { path: paths.key.clone(), why: why.to_string() };
    let stored: Stored = serde_json::from_slice(&bytes).map_err(|error| not_one(&error.to_string()))?;
    if FORMER.contains(&stored.kty.as_str()) {
        return Ok(None);
    }
    if stored.kty != KTY || stored.alg != ALG {
        return Err(not_one("it is not an ML-DSA-87 key"));
    }
    let seed = Zeroizing::new(URL_SAFE_NO_PAD.decode(stored.private.as_bytes()).map_err(|_| not_one("its private part is not base64url"))?);
    let seed: [u8; 32] = seed.as_slice().try_into().map_err(|_| not_one("its private part is not a 32-byte seed"))?;
    let key = Key::from_seed(Zeroizing::new(seed));
    // The public part is the private part's own: a file whose two
    // halves disagree was not written here.
    if URL_SAFE_NO_PAD.encode(*key.public) != stored.public {
        return Err(not_one("its public part is not its private part's"));
    }
    Ok(Some(key))
}

/// Write `key` at `paths`, as rule 6 says. The caller holds the lock,
/// and the folder exists.
pub(super) async fn write(paths: &Paths, key: &Key) -> Result<(), Error> {
    let staging = &paths.key_staging;
    let failed = |source| Error::Io { path: staging.clone(), source };
    let stored = Stored {
        kty: KTY.to_string(),
        alg: ALG.to_string(),
        public: URL_SAFE_NO_PAD.encode(*key.public),
        private: URL_SAFE_NO_PAD.encode(*key.seed),
    };
    let bytes = Zeroizing::new(serde_json::to_vec_pretty(&stored).map_err(|source| Error::Json { path: staging.clone(), source })?);
    let mut options = tokio::fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    options.mode(0o600);
    let mut file = options.open(staging).await.map_err(failed)?;
    file.write_all(&bytes).await.map_err(failed)?;
    file.sync_all().await.map_err(failed)?;
    drop(file);
    tokio::fs::rename(staging, &paths.key).await.map_err(|source| Error::Io { path: paths.key.clone(), source })
}
