use std::io;

mod tcp_server;
mod udp_server;

// dig @127.0.0.1 -p 8053 example.xyz
// dig @127.0.0.1 -p 8053 example.xyz +tcp
#[tokio::main]
async fn main() -> io::Result<()> {
    // runs both udp and tcp server
    tokio::try_join!(udp_server::run_udp(), tcp_server::run_tcp(),)?;
    Ok(())
}
