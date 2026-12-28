//! The civilization binary.
//!
//! In order: the root is found and the one `civilization.yaml` read — see
//! [`config`](diverge_civilization::config) — and the civilization run on it,
//! under `<root>/civilization/`, until it is told to stop — see
//! [`serve`](diverge_civilization::serve). The runtime is built here rather
//! than attributed onto `main`, and a start that fails is the one
//! thing this prints, as the error returned.

use diverge_civilization::config;
use diverge_civilization::serve;

fn main() -> Result<(), serve::Error> {
    // The workers' stacks are sixteen mebibytes each, eight times the
    // runtime's own two: a build with no optimisation keeps a request's
    // whole future on the stack as it is polled, and the largest of
    // them overflowed two on macOS. The memory is reserved, not used,
    // until a stack grows into it.
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .thread_stack_size(16 * 1024 * 1024)
        .enable_all()
        .build()
        .map_err(serve::Error::Runtime)?;
    runtime.block_on(async {
        let root = config::root(std::env::args_os().skip(1)).await?;
        let config = config::load(&root).await?;
        serve::run(config, root).await
    })
}
