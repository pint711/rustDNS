/*
//
// https://blocklistproject.github.io/Lists/alt-version/ads-nl.txt
// https://doc.rust-lang.org/std/fs/struct.File.html
//
# Title: Ads Block List
# Description: Ad serving domains
# Homepage: https://github.com/blocklistproject/Lists
# License: MIT
# Last modified: 2026-07-18 01:38:02 UTC
# Format: domains
# Entries: 234,025
# URL:
#
# This list is maintained by The Block List Project
# https://github.com/blocklistproject/Lists
#
*/
use std::collections::HashSet;
use std::error::Error;
use std::fs::{self, File};
use std::io::{BufRead, BufReader};


const BLACKLIST: &str = "./src/block/blacklist.txt";
// const SRC: &str = "https://blocklistproject.github.io/Lists/alt-version/ads-nl.txt";
const SRC: &str = "https://cdn.jsdelivr.net/gh/hagezi/dns-blocklists@latest/adblock/pro.txt";

pub async fn update_list() -> Result<(), Box<dyn Error>> {
    let list = reqwest::get(SRC).await?.text().await?;
    fs::write(BLACKLIST, list)?;
    Ok(())
}

/*
    may use HashMap later
        - identify src url, blacklist type
    HashSet is good for now
        - O(1) see if domain in blacklist
*/
pub async fn load_blacklist() -> Result<HashSet<String>, Box<dyn Error>> {
    update_list().await?;

    let file = File::open(BLACKLIST)?;
    let mut reader = BufReader::new(file);
    let mut blacklist = HashSet::with_capacity(300_000);
    let mut line = String::new();

    while reader.read_line(&mut line)? > 0 {
        let entry = line.trim().to_ascii_lowercase();
        if !entry.is_empty() && entry.starts_with("||") {
            let domain = entry.trim_start_matches("||").trim_end_matches('^');
            if !domain.is_empty() {
                blacklist.insert(domain.to_string());
            }
        }
        line.clear();
    }

    Ok(blacklist)
}