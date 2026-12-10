//! Rule 2: the agents' logs written by 1.0.2 brought forward.
//!
//! A 1.0.2 agent's log can hold `usage` items, a kind 1.0.3 no longer
//! has. A 1.0.3 daemon reads a log's lines strictly, so one such line
//! would fail every read of the log. This step removes them. It exists
//! for logs written by 1.0.2 alone, and is deleted in a later release.
//!
//! # Once, for the whole daemon
//!
//! 1. **The pass is done once.** When it has gone over every agent's
//!    log folder, the marker `.usage-removed` is made in the agents'
//!    book, `<dir>/agents/.usage-removed`. A start that finds it skips
//!    the step whole: no folder is walked for it and no file read. Its
//!    name is no decimal id, so [`owned`](super::owned) leaves it.
//! 2. **The marker is made last.** A daemon that dies during the pass
//!    finds no marker at its next start and does the pass again, which
//!    each folder's rules make safe to redo.
//!
//! # For one agent's log folder, in order
//!
//! 1. **A commit cut short is finished.** A folder holding the
//!    `upgrade` marker died between its renames: `log.next` is renamed
//!    over `log` where it is still there, `index.next` over `index`
//!    where it is still there, and the marker is removed.
//! 2. **A rewrite cut short is thrown away.** `log.next` or
//!    `index.next` without the marker is a rewrite that never
//!    committed, and is removed; `log` and `index` are as they were.
//! 3. **Detect, by bytes.** `log` is read in large chunks and searched
//!    for `"type":"usage"`, the compact form serde writes it in. A log
//!    where it does not occur is left untouched, at the cost of one
//!    read and no write.
//! 4. **Rewrite, in one pass.** `log` is streamed line by line into
//!    `log.next`. A line holding the bytes of rule 3 is parsed, and is
//!    a `usage` line when it is a JSON object whose `type` is `usage`
//!    (a text could hold the bytes): it is left out. Every other line
//!    is kept, in order, numbered by `logs_index` from `1` up — the
//!    first item of a log is numbered `1`, as
//!    [`append`](crate::logs::append) numbers it:
//!    - a line before the first left out keeps its number, and is
//!      copied byte for byte;
//!    - a line after it has its number rewritten in place, its bytes
//!      otherwise copied: it begins `{"logs_index":<digits>,`, as
//!      `append` writes it. A line that does not is parsed, its
//!      `logs_index` set, and written again as `append` writes one;
//!      one that is not a JSON object with a `logs_index` cannot be
//!      renumbered, and is the step's failure.
//!
//!    `index.next` is built beside it, sixteen bytes per kept line —
//!    its offset and length, big-endian — as `append` writes them. A
//!    last piece of `log` that no newline ends is the torn end of an
//!    append and is left out, as [`repair`](crate::logs::repair) would
//!    cut it. A log where no line proved a `usage` line has its `.next`
//!    files removed and is left untouched. Agent log items never name
//!    another item's `logs_index`, so renumbering changes nothing they
//!    say.
//! 5. **Commit.** Both `.next` files synced whole, the empty `upgrade`
//!    marker is made; then rule 1 is followed: `log.next` renamed over
//!    `log`, `index.next` over `index`, the marker removed.
//!
//! A file that cannot be read, written, renamed or removed, or a line
//! rule 4 cannot carry forward, fails the start as any integrity
//! failure does, the error naming the file.

use std::io;
use std::path::Path;

use serde_json::Value;
use tokio::fs::File;
use tokio::io::{AsyncBufReadExt as _, AsyncReadExt as _, AsyncWriteExt as _, BufReader, BufWriter};

use super::Error;
use crate::logs;

/// The bytes a `usage` item's `type` is written as.
const USAGE: &[u8] = br#""type":"usage""#;

/// The bytes every line `append` writes begins with, before its
/// `logs_index`.
const PREFIX: &[u8] = br#"{"logs_index":"#;

/// How many bytes are read, or buffered, at a time.
const CHUNK: usize = 1 << 20;

