use hickory_proto::op::Message;
use hickory_proto::serialize::binary::BinDecodable;
use std::io;
use std::collections::HashSet;
use std::sync::Arc;
use tokio::net::UdpSocket;

use crate::block::detect::blocked_response_bytes;
use crate::block::pass::forward_udp;
use crate::global::{RESOLVER_4, PORT, TEST};

pub async fn run_udp(blacklist: Arc<HashSet<String>>) -> io::Result<()> {
    // bind socket
    let socket = UdpSocket::bind(("0.0.0.0", PORT)).await?; // port 53 in prod
    let mut buff = [0; 4096]; // buffer of size 4kb

    // receive message
    loop {
        let (num_bytes, src_addr) = socket.recv_from(&mut buff).await?;
        let filled_buff = &buff[..num_bytes]; // message, up to num_bytes

        let message = Message::from_bytes(filled_buff);
        let message = match message {
            Ok(msg) => msg,
            Err(error) => {
                eprintln!("Problem reading message: {:?}", error);
                continue;
            }
        };
        // println!("UDP: From {}: {:?}", src_addr, message.queries);

        // blacklisted domain?
        if let Some(resp_bytes) = blocked_response_bytes(&message, &blacklist)? {
            socket.send_to(&resp_bytes, src_addr).await?;
        } else { // allowed domain 
            match forward_udp(&message, RESOLVER_4).await {
                Ok(Some(resp_bytes)) => {
                    socket.send_to(&resp_bytes, src_addr).await?;
                }
                Ok(None) => {}
                Err(e) => {
                    eprintln!("Upstream forwarding faild: {}", e);
                }
            }
            if TEST {
                println!("UDP: From {}: {:?}", src_addr, message.queries);
            }
        }
    }
}
