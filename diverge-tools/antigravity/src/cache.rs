//! Chunked Postgres binary cache for Antigravity App packages and saved state.

use std::time::Duration;

use futures_util::StreamExt as _;
use sha2::{Digest as _, Sha256};
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::sync::OnceCell;

use crate::store;

const PIECE: usize = 4 * 1024 * 1024;
const AT_ONCE: usize = 4;
const REACH: Duration = Duration::from_secs(30);

const CREATE_HEADER: &str = "CREATE TABLE IF NOT EXISTS antigravity_package (\
    platform text PRIMARY KEY, \
    version text NOT NULL, \
    package text NOT NULL, \
    sha256 text NOT NULL, \
    bytes bigint NOT NULL, \
    pieces integer NOT NULL, \
    cached_at timestamptz NOT NULL DEFAULT now())";

const CREATE_PIECES: &str = "CREATE TABLE IF NOT EXISTS antigravity_package_pieces (\
    platform text NOT NULL, \
    seq integer NOT NULL, \
    data bytea NOT NULL, \
    PRIMARY KEY (platform, seq))";

#[derive(Debug, Clone)]
pub struct Entry {
    pub version: String,
    pub package: String,
    pub sha256: String,
    pub bytes: i64,
    pub pieces: i32,
}

async fn pool() -> Result<&'static sqlx::PgPool, String> {
    static MADE: OnceCell<()> = OnceCell::const_new();
    let pool = store::pool().await?;
    MADE.get_or_try_init(|| async {
        sqlx::query(CREATE_HEADER)
            .execute(pool)
            .await
            .map_err(|error| error.to_string())?;
        sqlx::query(CREATE_PIECES)
            .execute(pool)
            .await
            .map_err(|error| error.to_string())?;
        Ok::<_, String>(())
    })
    .await?;
    Ok(pool)
}

pub async fn find(platform: &str) -> Result<Option<Entry>, String> {
    let row: Option<(String, String, String, i64, i32)> = sqlx::query_as(
        "SELECT version, package, sha256, bytes, pieces FROM antigravity_package WHERE platform = $1",
    )
    .bind(platform)
    .fetch_optional(pool().await?)
    .await
    .map_err(|error| error.to_string())?;
    Ok(row.map(|(version, package, sha256, bytes, pieces)| Entry {
        version,
        package,
        sha256,
        bytes,
        pieces,
    }))
}

pub async fn reach(platform: &str) -> Result<Option<Entry>, String> {
    let until = tokio::time::Instant::now() + REACH;
    loop {
        match tokio::time::timeout_at(until, find(platform)).await {
            Ok(Ok(entry)) => return Ok(entry),
            Ok(Err(_)) if tokio::time::Instant::now() + Duration::from_secs(2) < until => {
                tokio::time::sleep(Duration::from_secs(2)).await
            }
            Ok(Err(why)) => return Err(why),
            Err(_) => return Err("the database did not answer".to_string()),
        }
    }
}

pub async fn restore(platform: &str, entry: &Entry, path: &str) -> Result<(), String> {
    let pool = pool().await?;
    let mut file = tokio::fs::File::create(path)
        .await
        .map_err(|error| format!("{path} could not be made: {error}"))?;
    let mut bytes: i64 = 0;
    let mut hasher = Sha256::new();
    let mut read = futures_util::stream::iter(0..entry.pieces)
        .map(|seq| async move {
            let piece: Option<(Vec<u8>,)> = sqlx::query_as(
                "SELECT data FROM antigravity_package_pieces WHERE platform = $1 AND seq = $2",
            )
            .bind(platform)
            .bind(seq)
            .fetch_optional(pool)
            .await
            .map_err(|error| error.to_string())?;
            let (data,) = piece.ok_or_else(|| format!("missing cached piece {seq} for {platform}"))?;
            Ok::<_, String>(data)
        })
        .buffered(AT_ONCE);

    while let Some(chunk) = read.next().await {
        let data = chunk?;
        bytes += data.len() as i64;
        hasher.update(&data);
        file.write_all(&data)
            .await
            .map_err(|error| format!("{path} write failed: {error}"))?;
    }
    file.flush()
        .await
        .map_err(|error| format!("{path} flush failed: {error}"))?;

    if bytes != entry.bytes {
        return Err(format!(
            "cached size mismatch for {platform}: expected {}, got {bytes}",
            entry.bytes
        ));
    }
    let digest: String = hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    if digest != entry.sha256 {
        return Err(format!("cached sha256 mismatch for {platform}"));
    }
    Ok(())
}

pub async fn keep(
    platform: &str,
    version: &str,
    package: &str,
    path: &str,
) -> Result<(String, i64), String> {
    let pool = pool().await?;
    let mut file = tokio::fs::File::open(path)
        .await
        .map_err(|error| format!("{path} could not be opened: {error}"))?;

    let mut hasher = Sha256::new();
    let mut tx = pool.begin().await.map_err(|error| error.to_string())?;
    sqlx::query("DELETE FROM antigravity_package_pieces WHERE platform = $1")
        .bind(platform)
        .execute(&mut *tx)
        .await
        .map_err(|error| error.to_string())?;

    let mut buf = vec![0u8; PIECE];
    let mut seq = 0i32;
    let mut total = 0i64;
    loop {
        let mut filled = 0;
        while filled < PIECE {
            let n = file
                .read(&mut buf[filled..])
                .await
                .map_err(|error| format!("{path} read failed: {error}"))?;
            if n == 0 {
                break;
            }
            filled += n;
        }
        if filled == 0 {
            break;
        }
        let slice = &buf[..filled];
        hasher.update(slice);
        total += filled as i64;
        sqlx::query(
            "INSERT INTO antigravity_package_pieces (platform, seq, data) VALUES ($1, $2, $3)",
        )
        .bind(platform)
        .bind(seq)
        .bind(slice)
        .execute(&mut *tx)
        .await
        .map_err(|error| error.to_string())?;
        seq += 1;
    }

    let digest: String = hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();

    sqlx::query(
        "INSERT INTO antigravity_package (platform, version, package, sha256, bytes, pieces) \
         VALUES ($1, $2, $3, $4, $5, $6) \
         ON CONFLICT (platform) DO UPDATE SET \
         version = EXCLUDED.version, package = EXCLUDED.package, sha256 = EXCLUDED.sha256, \
         bytes = EXCLUDED.bytes, pieces = EXCLUDED.pieces, cached_at = now()",
    )
    .bind(platform)
    .bind(version)
    .bind(package)
    .bind(&digest)
    .bind(total)
    .bind(seq)
    .execute(&mut *tx)
    .await
    .map_err(|error| error.to_string())?;

    tx.commit().await.map_err(|error| error.to_string())?;
    Ok((digest, total))
}
