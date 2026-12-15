use crate::Error;
use crate::socket::send_all_nosignal;
use std::io::Read;
use std::os::unix::net::UnixStream;

/// The IPC is versioned with the crates implementing it.
pub(crate) const VERSION: &str = env!("CARGO_PKG_VERSION");

/// On a mismatch the caller closes the socket.
pub fn handshake(mut socket: &UnixStream) -> Result<(), Error> {
    let len = const {
        assert!(VERSION.len() <= u8::MAX as usize);
        VERSION.len() as u8
    };
    send_all_nosignal(socket, &[&[len], VERSION.as_bytes()].concat())?;
    let mut peer_len = [0];
    socket.read_exact(&mut peer_len)?;
    let mut peer = vec![0; peer_len[0].into()];
    socket.read_exact(&mut peer)?;
    if peer != VERSION.as_bytes() {
        let peer = String::from_utf8_lossy(&peer).into_owned();
        return Err(Error::VersionMismatch { peer });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use std::net::Shutdown;
    use std::thread;

    #[test]
    fn accepts_a_peer_of_the_same_version() {
        let (shim, runner) = UnixStream::pair().unwrap();
        let runner = thread::spawn(move || handshake(&runner));
        handshake(&shim).unwrap();
        runner.join().unwrap().unwrap();
    }

    #[test]
    fn refuses_a_peer_of_another_version() {
        let (shim, mut runner) = UnixStream::pair().unwrap();
        runner.write_all(b"\x050.0.0").unwrap();
        match handshake(&shim) {
            Err(Error::VersionMismatch { peer }) => assert_eq!(peer, "0.0.0"),
            result => panic!("{result:?}"),
        }
    }

    #[test]
    fn reports_end_of_file_as_disconnected() {
        let (shim, runner) = UnixStream::pair().unwrap();
        runner.shutdown(Shutdown::Write).unwrap();
        assert!(matches!(handshake(&shim), Err(Error::Disconnected)));
    }

    /// Linux resets a connection whose peer closes with bytes unread.
    #[test]
    fn reports_a_reset_as_disconnected() {
        let (shim, mut runner) = UnixStream::pair().unwrap();
        let runner = thread::spawn(move || runner.read_exact(&mut [0]));
        assert!(matches!(handshake(&shim), Err(Error::Disconnected)));
        runner.join().unwrap().unwrap();
    }
}
