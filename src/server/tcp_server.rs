use hickory_proto::op::Message;
use hickory_proto::serialize::binary::BinDecodable;
use std::io;
use std::sync::Arc;
use std::net::SocketAddr;
use std::collections::HashSet;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

use crate::block::detect::blocked_response_bytes;
use crate::block::pass::forward_tcp;

pub async fn run_tcp(blacklist: Arc<HashSet<String>>) -> io::Result<()> {
    // Bind TCP listener to the same port (DNS uses port 53 for both UDP and TCP)
    let listener = TcpListener::bind("0.0.0.0:8053").await?;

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
    let resolver4: SocketAddr = "1.1.1.1:53".parse().unwrap();
    loop {
        // 1. Read the 2-byte big-endian length prefix
        let msg_len = match socket.read_u16().await {
            Ok(len) => len as usize,
            // UnexpectedEof occurs cleanly when the client closes the connection
            Err(ref e) if e.kind() == io::ErrorKind::UnexpectedEof => return Ok(()),
            Err(e) => return Err(e),
        };

        // 2. Allocate a buffer of the exact message size and read the payload
        let mut buff = vec![0u8; msg_len];
        socket.read_exact(&mut buff).await?;

        // 3. Parse the DNS message with hickory-proto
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
            match forward_tcp(&message, resolver4).await {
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
            println!("TCP From {:?}: {:?}", message.queries, src_addr);
        }
    }
}
