use hickory_proto::op::Message;
use hickory_proto::serialize::binary::BinDecodable;
use std::io;
use std::net::SocketAddr;
use tokio::io::AsyncReadExt;
use tokio::net::{TcpListener, TcpStream};

pub async fn run_tcp() -> io::Result<()> {
    // Bind TCP listener to the same port (DNS uses port 53 for both UDP and TCP)
    let listener = TcpListener::bind("0.0.0.0:8053").await?;

    loop {
        let (socket, src_addr) = listener.accept().await?;

        // Spawn a concurrent task for each TCP client
        tokio::spawn(async move {
            if let Err(e) = handle_dns_client(socket, src_addr).await {
                eprintln!("TCP client {} error: {}", src_addr, e);
            }
        });
    }
}

async fn handle_dns_client(mut socket: TcpStream, src_addr: SocketAddr) -> io::Result<()> {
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
        match Message::from_bytes(&buff) {
            Ok(message) => {
                println!("TCP From {}: {:?}", src_addr, &message.queries);
                // To send a response back, write the response's u16 length first, then its bytes
            }
            Err(e) => {
                eprintln!("Failed to parse DNS message from {}: {}", src_addr, e);
            }
        }
    }
}
