// <copyright file="connection.rs" company="JP Dillingham">
//     Copyright (c) JP Dillingham.
//
//     Copyright (c) 2026 MusicBay contributors
//     Modified: ported Connection.cs and MessageConnection.cs to Rust
//
//     This program is free software: you can redistribute it and/or modify
//     it under the terms of the GNU General Public License as published by
//     the Free Software Foundation, version 3.
//
//     This program is distributed in the hope that it will be useful,
//     but WITHOUT ANY WARRANTY; without even the implied warranty of
//     MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
//     GNU General Public License for more details.
//
//     You should have received a copy of the GNU General Public License
//     along with this program.  If not, see https://www.gnu.org/licenses/.
//
//     This program is distributed with Additional Terms pursuant to Section 7
//     of the GPLv3.  See the LICENSE file in the root directory of this
//     project for the complete terms and conditions.
//
//     SPDX-FileCopyrightText: JP Dillingham
//     SPDX-License-Identifier: GPL-3.0-only
// </copyright>

//! A message connection: length-prefixed messages read continuously, written whole.

use super::ClientError;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::net::tcp::{OwnedReadHalf, OwnedWriteHalf};
use tokio::sync::Mutex;
use tokio::task::JoinHandle;

/// TCP keepalive settings. `user_timeout_ms` (TCP_USER_TIMEOUT: give up on data unacked this
/// long) applies on Linux and Android only, as in the app.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Keepalive {
    pub idle_secs: u64,
    pub interval_secs: u64,
    pub retries: u32,
    pub user_timeout_ms: Option<u64>,
}

/// The open connection. Dropping it stops the read loop and closes the socket.
pub struct MessageConnection {
    writer: Arc<Mutex<OwnedWriteHalf>>,
    reader: JoinHandle<()>,
    idle: Arc<Idle>,
}

/// `ConnectionOptions.InactivityTimeout`: the connection closes once nothing has been read or
/// written for this long. Reads and writes reset it, as `ResetInactivityTime` does in C#.
struct Idle {
    timeout: Option<Duration>,
    last: std::sync::Mutex<Instant>,
}

impl Idle {
    fn new(timeout_ms: u64) -> Self {
        Self {
            timeout: (timeout_ms > 0).then(|| Duration::from_millis(timeout_ms)),
            last: std::sync::Mutex::new(Instant::now()),
        }
    }

    fn last(&self) -> Instant {
        *self
            .last
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    fn touch(&self) {
        *self
            .last
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Instant::now();
    }

    /// C#'s message when the timer fires; not a read error, so it gets no `Read error:` prefix.
    fn error(timeout: Duration) -> ClientError {
        ClientError::timeout(format!(
            "Inactivity timeout of {} milliseconds was reached",
            timeout.as_millis()
        ))
    }
}

impl Drop for MessageConnection {
    fn drop(&mut self) {
        self.reader.abort();
    }
}

impl MessageConnection {
    /// Connects, then calls `on_header` with each message's code as soon as it arrives
    /// (Soulseek.NET's `MessageReceived`), awaits `on_message` with each whole message (length and
    /// code included), so replies it writes keep message order, and calls `on_closed` once when
    /// reading stops, with the error Soulseek.NET reports for it.
    pub async fn connect<F: Future<Output = ()> + Send>(
        end_point: SocketAddr,
        connect_timeout_ms: u64,
        inactivity_timeout_ms: u64,
        on_header: impl Fn(i32) + Send + Sync + 'static,
        on_message: impl Fn(Vec<u8>) -> F + Send + 'static,
        on_closed: impl FnOnce(ClientError) + Send + 'static,
    ) -> Result<Self, ClientError> {
        let failed = |reason: String| {
            ClientError::connection(format!("Failed to connect to {end_point}: {reason}"))
        };
        let stream = match tokio::time::timeout(
            Duration::from_millis(connect_timeout_ms),
            TcpStream::connect(end_point),
        )
        .await
        {
            Ok(Ok(s)) => s,
            Ok(Err(e)) => return Err(failed(e.to_string())),
            Err(_) => {
                return Err(failed(format!(
                    "Operation timed out after {connect_timeout_ms} milliseconds"
                )));
            }
        };
        Ok(Self::from_stream(
            stream,
            inactivity_timeout_ms,
            on_header,
            on_message,
            on_closed,
        ))
    }

    /// A connection over a socket that is already open (one the listener accepted).
    /// `inactivity_timeout_ms` 0 means never, as for the server connection.
    pub fn from_stream<F: Future<Output = ()> + Send>(
        stream: TcpStream,
        inactivity_timeout_ms: u64,
        on_header: impl Fn(i32) + Send + Sync + 'static,
        on_message: impl Fn(Vec<u8>) -> F + Send + 'static,
        on_closed: impl FnOnce(ClientError) + Send + 'static,
    ) -> Self {
        let (read, write) = stream.into_split();
        let idle = Arc::new(Idle::new(inactivity_timeout_ms));
        let reader_idle = idle.clone();
        let reader = tokio::spawn(async move {
            let error = read_continuously(read, &reader_idle, on_header, on_message).await;
            on_closed(error);
        });
        Self {
            writer: Arc::new(Mutex::new(write)),
            reader,
            idle,
        }
    }

