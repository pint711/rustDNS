## About
rustDNS is a simple DNS blocker. It blocks domains (ads, pop-ups, annoying things) for the network. 
## DNS
Uses the blacklist from https://github.com/blocklistproject/Lists

Uses Cloudflare's IPv4 resolver `1.1.1.1`

# Implementing
## Creating systemd service
`sudo nano /etc/systemd/system/dns-blocker.service`
```
[Unit]
Description=Rust DNS Blocker
After=network-online.target
Wants=network-online.target


[Service]
Type=simple
WorkingDirectory=/absolute/path/to/project
ExecStart=/absolute/path/to/project/target/release/dns_blocker

Restart=on-failure
RestartSec=5

[Install]
WantedBy=multi-user.target
```
Start the service
```
sudo systemctl daemon-reload
sudo systemctl enable dns-blocker
sudo systemctl start dns-blocker
sudo systemctl status dns-blocker
# check if enabled  
sudo systemctl is-enabled dns-blocker
```
***
## System
Start `sudo systemctl start dns-blocker`

Stop `sudo systemctl stop dns-blocker`

Restart `sudo systemctl restart dns-blocker`

Check status `sudo systemctl status dns-blocker`

View logs live `sudo journalctl -u dns-blocker -f`

---

Once the service is running:
1. Reserve a static IP for the machine running it
2. In the router settings, change its DNS server to the machine's static IP

# Testing
When running the program locally, not for the network, use port 8053
- `8053` -> testing locally
- `53` -> prod in network

On Windows, `winget install ISC.Bind` before running:
```
UDP
dig @127.0.0.1 -p 8053 example.xyz

TCP
dig @127.0.0.1 -p 8053 example.xyz +tcp
```
