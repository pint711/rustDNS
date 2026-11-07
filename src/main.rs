use hickory_proto::op::Message;
use std::net::UdpSocket;

fn main() {
    let socket = UdpSocket::bind("127.0.0.1:3401").unwrap(); // udp socket
    let mut buff = [0; 4096]; // buffer size of 4096 bytes

    // receive message
    let (num_bytes, src_addr) = socket.recv_from(&mut buff).unwrap();
    let filled_buff = &buff[..num_bytes]; // message, up to num_bytes

    let message = Message::from_vec(filled_buff).unwrap();
    let domain_q = &message.queries; // get domain name

    for name in domain_q {
        println!("Client IP: {}", src_addr);
        println!("Name: {}", name.name());
    }
}
