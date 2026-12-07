
## Testing

Running server with PORT = 8053

On Windows, `winget install ISC.Bind` before running:
```
UDP
dig @127.0.0.1 -p 8053 example.xyz

TCP
dig @127.0.0.1 -p 8053 example.xyz +tcp
```

***
#### Functional Requirements:
- forever:
  - listen to dns queries
  - check if name is in blocklist
    - if it is, block
    - else, pass

docs used:
- https://doc.rust-lang.org/std/net/struct.UdpSocket.html
- DNS error codes: https://docs.rs/hickory-proto/latest/hickory_proto/op/enum.ResponseCode.html

- Hickory
  - Decode message for domain: 
    - decode: https://docs.rs/hickory-proto/latest/hickory_proto/serialize/binary/struct.BinDecoder.html
    - message struct: https://docs.rs/hickory-proto/latest/hickory_proto/op/struct.Message.html

- asynchronous:
  - https://rust-lang.github.io/async-book/intro.html


// fn main() {
//     let socket = UdpSocket::bind("127.0.0.1:3401").unwrap(); // udp socket
//     let mut buff = [0; 4096]; // buffer size of 4096 bytes

//     // receive message
//     let (num_bytes, src_addr) = socket.recv_from(&mut buff).unwrap();
//     let filled_buff = &buff[..num_bytes]; // message, up to num_bytes

//     let message = Message::from_vec(filled_buff).unwrap();
//     let domain_q = &message.queries; // get domain name

//     for name in domain_q {
//         println!("Client IP: {}", src_addr);
//         println!("Name: {}", name.name());
//     }
// }
