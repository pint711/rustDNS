use hickory_proto::op::Message;
use hickory_proto::serialize::binary::BinDecodable;
use std::io;
use tokio::net::UdpSocket;

pub async fn run_udp() -> io::Result<()> {
    // bind socket
    let socket = UdpSocket::bind("0.0.0.0:8053").await?; // port 53 in prod
    let mut buff = [0; 4096]; // buffer of size 4kb

    // receive message
    loop {
        let (num_bytes, src_addr) = socket.recv_from(&mut buff).await?;
        let filled_buff = &buff[..num_bytes]; // message, up to num_bytes

        let message = Message::from_bytes(filled_buff);
        let message = match message {
            Ok(msg) => msg,
            Err(error) => panic!("Problem reading message: {error:?}"),
        };
        println!("UDP: From {}: {:?}", src_addr, message.queries);
    }
}