    /// TCP keepalive on this connection's socket, as the app's `ConfigureTcpKeepAlive` sets it
    /// on the server connection.
    pub async fn set_keepalive(&self, k: &Keepalive) -> std::io::Result<()> {
        let w = self.writer.lock().await;
        let socket = socket2::SockRef::from(w.as_ref());
        let keepalive = socket2::TcpKeepalive::new()
            .with_time(Duration::from_secs(k.idle_secs))
            .with_interval(Duration::from_secs(k.interval_secs))
            .with_retries(k.retries);
        socket.set_tcp_keepalive(&keepalive)?;
        #[cfg(any(target_os = "android", target_os = "linux"))]
        if let Some(ms) = k.user_timeout_ms {
            socket.set_tcp_user_timeout(Some(Duration::from_millis(ms)))?;
        }
        Ok(())
    }

    pub async fn write(&self, bytes: &[u8]) -> Result<(), ClientError> {
        let mut w = self.writer.lock().await;
        self.idle.touch();
        let written = w
            .write_all(bytes)
            .await
            .map_err(|e| ClientError::connection(format!("Write error: {e}")));
        self.idle.touch();
        written
    }
}

/// Reads until the connection fails; returns that failure as `Read error: ...`, or the
/// inactivity timeout as it is.
async fn read_continuously<F: Future<Output = ()>>(
    mut read: OwnedReadHalf,
    idle: &Idle,
    on_header: impl Fn(i32),
    on_message: impl Fn(Vec<u8>) -> F,
) -> ClientError {
    loop {
        match read_message(&mut read, idle, &on_header).await {
            Ok(message) => on_message(message).await,
            Err(e) if e.kind == "TimeoutException" => return e,
            Err(e) => {
                return ClientError {
                    kind: e.kind,
                    message: format!("Read error: {}", e.message),
                };
            }
        }
    }
}

async fn read_message(
    read: &mut OwnedReadHalf,
    idle: &Idle,
    on_header: &impl Fn(i32),
) -> Result<Vec<u8>, ClientError> {
    let mut length = [0u8; 4];
    read_exact(read, idle, &mut length).await?;
    let len = i32::from_le_bytes(length);
    let len = usize::try_from(len)
        .map_err(|_| ClientError::connection(format!("Invalid message length {len}")))?;
    let mut message = vec![0u8; 4 + len];
    message[..4].copy_from_slice(&length);
    let code_end = 4 + len.min(4);
    read_exact(read, idle, &mut message[4..code_end]).await?;
    if len >= 4 {
        on_header(i32::from_le_bytes([
            message[4], message[5], message[6], message[7],
        ]));
    }
    read_exact(read, idle, &mut message[code_end..]).await?;
    Ok(message)
}

/// Like `read_exact`, but end of stream is Soulseek.NET's "Remote connection closed", and a
/// connection idle past its inactivity timeout fails with that.
async fn read_exact(
    read: &mut OwnedReadHalf,
    idle: &Idle,
    buf: &mut [u8],
) -> Result<(), ClientError> {
    idle.touch();
    let mut filled = 0;
    while filled < buf.len() {
        let chunk = match idle.timeout {
            None => read.read(&mut buf[filled..]).await,
            Some(timeout) => {
                let deadline = tokio::time::Instant::from_std(idle.last() + timeout);
                match tokio::time::timeout_at(deadline, read.read(&mut buf[filled..])).await {
                    Ok(chunk) => chunk,
                    // a write may have reset the clock while this read waited
                    Err(_) if idle.last().elapsed() >= timeout => return Err(Idle::error(timeout)),
                    Err(_) => continue,
                }
            }
        };
        match chunk {
            Ok(0) => return Err(ClientError::connection("Remote connection closed")),
            Ok(n) => filled += n,
            Err(e) => return Err(ClientError::io(e.to_string())),
        }
        idle.touch();
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn keepalive_reaches_the_socket() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind");
        let end_point = listener.local_addr().expect("address");
        let accept = tokio::spawn(async move { listener.accept().await });
        let c = MessageConnection::connect(end_point, 1000, 0, |_| {}, |_| async {}, |_| {})
            .await
            .expect("connect");
        let k = Keepalive {
            idle_secs: 15,
            interval_secs: 5,
            retries: 4,
            user_timeout_ms: Some(45000),
        };
        c.set_keepalive(&k).await.expect("keepalive");
        let w = c.writer.lock().await;
        assert!(
            socket2::SockRef::from(w.as_ref())
                .keepalive()
                .expect("read back")
        );
        drop(accept);
    }
}