/// The marker of the whole pass, in the agents' book.
const DONE: &str = ".usage-removed";

/// The marker one folder's rewrite is committed under.
const MARKER: &str = "upgrade";

/// Whether the pass is done already: the marker of the whole pass,
/// under the daemon's logs directory `logs`, is there.
pub async fn upgraded(logs: &Path) -> Result<bool, Error> {
    exists(&logs.join("agents").join(DONE)).await
}

/// The pass marked done, under the daemon's logs directory `logs`:
/// the whole-pass rule 1, made last.
pub async fn mark_upgraded(logs: &Path) -> Result<(), Error> {
    let book = logs.join("agents");
    tokio::fs::create_dir_all(&book).await.map_err(|source| Error::Folder { path: book.clone(), source })?;
    let done = book.join(DONE);
    let made = File::create(&done).await.map_err(|source| logs::Error::io(&done, source))?;
    made.sync_all().await.map_err(|source| logs::Error::io(&done, source))?;
    Ok(())
}

/// The agent's log folder `dir` brought forward from 1.0.2, by the
/// folder's rules of this module.
pub async fn upgrade(dir: &Path) -> Result<(), Error> {
    let log_path = dir.join("log");
    let index_path = dir.join("index");
    let log_next = dir.join("log.next");
    let index_next = dir.join("index.next");
    let marker = dir.join(MARKER);
    if exists(&marker).await? {
        // Rule 1.
        commit(&log_next, &log_path, &index_next, &index_path, &marker).await?;
    } else {
        // Rule 2.
        remove(&log_next).await?;
        remove(&index_next).await?;
    }
    // Rule 3.
    if !holds_bytes(&log_path).await? {
        return Ok(());
    }
    // Rule 4.
    if !rewrite(&log_path, &log_next, &index_next).await? {
        remove(&log_next).await?;
        remove(&index_next).await?;
        return Ok(());
    }
    // Rule 5.
    let made = File::create(&marker).await.map_err(|source| logs::Error::io(&marker, source))?;
    made.sync_all().await.map_err(|source| logs::Error::io(&marker, source))?;
    drop(made);
    commit(&log_next, &log_path, &index_next, &index_path, &marker).await
}

/// Rule 1: each `.next` file still there renamed over its own, then
/// the marker removed.
async fn commit(log_next: &Path, log_path: &Path, index_next: &Path, index_path: &Path, marker: &Path) -> Result<(), Error> {
    for (from, to) in [(log_next, log_path), (index_next, index_path)] {
        if exists(from).await? {
            tokio::fs::rename(from, to).await.map_err(|source| logs::Error::io(from, source))?;
        }
    }
    remove(marker).await
}

/// Rule 3: whether the bytes of a `usage` item's `type` occur in
/// `log_path`, read a chunk at a time, each chunk searched with the
/// end of the one before so an occurrence across the two is found. No
/// `log` holds none.
async fn holds_bytes(log_path: &Path) -> Result<bool, Error> {
    let mut file = match File::open(log_path).await {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(false),
        Err(source) => return Err(logs::Error::io(log_path, source).into()),
    };
    let carry = USAGE.len() - 1;
    let mut buffer = vec![0u8; CHUNK + carry];
    let mut kept = 0;
    loop {
        let read = file.read(&mut buffer[kept..]).await.map_err(|source| logs::Error::io(log_path, source))?;
        if read == 0 {
            return Ok(false);
        }
        let filled = kept + read;
        if contains(&buffer[..filled]) {
            return Ok(true);
        }
        kept = carry.min(filled);
        buffer.copy_within(filled - kept..filled, 0);
    }
}

/// Whether `bytes` hold the bytes of a `usage` item's `type`.
fn contains(bytes: &[u8]) -> bool {
    bytes.windows(USAGE.len()).any(|window| window == USAGE)
}

/// Whether the line, which holds the bytes of rule 3, is a `usage`
/// item: a JSON object whose `type` is `usage`.
fn is_usage(line: &[u8]) -> bool {
    serde_json::from_slice::<Value>(line).is_ok_and(|value| value.get("type").and_then(Value::as_str) == Some("usage"))
}

