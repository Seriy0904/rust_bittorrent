use std::net::IpAddr;

use thiserror::Error;

use crate::bencode::{BencodeError, metainfo::TorrentFileMeta};

pub mod downloader;
pub mod handshake;
pub mod message;
pub mod tracker;

pub fn bytes_to_url_encoded(bytes: &[u8; 20]) -> String {
    bytes
        .iter()
        .fold(String::new(), |acc, b| format!("{}%{:02x}", acc, b))
}
#[derive(Debug)]
pub struct Peer {
    pub ip: IpAddr,
    pub port: u16,
    pub peer_id: [u8; 20],
    pub bitfield: Vec<u8>,
}
pub struct TorrentState {
    // pub peers: Vec<Peer>,
    pub piece_queue: Vec<usize>,
    pub metainfo: TorrentFileMeta,
    pub downloaded: u64,
    pub uploaded: u64,
    pub bitfield: Vec<u8>,
}
impl TorrentState {
    pub fn new(metainfo: TorrentFileMeta) -> Self {
        let bitfield: Vec<u8> = vec![0u8; metainfo.info.pieces.len().div_ceil(8)];
        let piece_queue = (0..metainfo.info.pieces.len()).collect();
        Self {
            // peers: vec![],
            metainfo,
            piece_queue: piece_queue,
            downloaded: 0,
            uploaded: 0,
            bitfield,
        }
    }
}

#[derive(Debug, Error)]
pub enum TrackerError {
    #[error("Decoding bencode from tracker error: {0}")]
    DecodingError(#[from] BencodeError),
    #[error("There was an error when sending request to the tracker")]
    RequestSending,
    #[error("IP and port should be encoded in 6 bytes")]
    InvalidIP,
    #[error("No IPs were provided by the tracker")]
    IPListEmpty,
    #[error("No info about peer was provided by the tracker")]
    NoPeers,
    #[error("Tracker response is not a map")]
    NotMap,
}

#[derive(Debug, Error)]
pub enum DownloadError {
    #[error("Bitfield or Have message has not been provided")]
    BitfieldNotProvided,
    #[error("Peer doesn't have the peers we need")]
    NoPiece,
    #[error("Sending message error")]
    SendingMessage(#[from] MessageError),
    #[error("Reading message error {0}")]
    ReadingMessage(MessageError),
    #[error("Recieved piece we are not expecting")]
    WrongPiece,
    #[error("Writing piece to the file buffer channel error")]
    FileChannel,
}

#[derive(Debug, Error)]
pub enum MessageError {
    #[error("Couldn't send a message")]
    CouldntSend,
    #[error("Couldn't read a message len")]
    MessageLen,
    #[error("Couldn't read a message type")]
    MessageType,
    #[error("Couldn't read a piece index a peer has")]
    MessageHave,
    #[error("Couldn't read a peer's bitfield")]
    MessageBitfield,
    #[error("Couldn't read a peer's request message")]
    MessageRequest,
    #[error("Couldn't read a peer's piece message")]
    MessagePiece,
    #[error("Message type is not defined by the stadart")]
    MessageUnknown,
}
