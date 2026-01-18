use std::{net::SocketAddr, sync::Arc};

use sha1::{Digest, Sha1};
use tokio::{
    net::TcpStream,
    sync::{Mutex, mpsc::UnboundedSender},
};

use crate::{
    StatusMessage,
    network::{
        DownloadError, PieceInfo,
        handshake::single_peer_handshake,
        message::{Message, read_message, send_message},
    },
    storage_worker::FilePiece,
};
pub async fn start_downloader(
    handshake_payload: [u8; 68],
    addr: SocketAddr,
    pieces: Arc<Mutex<Vec<PieceInfo>>>,
    fp_tx: Arc<UnboundedSender<FilePiece>>,
    status_tx: Arc<UnboundedSender<StatusMessage>>,
) -> Result<(), DownloadError> {
    let mut stream = TcpStream::connect(addr).await.map_err(|_| {
        status_tx
            .send(StatusMessage::PeerConnectionFailed(addr))
            .unwrap();
        DownloadError::PeerConnection
    })?;
    let _peer_id = single_peer_handshake(&mut stream, handshake_payload)
        .await
        .inspect_err(|_| {
            status_tx
                .send(StatusMessage::HandshakeFailed(addr))
                .unwrap();
        })?;
    status_tx.send(StatusMessage::PeerConnected(addr)).unwrap();
    peer_download(stream, pieces, fp_tx, &status_tx)
        .await
        .inspect_err(|_| {
            status_tx
                .send(StatusMessage::PeerDisconnected(addr))
                .unwrap();
        })?;
    Ok(())
}

const BLOCK_LENGTH: usize = 16384;

async fn peer_download(
    mut stream: TcpStream,
    pieces: Arc<Mutex<Vec<PieceInfo>>>,
    fp_tx: Arc<UnboundedSender<FilePiece>>,
    status_tx: &Arc<UnboundedSender<StatusMessage>>,
) -> Result<(), DownloadError> {
    let mut bitfield = match read_message(&mut stream).await {
        Ok(Message::Bitfield(bitfield)) => bitfield,
        _ => return Err(DownloadError::BitfieldNotProvided),
    };
    send_message(&mut stream, Message::Interested).await?;
    let mut choked = true;
    let mut errors = 0;
    loop {
        if choked {
            match read_message(&mut stream).await {
                Ok(Message::UnChoke) => choked = false,
                Ok(Message::Have(piece_index)) => {
                    set_bit_at(&mut bitfield, piece_index as usize, true)
                }
                _ => continue,
            }
        }
        let current_piece = find_piece(&bitfield, &pieces).await?;
        let mut piece_buffer = vec![0u8; current_piece.length];

        match peer_download_piece(&mut stream, &mut piece_buffer, &current_piece).await {
            Ok(new_choked) => choked = new_choked,
            Err(e) => {
                status_tx
                    .send(StatusMessage::PieceDownloadError(
                        stream.peer_addr().unwrap(),
                        current_piece.index,
                    ))
                    .unwrap();
                return_piece_to_queue(&pieces, current_piece).await;
                errors += 1;
                if errors >= 5 {
                    return Err(e);
                }
                continue;
            }
        }

        if check_integrity(&current_piece, &piece_buffer) {
            errors = 0;
            status_tx
                .send(StatusMessage::PieceDownloaded(
                    stream.peer_addr().unwrap(),
                    current_piece.index,
                ))
                .unwrap();
            fp_tx.send(FilePiece {
                piece: piece_buffer,
                index: current_piece.index,
            })?;
        } else {
            status_tx
                .send(StatusMessage::PieceDownloadError(
                    stream.peer_addr().unwrap(),
                    current_piece.index,
                ))
                .unwrap();
            return_piece_to_queue(&pieces, current_piece).await;
            return Err(DownloadError::WrongPiece);
        }
    }
}
fn check_integrity(piece: &PieceInfo, piece_buffer: &Vec<u8>) -> bool {
    let downloaded_hash = Sha1::digest(piece_buffer);
    piece.hash == downloaded_hash.as_slice()
}
async fn peer_download_piece(
    stream: &mut TcpStream,
    piece_buffer: &mut Vec<u8>,
    current_piece: &PieceInfo,
) -> Result<bool, DownloadError> {
    let mut block_id = 0;
    let blocks_num = piece_buffer.len().div_ceil(BLOCK_LENGTH);
    let mut choked = false;
    loop {
        let block_length = if block_id == blocks_num - 1 && piece_buffer.len() % BLOCK_LENGTH != 0 {
            piece_buffer.len() % BLOCK_LENGTH
        } else {
            BLOCK_LENGTH
        };
        send_message(
            stream,
            Message::Request {
                index: current_piece.index as u32,
                begin: (block_id * BLOCK_LENGTH) as u32,
                length: block_length as u32,
            },
        )
        .await?;
        loop {
            match read_message(stream).await? {
                Message::UnChoke => choked = false,
                Message::Choke => choked = true,
                Message::Piece { index, begin, data } if index as usize == current_piece.index => {
                    piece_buffer[(begin as usize)..(begin as usize) + data.len()]
                        .copy_from_slice(&data);
                    break;
                }
                _ => {}
            }
        }
        block_id += 1;
        if block_id == blocks_num {
            return Ok(choked);
        }
    }
}
async fn find_piece(
    peer_bitfield: &Vec<u8>,
    pieces_arc: &Arc<Mutex<Vec<PieceInfo>>>,
) -> Result<PieceInfo, DownloadError> {
    let mut pieces = pieces_arc.lock().await;
    for i in 0..pieces.len() {
        if read_bit_at(peer_bitfield, pieces[i].index) {
            return if pieces.len() == 1 {
                Ok(pieces[i].clone())
            } else {
                Ok(pieces.swap_remove(i))
            };
        }
    }
    Err(DownloadError::NoPiece)
}
async fn return_piece_to_queue(pieces_arc: &Arc<Mutex<Vec<PieceInfo>>>, piece: PieceInfo) {
    let mut pieces = pieces_arc.lock().await;
    pieces.push(piece);
}
fn read_bit_at(bitfield: &Vec<u8>, piece_index: usize) -> bool {
    let bitfield_ind = piece_index / 8;
    return (bitfield[bitfield_ind] >> (7 - (piece_index % 8))) & 1 == 1;
}
fn set_bit_at(bitfield: &mut Vec<u8>, piece_index: usize, state: bool) {
    let bitfield_ind = piece_index / 8;
    let mask = 1 << (7 - (piece_index % 8));
    if state {
        bitfield[bitfield_ind] |= mask;
    } else {
        bitfield[bitfield_ind] &= !mask;
    }
}
