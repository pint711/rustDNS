use std::io;
use std::net::UdpSocket;

fn main() {
    // socket, uses port given by os
    // https://doc.rust-lang.org/std/net/struct.UdpSocket.html
    let socket = UdpSocket::bind("127.0.0.1:0").expect("Failed to bind socket");

    loop {
        // create message
        let mut msg = String::new();
        io::stdin()
            .read_line(&mut msg)
            .expect("Failed to read line.");
        let msg = msg.trim().as_bytes(); // turns message into
        println!("{}", String::from_utf8_lossy(msg));

        // send message
        socket
            .send_to(msg, "127.0.0.0.1:34001")
            .expect("Failed to send message");
    }
}
