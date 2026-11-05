use std::net::UdpSocket;

fn main() {
    let socket = UdpSocket::bind("127.0.0.1:3401"); // udp socket
    let mut buff = [0; 4096]; // buffer size of 4096 bytes

    // receive message
    let (num_bytes, src_addr) = socket.recv_from(&mut buf);
    let filled_buff = &mut buff[..num_bytes]; // message

    socket.send_to();
}
