//! Printing the answers, each the moment it is had — to the process's
//! own streams, or kept for whoever runs the request as a library.

use std::io;

use serde::Serialize;
use serde_json::Value;
use tokio::io::{AsyncRead, AsyncWriteExt as _};

use super::Error;
use crate::jq;

/// Where the answers go, one compact JSON line per value, through the
/// jq program when there is one. Nothing is held back: a frame is
/// printed before the next is read, and a program's values are
/// written one by one as the program yields them.
///
/// It is the four ends a command has — its standard output, its
/// standard error, its standard input, and the code it exits with —
/// and they are one of two kinds, see [`Ends`]: the process's own,
/// which is what the `diverge` binary runs with, or kept, which is
/// what [`Line::run`](super::Line::run) runs with.
pub struct Emitter {
    /// The program, if any, compiled once for every frame.
    program: Option<jq::Program>,
    /// The four ends.
    ends: Ends,
}

/// The four ends of a command.
enum Ends {
    /// The process's own: stdout and stderr written and flushed as
    /// this says, stdin read, and an exit that is the process's.
    Process {
        /// Stdout.
        stdout: tokio::io::Stdout,
        /// Stderr.
        stderr: tokio::io::Stderr,
    },
    /// Kept: what would have been written is held, what would have
    /// been read is what was given, and the exit is a number kept.
    Kept {
        /// What stdout was written.
        stdout: Vec<u8>,
        /// What stderr was written.
        stderr: Vec<u8>,
        /// What stdin holds, until it is taken.
        input: Option<Vec<u8>>,
        /// The code a command exited with, where it exited with one of
        /// its own.
        code: Option<i32>,
    },
}

/// What a run printed, and the code the `diverge` binary would have
/// exited with: `0`, `1` for a failure that is the command's, or the
/// code of the command an `exec` ran.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Captured {
    /// What it wrote to its standard output.
    pub stdout: Vec<u8>,
    /// What it wrote to its standard error.
    pub stderr: Vec<u8>,
    /// The code it exited with.
    pub code: i32,
}

impl Emitter {
    /// An emitter over the process's own streams, printing through
    /// `filter`, compiled now — so a program that does not parse or
    /// compile is refused before any request is put — or printing
    /// every frame as it is.
    pub fn new(filter: Option<String>) -> Result<Emitter, Error> {
        let program = filter.as_deref().map(jq::Program::new).transpose()?;
        Ok(Emitter {
            program,
            ends: Ends::Process {
                stdout: tokio::io::stdout(),
                stderr: tokio::io::stderr(),
            },
        })
    }

    /// An emitter that keeps what is printed, to be had with
    /// [`finish`](Self::finish), its standard input holding `input`:
    /// nothing of the process's is written, read, or exited.
    pub fn kept(filter: Option<String>, input: Vec<u8>) -> Result<Emitter, Error> {
        let program = filter.as_deref().map(jq::Program::new).transpose()?;
        Ok(Emitter {
            program,
            ends: Ends::Kept {
                stdout: Vec::new(),
                stderr: Vec::new(),
                input: Some(input),
                code: None,
            },
        })
    }

    /// Whether what is printed is kept, and not the process's own.
    pub fn is_kept(&self) -> bool {
        matches!(self.ends, Ends::Kept { .. })
    }

    /// The frame as JSON, printed: see [`emit_value`](Self::emit_value).
    /// The frame's JSON, for the caller to read as well.
    pub async fn emit<T: Serialize>(&mut self, frame: &T) -> Result<Value, Error> {
        let value = serde_json::to_value(frame).map_err(Error::Json)?;
        self.emit_value(value.clone()).await?;
        Ok(value)
    }

    /// The value printed: as it is, one line, when there is no
    /// program; through the program otherwise — every value it
    /// yields, one line each, written and flushed as it is yielded, a
    /// `null` left out, so a frame the program yields nothing for, or
    /// only `null`, is not printed.
    pub async fn emit_value(&mut self, value: Value) -> Result<(), Error> {
        match &self.program {
            None => line(&mut self.ends, &value).await,
            Some(program) => {
                for value in program.run(value) {
                    let value = value?;
                    if value.is_null() {
                        continue;
                    }
                    line(&mut self.ends, &value).await?;
                }
                Ok(())
            }
        }
    }

    /// The command's standard input, to be read: the process's own, or
    /// what was given. Taken once; a second is at its end already.
    pub fn input(&mut self) -> Box<dyn AsyncRead + Send + Unpin> {
        match &mut self.ends {
            Ends::Process { .. } => Box::new(tokio::io::stdin()),
            Ends::Kept { input, .. } => Box::new(io::Cursor::new(input.take().unwrap_or_default())),
        }
    }

    /// `bytes` to the standard output, as they are, and not flushed:
    /// what a command run in a container wrote, raw.
    pub async fn raw_out(&mut self, bytes: &[u8]) -> io::Result<()> {
        match &mut self.ends {
            Ends::Process { stdout, .. } => stdout.write_all(bytes).await,
            Ends::Kept { stdout, .. } => {
                stdout.extend_from_slice(bytes);
                Ok(())
            }
        }
    }

    /// The standard output flushed.
    pub async fn raw_flush(&mut self) -> io::Result<()> {
        match &mut self.ends {
            Ends::Process { stdout, .. } => stdout.flush().await,
            Ends::Kept { .. } => Ok(()),
        }
    }

