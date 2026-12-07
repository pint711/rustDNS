use hickory_proto::op::{Message, MessageType};
use hickory_proto::serialize::binary::{BinDecodable, BinEncodable};
use std::io;
use std::net::SocketAddr;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{UdpSocket, TcpStream};
use tokio::time::{timeout, Duration};

//
// Clourflare public DNS resolvers
// IPv4:
//     1.1.1.1
// IPv6:
//     2606:4700:4700::1111
//     2606:4700:4700::1111

pub async fn forward_udp(message: &Message, resolver: SocketAddr) -> io::Result<Option<Vec<u8>>> {
    // create an emphemeral port assigned by the OS
    let socket: UdpSocket = UdpSocket::bind("0.0.0.0:0").await?;
    // associate socket with the upstream DNS resolver
    socket.connect(resolver).await?;

    // forward message to DNS resolver
    let message_b = message.to_bytes().map_err(std::io::Error::other)?;
    socket.send(&message_b).await?;


    // receive the upstream DNS response
    let mut buff = [0; 4096]; // buffer size 4096 bytes

    // timeout
    let num_bytes = match timeout(Duration::from_secs(5), socket.recv(&mut buff)).await {
        // received messaged within alotted time
        Ok(Ok(num_bytes)) => num_bytes,
        // UDP socket error
        Ok(Err(e)) => return Err(e),
        // timeout
        Err(_) => {return Err(io::Error::new(
            io::ErrorKind::TimedOut, "Upstream DNS resolver timed out"));
        }
    };

    let filled_buff = &buff[..num_bytes]; // message, up to num_bytes
    let res_message = Message::from_bytes(filled_buff).map_err(std::io::Error::other)?;

    // validate that both messages contain the same transaction id
    if message.id != res_message.id {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData, "Transaction ID does not match",));
    }
    // validate message type
    if res_message.message_type != MessageType::Response {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData, "Message is not of type Response",));
    }
    // validate opcode
    if message.op_code != res_message.op_code {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData, "Received DNS response does not have the same OP code",));
    }
    // validate question
    if message.queries != res_message.queries {
    return Err(io::Error::new(io::ErrorKind::InvalidData,"DNS response question does not match original query",));
    }
    
    return Ok(Some(filled_buff.to_vec()));
}

pub async fn forward_tcp(message: &Message, resolver: SocketAddr) -> io::Result<Option<Vec<u8>>> {
    // Establish TCP connection with upstream DNS resolver
    let mut stream = timeout(
        Duration::from_secs(5),
        TcpStream::connect(resolver),
    )
    .await
    .map_err(|_| {
        io::Error::new(
            io::ErrorKind::TimedOut,
            "TCP connection timed out",
        )
    })??;

    // serialize DNS message
    let message_b = message.to_bytes().map_err(io::Error::other)?;
    // convert message length into two-byte big-endian prefix
    let message_len = u16::try_from(message_b.len()).map_err(io::Error::other)?;
    let len_prefix = message_len.to_be_bytes();

    // send length prefix first
    stream.write_all(&len_prefix).await?;
    // send actual DNS message
    stream.write_all(&message_b).await?;

    // receive two-byte response length prefix
    let mut len_buff = [0u8; 2];
    timeout(Duration::from_secs(5),stream.read_exact(&mut len_buff),)
        .await
        .map_err(|_| {
            io::Error::new(
                io::ErrorKind::TimedOut,"TCP response length timed out",)
        })??;

    // convert received length prefix into usize
    let response_len = u16::from_be_bytes(len_buff) as usize;
    // receive actual DNS response
    let mut response_buff = vec![0u8; response_len];

    timeout(Duration::from_secs(5),stream.read_exact(&mut response_buff),)
        .await
        .map_err(|_| {
            io::Error::new(
                io::ErrorKind::TimedOut,
                "TCP DNS response timed out",
            )
        })??;

    // parse DNS response
    let res_message = Message::from_bytes(&response_buff).map_err(io::Error::other)?;

    // validate transaction ID
    if message.id != res_message.id {
        return Err(io::Error::new(io::ErrorKind::InvalidData,"Transaction ID does not match",));
    }

    // validate message type
    if res_message.message_type != MessageType::Response {
        return Err(io::Error::new(io::ErrorKind::InvalidData,"Message is not of type Response",));
    }

    // validate opcode
    if message.op_code != res_message.op_code {
        return Err(io::Error::new( io::ErrorKind::InvalidData,"DNS opcode does not match",));
    }

    // validate question
    if message.queries != res_message.queries {
        return Err(io::Error::new(io::ErrorKind::InvalidData,
"DNS response question does not match original query",));
    }

    Ok(Some(response_buff))
}
