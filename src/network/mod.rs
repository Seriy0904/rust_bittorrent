use std::net::Ipv4Addr;

use crate::bencode::metainfo::TorrentFileMeta;

pub mod handshake;
// pub mod message;
pub mod tracker;
pub fn bytes_to_url_encoded(bytes: &[u8; 20]) -> String {
    bytes
        .iter()
        .fold(String::new(), |acc, b| format!("{}%{:02x}", acc, b))
}
#[derive(Debug)]
pub struct Peer {
    ip: Ipv4Addr,
    port: u16,
    peer_id: [u8; 20],
    choked: bool,
}
pub struct TorrentState {
    pub peers: Vec<Peer>,
    pub metainfo: TorrentFileMeta,
    pub downloaded: u64,
    pub uploaded: u64,
}