/// Rule 4: `log.next` and `index.next` written from `log`, each synced
/// whole; whether any line was left out.
async fn rewrite(log_path: &Path, log_next: &Path, index_next: &Path) -> Result<bool, Error> {
    let source = File::open(log_path).await.map_err(|source| logs::Error::io(log_path, source))?;
    let mut reader = BufReader::with_capacity(CHUNK, source);
    let created = File::create(log_next).await.map_err(|source| logs::Error::io(log_next, source))?;
    let mut log = BufWriter::with_capacity(CHUNK, created);
    let mut index = Vec::new();
    let mut line = Vec::new();
    let mut number = 0u64;
    let mut logs_index = 0u64;
    let mut removed = 0u64;
    let mut offset = 0u64;
    loop {
        line.clear();
        let read = reader.read_until(b'\n', &mut line).await.map_err(|source| logs::Error::io(log_path, source))?;
        // The end, or the torn end of an append.
        if read == 0 || line.last() != Some(&b'\n') {
            break;
        }
        number += 1;
        if contains(&line) && is_usage(&line) {
            removed += 1;
            continue;
        }
        logs_index += 1;
        let renumbered;
        let written: &[u8] = if removed == 0 {
            &line
        } else {
            renumbered = renumber(&line, logs_index).map_err(|why| Error::Line {
                path: log_path.to_path_buf(),
                number,
                why,
            })?;
            &renumbered
        };
        log.write_all(written).await.map_err(|source| logs::Error::io(log_next, source))?;
        let length = written.len() as u64;
        index.extend_from_slice(&offset.to_be_bytes());
        index.extend_from_slice(&length.to_be_bytes());
        offset += length;
    }
    log.flush().await.map_err(|source| logs::Error::io(log_next, source))?;
    log.get_ref().sync_all().await.map_err(|source| logs::Error::io(log_next, source))?;
    drop(log);
    let mut file = File::create(index_next).await.map_err(|source| logs::Error::io(index_next, source))?;
    file.write_all(&index).await.map_err(|source| logs::Error::io(index_next, source))?;
    file.sync_all().await.map_err(|source| logs::Error::io(index_next, source))?;
    Ok(removed > 0)
}

/// The newline-ended `line` numbered `logs_index`: its number rewritten
/// in place where it begins as `append` writes one, else parsed, set
/// and written again as `append` writes one. Why it could not be, else.
fn renumber(line: &[u8], logs_index: u64) -> Result<Vec<u8>, String> {
    if let Some(rest) = line.strip_prefix(PREFIX) {
        let digits = rest.iter().take_while(|byte| byte.is_ascii_digit()).count();
        if digits > 0 && rest.get(digits) == Some(&b',') {
            let mut renumbered = Vec::with_capacity(line.len() + 20);
            renumbered.extend_from_slice(PREFIX);
            renumbered.extend_from_slice(logs_index.to_string().as_bytes());
            renumbered.extend_from_slice(&rest[digits..]);
            return Ok(renumbered);
        }
    }
    let mut value: Value = serde_json::from_slice(line).map_err(|error| error.to_string())?;
    let Some(slot) = value.as_object_mut().and_then(|object| object.get_mut("logs_index")) else {
        return Err("no `logs_index` in it".to_string());
    };
    *slot = Value::from(logs_index);
    let mut renumbered = serde_json::to_vec(&value).map_err(|error| error.to_string())?;
    renumbered.push(b'\n');
    Ok(renumbered)
}

/// Whether there is a file at `path`.
async fn exists(path: &Path) -> Result<bool, Error> {
    Ok(tokio::fs::try_exists(path).await.map_err(|source| logs::Error::io(path, source))?)
}

/// The file at `path` removed, where there is one.
async fn remove(path: &Path) -> Result<(), Error> {
    match tokio::fs::remove_file(path).await {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(source) => Err(logs::Error::io(path, source).into()),
    }
}
