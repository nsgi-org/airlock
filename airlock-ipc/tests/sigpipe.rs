use airlock_ipc::{Error, handshake};
use std::os::unix::net::UnixStream;

/// Rust ignores `SIGPIPE` before `main`, and a host may not.
fn main() {
    // SAFETY: `SIG_DFL` installs no handler.
    unsafe { libc::signal(libc::SIGPIPE, libc::SIG_DFL) };
    let (shim, runner) = UnixStream::pair().unwrap();
    drop(runner);
    assert!(matches!(handshake(&shim), Err(Error::Disconnected)));
}
