use std::u8;

use sha1::{Digest, Sha1};
#[derive(Debug)]
pub struct TorrrentMetaInfo {
    pub announce: String,
    pub info: TorrentInfo,
}
#[derive(Debug)]
pub struct TorrentInfo {
    pub length: u64,
    pub pieces: Vec<[u8; 20]>,
    pub piece_length: usize,
    pub name: String,
    pub files: Vec<TorrentSingleFileInfo>,
    pub info_hash: [u8; 20],
}
#[derive(Debug, Clone)]
pub struct TorrentSingleFileInfo {
    pub file_path: Vec<String>,
    pub file_length: u64,
}
pub fn calculate_info_hash(info: &[u8]) -> [u8; 20] {
    let hashed = Sha1::digest(info);
    hashed.into()
}
