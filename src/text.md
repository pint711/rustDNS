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

Client sends request for blacklist item:
- Do not pass request / block
- Send back to client a DNS error

Client to receive a blacklist item:
- Do not pass / block
- Send back to source
