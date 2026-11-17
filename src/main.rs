use std::io;

mod udp_server;

#[tokio::main]
async fn main() -> io::Result<()> {
    udp_server::run().await
}