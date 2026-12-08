```
https://docs.rs/hickory-proto/latest/hickory_proto/op/struct.Message.html
DNS query message
+--------------------------+
|        Header            |
+--------------------------+
|  Question / Zone         | the question for the name server, contains the domain name
+--------------------------+
|   Answer  / Prerequisite | RRs answering the question
+--------------------------+
| Authority / Update       | RRs pointing toward an authority
+--------------------------+
|      Additional          | RRs holding additional information
+--------------------------+
```

```
pub struct Message {
    pub metadata: Metadata,
    pub queries: Vec<Query>,
    pub answers: Vec<Record>,
    pub authorities: Vec<Record>,
    pub additionals: Vec<Record>,
    pub signature: Option<Box<Record<TSIG>>>,
    pub edns: Option<Edns>,
}
```
docs used:
- Socket: https://doc.rust-lang.org/std/net/struct.UdpSocket.html
- DNS error codes: https://docs.rs/hickory-proto/latest/hickory_proto/op/enum.ResponseCode.html

- Hickory
  - Decode message for domain: 
    - decode: https://docs.rs/hickory-proto/latest/hickory_proto/serialize/binary/struct.BinDecoder.html
    - message struct: https://docs.rs/hickory-proto/latest/hickory_proto/op/struct.Message.html

- asynchronous:
  - https://rust-lang.github.io/async-book/intro.html

