use std::u8;

use sha1::{Digest, Sha1};
#[derive(Debug)]
pub struct TorrentFileMeta {
    pub announce: String,
    pub info: TorrentInfo,
}
#[derive(Debug)]
pub struct TorrentInfo {
    pub pieces: Vec<u8>,
    pub piece_length: i64,
    pub name: String,
    pub files: Vec<FileInfo>,
    pub info_hash: [u8; 20],
}
#[derive(Debug)]
pub struct FileInfo {
    pub file_path: Vec<String>,
    pub file_length: i64,
}
pub fn calculate_info_hash(info: &[u8]) -> [u8; 20] {
    let hashed = Sha1::digest(info);
    hashed.into()
}