    /// `bytes` to the standard error, as they are, and not flushed.
    pub async fn raw_err(&mut self, bytes: &[u8]) -> io::Result<()> {
        match &mut self.ends {
            Ends::Process { stderr, .. } => stderr.write_all(bytes).await,
            Ends::Kept { stderr, .. } => {
                stderr.extend_from_slice(bytes);
                Ok(())
            }
        }
    }

    /// The command ends with `code`, a code of its own: an `exec`'s
    /// command's, a terminal's shell's, a frontend's `0` or `1`.
    ///
    /// The process's own: both streams are flushed and the process
    /// exits, here and now, and this does not return. It is not left
    /// to `main`: a command that fed its standard input to the civilization
    /// has a read of it still blocked, and a runtime that is shut down
    /// waits for that read, which may never come.
    ///
    /// Kept: the code is kept, for [`finish`](Self::finish), and this
    /// returns.
    pub async fn exit(&mut self, code: i32) {
        match &mut self.ends {
            Ends::Process { stdout, stderr } => {
                let _ = stdout.flush().await;
                let _ = stderr.flush().await;
                std::process::exit(code);
            }
            Ends::Kept { code: kept, .. } => *kept = Some(code),
        }
    }

    /// What was kept, the run having ended with `outcome`: a failure
    /// is its line on the standard error, `Error: …`, and the code
    /// `1`, as the `diverge` binary reports one. The process's own
    /// keeps nothing: it answers nothing printed, and the code.
    pub fn finish(self, outcome: Result<(), Error>) -> Captured {
        let (mut stdout, mut stderr, mut code) = (Vec::new(), Vec::new(), 0);
        if let Ends::Kept { stdout: out, stderr: err, code: kept, .. } = self.ends {
            (stdout, stderr, code) = (out, err, kept.unwrap_or(0));
        }
        if let Err(error) = outcome {
            stderr.extend_from_slice(failure(&error).as_bytes());
            code = 1;
        }
        Captured { stdout, stderr, code }
    }
}

/// The line the `diverge` binary reports a failed run with, on its
/// standard error.
pub(super) fn failure(error: &Error) -> String {
    format!("Error: {error}\n")
}

/// `value` as one compact JSON line: the process's stdout written and
/// flushed, or the line kept.
async fn line(ends: &mut Ends, value: &Value) -> Result<(), Error> {
    let mut line = serde_json::to_vec(value).map_err(Error::Json)?;
    line.push(b'\n');
    match ends {
        Ends::Process { stdout, .. } => {
            stdout.write_all(&line).await.map_err(Error::Stdout)?;
            stdout.flush().await.map_err(Error::Stdout)
        }
        Ends::Kept { stdout, .. } => {
            stdout.extend_from_slice(&line);
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;
    use tokio::io::AsyncReadExt as _;

    use super::*;

    #[tokio::test]
    async fn what_is_printed_is_kept_and_nothing_of_the_process_is_touched() {
        let mut emitter = Emitter::kept(None, b"a body".to_vec()).expect("no filter");
        assert!(emitter.is_kept());
        emitter.emit(&json!({ "created": "abc" })).await.expect("kept");
        emitter.emit_value(json!("listed")).await.expect("kept");
        emitter.raw_out(b"raw").await.expect("kept");
        emitter.raw_flush().await.expect("kept");
        emitter.raw_err(b"said on stderr\n").await.expect("kept");
        // Its standard input is what it was given, once.
        let (mut first, mut second) = (String::new(), String::new());
        emitter.input().read_to_string(&mut first).await.expect("read");
        emitter.input().read_to_string(&mut second).await.expect("read");
        assert_eq!((first.as_str(), second.as_str()), ("a body", ""));
        // An exit of its own is a number kept, and returns.
        emitter.exit(3).await;
        let kept = emitter.finish(Ok(()));
        assert_eq!(String::from_utf8_lossy(&kept.stdout), "{\"created\":\"abc\"}\n\"listed\"\nraw");
        assert_eq!((String::from_utf8_lossy(&kept.stderr).as_ref(), kept.code), ("said on stderr\n", 3));
    }

    #[tokio::test]
    async fn a_failure_is_the_binarys_own_line_and_its_code() {
        let mut emitter = Emitter::kept(None, Vec::new()).expect("no filter");
        emitter.emit_value(json!("added")).await.expect("kept");
        // What was printed before the failure is kept before it.
        let kept = emitter.finish(Err(Error::Timeout(5)));
        assert_eq!(String::from_utf8_lossy(&kept.stdout), "\"added\"\n");
        assert_eq!((String::from_utf8_lossy(&kept.stderr).as_ref(), kept.code), ("Error: the request was not complete within 5 seconds\n", 1));
        // Nothing printed and nothing wrong is nothing, and `0`.
        assert_eq!(Emitter::kept(None, Vec::new()).expect("no filter").finish(Ok(())), Captured { stdout: Vec::new(), stderr: Vec::new(), code: 0 });
        // A filter is the line's own, and a null it yields is not printed.
        let mut filtered = Emitter::kept(Some(".id".to_string()), Vec::new()).expect("a filter");
        filtered.emit(&json!({ "id": 7 })).await.expect("kept");
        filtered.emit(&json!({ "name": "x" })).await.expect("kept");
        assert_eq!(filtered.finish(Ok(())).stdout, b"7\n");
        assert!(Emitter::kept(Some(".[".to_string()), Vec::new()).is_err());
    }
}
