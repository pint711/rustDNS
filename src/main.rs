use std::io;

use crate::block::blacklist;

mod block {
    pub mod blacklist;
}
mod server {
    pub mod tcp_server;
    pub mod udp_server;
}

// dig @127.0.0.1 -p 8053 example.xyz
// dig @127.0.0.1 -p 8053 example.xyz +tcp
#[tokio::main]
async fn main() -> io::Result<()> {
    let _update_blacklist = blacklist::update_list().await;
    // runs both udp and tcp server
    tokio::try_join!(server::udp_server::run_udp(), server::tcp_server::run_tcp(),)?;
    Ok(())
}
