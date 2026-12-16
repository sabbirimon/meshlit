// SPDX-License-Identifier: Apache-2.0
//! A disposable, mutually authenticated probe. No model or command endpoint.
use sha2::{Digest, Sha256};
use std::{
    error::Error,
    io::{Read, Write},
    net::{SocketAddrV4, TcpListener, TcpStream, ToSocketAddrs},
    time::{Duration, Instant},
};
use tungstenite::{client::IntoClientRequest, stream::MaybeTlsStream, Message, WebSocket};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const WAIT: Duration = Duration::from_secs(12);
const READY: &[u8] = b"meshlit/hyperl-sum/1";
const LIMIT: usize = 512;

pub fn invite() -> Result<String> {
    let mut raw = [0u8; 16];
    getrandom::fill(&mut raw).map_err(|_| "Random generator unavailable")?;
    Ok(raw.iter().map(|b| format!("{b:02x}")).collect())
}

enum Wire {
    Lan(TcpStream),
    Gateway(Box<WebSocket<MaybeTlsStream<TcpStream>>>),
}
impl Wire {
    fn send(&mut self, data: &[u8]) -> Result<()> {
        match self {
            Wire::Lan(t) => {
                t.write_all(&(data.len() as u16).to_be_bytes())?;
                t.write_all(data)?;
            }
            Wire::Gateway(w) => w.send(Message::Binary(data.to_vec().into()))?,
        }
        Ok(())
    }
    fn read(&mut self) -> Result<Vec<u8>> {
        match self {
            Wire::Lan(t) => {
                let mut len = [0; 2];
                t.read_exact(&mut len)?;
                let n = u16::from_be_bytes(len) as usize;
                if !(16..=LIMIT).contains(&n) {
                    return Err("Invalid frame size".into());
                }
                let mut msg = vec![0; n];
                t.read_exact(&mut msg)?;
                Ok(msg)
            }
            Wire::Gateway(w) => match w.read()? {
                Message::Binary(data) if (16..=LIMIT).contains(&data.len()) => Ok(data.to_vec()),
                _ => Err("Gateway closed or sent an invalid message".into()),
            },
        }
    }
    fn deadline(&self, d: Duration) -> Result<()> {
        let t = match self {
            Self::Lan(t) => t,
            Self::Gateway(w) => match w.get_ref() {
                MaybeTlsStream::Rustls(t) => &t.sock,
                _ => return Err("HTTPS required".into()),
            },
        };
        t.set_read_timeout(Some(d))?;
        t.set_write_timeout(Some(WAIT))?;
        t.set_nodelay(true)?;
        Ok(())
    }
}

fn connect(host: bool, route: &str, token: &str) -> Result<Wire> {
    if route == "wan" {
        let _ = rustls::crypto::ring::default_provider().install_default();
        let mut req = "wss://imon.com.bd/api/meshlit/link/v1".into_client_request()?;
        let room = format!("{:x}", Sha256::digest(format!("mesh-room-v1/{token}")));
        req.headers_mut().insert("x-mesh-room", room.parse()?);
        req.headers_mut()
            .insert("x-mesh-role", if host { "host" } else { "join" }.parse()?);
        let config = tungstenite::protocol::WebSocketConfig::default()
            .max_frame_size(Some(LIMIT))
            .max_message_size(Some(LIMIT));
        let stream = ("imon.com.bd", 443)
            .to_socket_addrs()?
            .take(4)
            .find_map(|addr| TcpStream::connect_timeout(&addr, Duration::from_secs(4)).ok())
            .ok_or("Gateway unavailable")?;
        stream.set_read_timeout(Some(WAIT))?;
        stream.set_write_timeout(Some(WAIT))?;
        let (socket, _) = tungstenite::client_tls_with_config(req, stream, Some(config), None)
            .map_err(|_| {
                "Gateway connection refused. Start the host first and check the invite."
            })?;
        return Ok(Wire::Gateway(Box::new(socket)));
    }
    let addr: SocketAddrV4 = route.parse()?;
    if !(addr.ip().is_private() || addr.ip().is_loopback()) || addr.port() < 1024 {
        return Err("Use a private Wi-Fi IPv4 address and port above 1023".into());
    }
    let tcp = if host {
        let server = TcpListener::bind(addr)?;
        server.set_nonblocking(true)?;
        let start = Instant::now();
        loop {
            match server.accept() {
                Ok((t, _)) => {
                    t.set_nonblocking(false)?;
                    break t;
                }
                Err(e)
                    if e.kind() == std::io::ErrorKind::WouldBlock
                        && start.elapsed() < Duration::from_secs(75) =>
                {
                    std::thread::sleep(Duration::from_millis(25))
                }
                Err(e) => return Err(e.into()),
            }
        }
    } else {
        TcpStream::connect_timeout(&addr.into(), WAIT)?
    };
    Ok(Wire::Lan(tcp))
}

