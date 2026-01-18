use thiserror::Error;
use tokio::{io, sync::mpsc::error::SendError};

use crate::{bencode::BencodeError, storage_worker::FilePiece};

pub mod downloader;
pub mod handshake;
pub mod message;
pub mod tracker;

pub fn bytes_to_url_encoded(bytes: &[u8; 20]) -> String {
    bytes
        .iter()
        .fold(String::new(), |acc, b| format!("{}%{:02x}", acc, b))
}

#[derive(Debug, Clone)]
pub struct PieceInfo {
    pub index: usize,
    pub length: usize,
    pub hash: [u8; 20],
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
    #[error("Send/Read message error {0}")]
    SendingMessage(#[from] MessageError),
    #[error("Recieved piece we are not expecting")]
    WrongPiece,
    #[error("Writing piece to the file buffer channel error {0}")]
    FileChannel(#[from] SendError<FilePiece>),
    #[error("Handashake from peer is not valid")]
    HandshakeError,
    #[error("Couldn't connect to a peer")]
    PeerConnection,
}

#[derive(Debug, Error)]
pub enum MessageError {
    #[error("Couldn't send a message {0}")]
    CouldntSend(#[from] io::Error),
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
