use std::io;

use crate::block::blacklist;

mod block {
    pub mod blacklist;
}
mod tcp_server;
mod udp_server;

// dig @127.0.0.1 -p 8053 example.xyz
// dig @127.0.0.1 -p 8053 example.xyz +tcp
#[tokio::main]
async fn main() -> io::Result<()> {
    let _update_blacklist = blacklist::update_list().await;
    // runs both udp and tcp server
    tokio::try_join!(udp_server::run_udp(), tcp_server::run_tcp(),)?;
    Ok(())
}
