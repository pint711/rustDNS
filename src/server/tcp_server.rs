use hickory_proto::op::Message;
use hickory_proto::serialize::binary::BinDecodable;
use std::io;
use std::sync::Arc;
use std::net::SocketAddr;
use std::collections::HashSet;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::time::{timeout, Duration};

use crate::block::detect::blocked_response_bytes;
use crate::block::pass::forward_tcp;
use crate::global::{RESOLVER_4, PORT, TEST};

pub async fn run_tcp(blacklist: Arc<HashSet<String>>) -> io::Result<()> {
    // Bind TCP listener to the same port (DNS uses port 53 for both UDP and TCP)
    let listener = TcpListener::bind(("0.0.0.0", PORT)).await?;

    loop {
        let (socket, src_addr) = listener.accept().await?;
        let b_list = Arc::clone(&blacklist);
        // Spawn a concurrent task for each TCP client
        tokio::spawn(async move {
            if let Err(e) = handle_dns_client(socket, src_addr, b_list).await {
                eprintln!("TCP client {} error: {}", src_addr, e);
            }
        });
    }
}

async fn handle_dns_client(mut socket: TcpStream, src_addr: SocketAddr,blacklist: Arc<HashSet<String>>) -> io::Result<()> {
    loop {
        let mut len_buff = [0u8; 2];

        match timeout(
            Duration::from_secs(10),
            socket.read_exact(&mut len_buff),
        ).await {
            Ok(Ok(_)) => {}

            // Client disconnected or sent an incomplete prefix
            Ok(Err(e)) if e.kind() == io::ErrorKind::UnexpectedEof => {return Ok(());}

            // Other socket error
            Ok(Err(e)) => return Err(e),

            // Client took too long
            Err(_) => {
                return Err(io::Error::new(
                    io::ErrorKind::TimedOut,
                    "Client timed out while sending DNS length prefix",));
                }
            }

            // Convert length prefix
            let msg_len = u16::from_be_bytes(len_buff) as usize;

            // Reject empty DNS messages
            if msg_len == 0 {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "Received empty DNS message",
                ));
            }

            // Read actual DNS message
            let mut buff = vec![0u8; msg_len];

            timeout(
                Duration::from_secs(10),
                socket.read_exact(&mut buff),
            )
            .await
            .map_err(|_| {
                io::Error::new(
                    io::ErrorKind::TimedOut,
                    "Client timed out while sending DNS message",
                )
            })??;

            let message = match Message::from_bytes(&buff) {
                Ok(msg) => msg,
                Err(e) => {
                    eprintln!("Failed to parse DNS message from {}: {}", src_addr, e);
                    continue;
                }
            };

        // blacklisted domain?
        if let Some(resp_bytes) = blocked_response_bytes(&message, &blacklist)? {
            let prefix = (resp_bytes.len() as u16).to_be_bytes();
            socket.write_all(&prefix).await?;
            socket.write_all(&resp_bytes).await?;
            socket.flush().await?;
        } else { // allowed domain
            // same as in UDP, may be fine to get rid of this else statement
            match forward_tcp(&message, RESOLVER_4).await {
                Ok(Some(resp_bytes)) => {
                    let prefix = (resp_bytes.len() as u16).to_be_bytes();

                    socket.write_all(&prefix).await?;
                    socket.write_all(&resp_bytes).await?;
                    socket.flush().await?;
                }

                Ok(None) => {}

                Err(e) => {
                    eprintln!("Upstream forwarding failed: {}", e);
                }
            }
            if TEST {
                println!("TCP From {:?}: {:?}", message.queries, src_addr);
            }
        }
    }
}
