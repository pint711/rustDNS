use std::net::{IpAddr, Ipv4Addr, SocketAddr};

// Cloudfare IPv4 DNS resolver
pub const RESOLVER_4: SocketAddr = SocketAddr::new(IpAddr::V4(
    Ipv4Addr::new(1, 1, 1, 1)), 53);

// server port
// 8053 = testing
// 53 = DNS traffic
pub const PORT: u16 = 8053;

// true: prints passed and blocked
// false: no printing
pub const TEST: bool = true;
