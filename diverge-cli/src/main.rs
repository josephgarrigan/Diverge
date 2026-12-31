//! The CLI binary.
//!
//! In order: the arguments are parsed — see
//! [`arguments`](diverge_cli::arguments) — the root found and the one
//! `cli.yaml` read — see [`config`](diverge_cli::config) — and the
//! command run — see [`cli`]. The runtime is built
//! here rather than attributed onto `main`, and a run that fails is
//! the one thing this prints, as the error returned.
//!
//! The command is not run on the thread the process starts on. That
//! thread's stack is the platform's to size — one mebibyte on Windows
//! — and a build with no optimisation keeps a command's whole future
//! on the stack as it is polled: the largest of them, the requests
//! over agents, overflowed it. So the command runs on a thread of its
//! own, whose stack is [`STACK`], and the runtime's workers have the
//! same, as the civilization's have.

use clap::Parser as _;
use diverge_cli::arguments::Arguments;
use diverge_cli::cli;

/// The stack a command runs on, and each of the runtime's workers
/// has: sixteen mebibytes, the civilization's own figure. The memory is
/// reserved, not used, until a stack grows into it.
const STACK: usize = 16 * 1024 * 1024;

fn main() -> Result<(), cli::Error> {
    let arguments = Arguments::parse();
    let command = std::thread::Builder::new()
        .name("command".to_string())
        .stack_size(STACK)
        .spawn(move || {
            let runtime = tokio::runtime::Builder::new_multi_thread()
                .thread_stack_size(STACK)
                .enable_all()
                .build()
                .map_err(cli::Error::Runtime)?;
            let outcome = runtime.block_on(cli::run(arguments));
            // Not waited for: a command that failed while its standard
            // input was being read has that read still blocked, and a
            // runtime dropped waits for it, which may never come.
            runtime.shutdown_background();
            outcome
        })
        .map_err(cli::Error::Runtime)?;
    match command.join() {
        Ok(outcome) => outcome,
        // The command panicked: the panic is this thread's too.
        Err(panic) => std::panic::resume_unwind(panic),
    }
}
