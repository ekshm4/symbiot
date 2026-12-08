//! Fixed SSH stdio relay to an existing Agent socket. Never starts a daemon,
//! changes identity, opens a TCP port, confirms actions or interprets RPC data.
use std::{
    io::{self, Read, Write},
    os::unix::net::UnixStream,
    path::Path,
};
pub const READY: &str = "SYMBIOT_RELAY_READY\n";
// A request/response transport must forward each available chunk immediately.
// Explicit writes also flush stdout's userspace buffer while the stream stays open.
fn pump(mut from: impl Read, mut to: impl Write) -> io::Result<()> {
    let mut buffer = [0u8; 8192];
    loop {
        let n = match from.read(&mut buffer) {
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            result => result?,
        };
        if n == 0 {
            return Ok(());
        }
        to.write_all(&buffer[..n])?;
        to.flush()?;
    }
}
pub fn run(path: &Path) -> io::Result<()> {
    let stream = UnixStream::connect(path)?;
    let input = stream.try_clone()?;
    let shutdown = stream.try_clone()?;
    io::stdout().write_all(READY.as_bytes())?;
    io::stdout().flush()?;
    std::thread::spawn(move || {
        let _ = pump(io::stdin().lock(), &input);
        // A finite SSH input may end immediately after a request. Keep the
        // read half open until the Agent has sent its response.
        let _ = input.shutdown(std::net::Shutdown::Write);
    });
    let result = pump(&stream, io::stdout().lock());
    let _ = shutdown.shutdown(std::net::Shutdown::Both);
    result
}
