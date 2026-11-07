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
