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
use std::collections::HashMap;
use std::error::Error;
use std::fs::{self, File};
use std::io::{self, BufRead, BufReader};

pub async fn update_list() -> Result<(), Box<dyn Error>> {
    let dest = "./src/block/blacklist.txt";
    let src1 = "https://blocklistproject.github.io/Lists/alt-version/ads-nl.txt";
    // let src2 = "https://raw.githubusercontent.com/StevenBlack/hosts/master/hosts";
    // retrieves text from src1
    let list = reqwest::get(src1).await?.text().await?;
    // let list = reqwest::get(src2).await?.text().await?;

    fs::write(dest, list)?;

    Ok(())
}

// pub fn create_hash_map() -> HashMap<String, i32> {
//     let file = File::open("./src/block/blacklist.txt")?;
//     // let file = match file {
//     //     Ok(file) => file,
//     //     Err(error) => update_list()?,
//     // };
//
// //     for line in file {
// //
// //     }
//
//     let mut reader = BufReader::new(file);
//
//     let mut l = String::new();
//     for line in file {
//
//     }
//
//     return blacklist;
// }
