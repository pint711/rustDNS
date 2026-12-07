use std::io;
use std::sync::Arc;

use crate::block::blacklist;

mod block {
    pub mod blacklist;
    pub mod detect;
    pub mod pass;
}
mod server {
    pub mod tcp_server;
    pub mod udp_server;
}
mod global;

// dig @127.0.0.1 -p 8053 example.xyz
// dig @127.0.0.1 -p 8053 example.xyz +tcp
#[tokio::main]
async fn main() -> io::Result<()> {
    // let load_blacklist = blacklist::load_blacklist().await;
    let hset = blacklist::load_blacklist().await
        .map_err(|e| io::Error::other(e.to_string()))?;

    let blacklist = Arc::new(hset);
    let udp_list = Arc::clone(&blacklist);
    let tcp_list = Arc::clone(&blacklist);
    // runs both udp and tcp server
    tokio::try_join!(server::udp_server::run_udp(udp_list), server::tcp_server::run_tcp(tcp_list),)?;
    Ok(())
}
