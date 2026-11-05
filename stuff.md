#### Functional Requirements:
- forever:
  - listen to dns queries
  - check if name is in blocklist
    - if it is, block
    - else, pass

docs used:
- https://doc.rust-lang.org/std/net/struct.UdpSocket.html
