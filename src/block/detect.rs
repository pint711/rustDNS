use hickory_proto::op::{Message, MessageType, Query, ResponseCode, OpCode};
use hickory_proto::rr::rdata::{A, AAAA};
use hickory_proto::rr::{RData, Record, RecordType};
use hickory_proto::serialize::binary::BinEncodable;
use std::collections::HashSet;
use chrono::Local;
use std::io;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BlockDecision {
    Allow,
    Block {
        q_name: String,
        matched_rule: String,
    },
}

// checks if parsed domain namme is in blacklist
// update the BlockDecision for that query
pub fn check_message(message: &Message, blacklist: &HashSet<String>) -> BlockDecision {
    let Some(query) = message.queries.first() else {
        return BlockDecision::Allow;
    };

    let q_name = normalize_name(query);
    if q_name.is_empty() { // message is a ping
        return BlockDecision::Allow;
    }

    // update BlockDecision if domain in blacklist
    if let Some(matched_rule) = find_blocked_match(&q_name, blacklist) {
        BlockDecision::Block {
            q_name,
            matched_rule,
        }
    } else {
        BlockDecision::Allow
    }
}

// normalizes to have the same format as in the blacklist set
pub fn normalize_name(query: &Query) -> String {
    query
        .name()
        .to_ascii()
        .trim_end_matches('.')
        .to_ascii_lowercase()
}

// Checks `domain` and each parent suffix against `blacklist`.
pub fn find_blocked_match(domain: &str, blacklist: &HashSet<String>) -> Option<String> {
    let domain = domain.trim_end_matches('.');
    if domain.is_empty() || blacklist.is_empty() {
        return None;
    }

    // search hashset to see if contains domain name
    if blacklist.contains(domain) {
        return Some(domain.to_string());
    }

    // if example.xyz in blacklist
    // blocks a.b.example.xyz
    //  -> a.b.example.xyz -> b.example.xyz -> example.xyz
    let mut rest = domain;
    while let Some(dot_idx) = rest.find('.') {
        rest = &rest[dot_idx + 1..];
        if rest.is_empty() {
            break;
        }
        if blacklist.contains(rest) {
            return Some(rest.to_string());
        }
    }

    return None;
}

// creates a blocked DNS response
// https://docs.rs/hickory-proto/latest/hickory_proto/op/struct.Metadata.html
// pub struct Metadata {
//     pub id: u16,
//     pub message_type: MessageType,
//     pub op_code: OpCode,
//     pub authoritative: bool,
//     pub truncation: bool,
//     pub recursion_desired: bool,
//     pub recursion_available: bool,
//     pub authentic_data: bool,
//     pub checking_disabled: bool,
//     pub response_code: ResponseCode,
// }
pub fn build_blocked_response(query_msg: &Message) -> Message {
    let mut resp = Message::new(
        query_msg.id,
        MessageType::Response,
        OpCode::Query,
    );
    resp.metadata.response_code = ResponseCode::NoError;
    resp.metadata.recursion_desired = query_msg.recursion_desired;
    resp.metadata.recursion_available = true;

    for query in &query_msg.queries {
        resp.add_query(query.clone());
    }

    if let Some(query) = query_msg.queries.first() {
        let name = query.name().clone();
        let ttl = 30;

        match query.query_type() {
            // IPv4
            RecordType::A => {
                resp.add_answer(Record::from_rdata(name, ttl, RData::A(A::new(0, 0, 0, 0))));
            }
            // IPv6
            RecordType::AAAA => { 
                resp.add_answer(Record::from_rdata(
                    name,
                    ttl,
                    RData::AAAA(AAAA::new(0, 0, 0, 0, 0, 0, 0, 0)),
                ));
            }
            // anything not IPv4 or IPv6
            _ => {}
        }
    }

    return resp;
}

// check if message is blocked or not
pub fn blocked_response_bytes(message: &Message, blacklist: &HashSet<String>) -> io::Result<Option<Vec<u8>>> {
    match check_message(message, blacklist) {
        BlockDecision::Block {q_name, matched_rule} => {
            let time = Local::now();
            println!("{}: Blocked {} | Rule: {}", time, q_name, matched_rule);
            // build sinkhole
            let resp = build_blocked_response(message);
            let resp_bytes = resp.to_bytes()
                .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
            Ok(Some(resp_bytes))
        }
        BlockDecision::Allow => Ok(None),
    }
}