fn handshake(w: &mut Wire, host: bool, token: &str) -> Result<snow::TransportState> {
    let psk: [u8; 32] = Sha256::digest(format!("mesh-pair-v1/{token}")).into();
    let builder = snow::Builder::new("Noise_NNpsk0_25519_ChaChaPoly_SHA256".parse()?)
        .prologue(READY)?
        .psk(0, &psk)?;
    let mut state = if host {
        builder.build_responder()?
    } else {
        builder.build_initiator()?
    };
    let mut buf = [0; LIMIT];
    for sending in [!host, host] {
        if sending {
            let n = state.write_message(READY, &mut buf)?;
            w.send(&buf[..n])?;
        } else {
            let packet = w.read()?;
            let n = state.read_message(&packet, &mut buf)?;
            if &buf[..n] != READY {
                return Err("Protocol mismatch".into());
            }
        }
    }
    Ok(state.into_transport_mode()?)
}

pub fn check(host: bool, route: &str, token: &str) -> Result<Vec<u64>> {
    if token.len() != 32
        || !token
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
    {
        return Err("Enter the 32 lowercase characters from the other device".into());
    }
    let mut w = connect(host, route, token)?;
    w.deadline(if host && route == "wan" {
        Duration::from_secs(75)
    } else {
        WAIT
    })?;
    let mut state = handshake(&mut w, host, token)
        .map_err(|_| "Pairing failed. Check the invite and connection.")?;
    w.deadline(WAIT)?;
    let mut buf = [0; LIMIT];
    let mut timings = Vec::new();
    for _ in 0..5 {
        let started = Instant::now();
        let mut data = [0u8; 64];
        if host {
            getrandom::fill(&mut data).map_err(|_| "Random generator unavailable")?;
            let n = state.write_message(&data, &mut buf)?;
            w.send(&buf[..n])?;
            let n = state.read_message(&w.read()?, &mut buf)?;
            let expected = data.iter().map(|&v| v as u32).sum::<u32>() as f32;
            if buf[..n] != expected.to_be_bytes() {
                return Err("Incorrect sum".into());
            }
            timings.push(started.elapsed().as_micros() as u64);
        } else {
            let n = state.read_message(&w.read()?, &mut buf)?;
            if n != data.len() {
                return Err("Invalid test vector".into());
            }
            data.copy_from_slice(&buf[..n]);
            let sum = crate::hyperl::sum_precise(&data.map(f32::from), None)
                .map_err(|_| "HyperL failed")?;
            let n = state.write_message(&sum.to_be_bytes(), &mut buf)?;
            w.send(&buf[..n])?;
        }
    }
    if host {
        let n = state.write_message(b"verified", &mut buf)?;
        w.send(&buf[..n])?;
    } else {
        let n = state.read_message(&w.read()?, &mut buf)?;
        if &buf[..n] != b"verified" {
            return Err("No verification".into());
        }
    }
    Ok(timings)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_public_ports_and_malformed_secrets() {
        assert!(check(true, "0.0.0.0:46500", &invite().unwrap()).is_err());
        assert!(check(false, "127.0.0.1:80", &invite().unwrap()).is_err());
        assert!(check(false, "wan", "1234").is_err());
    }
    #[test]
    fn mutual_proof() {
        for same in [true, false] {
            let s = TcpListener::bind("127.0.0.1:0").unwrap();
            let addr = s.local_addr().unwrap();
            let token = invite().unwrap();
            let other = if same {
                token.clone()
            } else {
                invite().unwrap()
            };
            let j = std::thread::spawn(move || {
                handshake(
                    &mut Wire::Lan(TcpStream::connect(addr).unwrap()),
                    false,
                    &other,
                )
                .is_ok()
            });
            assert_eq!(
                handshake(&mut Wire::Lan(s.accept().unwrap().0), true, &token).is_ok(),
                same
            );
            assert_eq!(j.join().unwrap(), same);
        }
    }
}
