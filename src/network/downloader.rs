use std::sync::Arc;

use sha1::{Digest, Sha1};
use tokio::{
    net::TcpStream,
    sync::{Mutex, mpsc::UnboundedSender},
};

use crate::{
    network::{
        DownloadError, Peer, TorrentState,
        message::{Message, read_message, send_message},
    },
    storage_worker::FilePiece,
};

const BLOCK_LENGTH: usize = 16384;

pub async fn peer_download(
    mut stream: TcpStream,
    mut peer: Peer,
    state: Arc<Mutex<TorrentState>>,
    fp_tx: Arc<UnboundedSender<FilePiece>>,
) -> Result<(), DownloadError> {
    let first_msg = read_message(&mut stream)
        .await
        .map_err(|e| DownloadError::ReadingMessage(e))?;

    if let Message::Bitfield(bitfield) = first_msg {
        peer.bitfield = bitfield;
    } else {
        return Err(DownloadError::BitfieldNotProvided);
    }
    send_message(&mut stream, Message::Interested).await?;
    let mut choked = true;
    loop {
        if choked {
            if let Message::UnChoke = read_message(&mut stream)
                .await
                .map_err(|e| DownloadError::ReadingMessage(e))?
            {
                choked = false;
            }
        } else {
            let (current_piece, mut piece_buffer) = {
                let mut granted = state.lock().await;
                gen_empty_piece(&peer.bitfield, &mut granted)?
            };
            peer_download_piece(&mut stream, &mut piece_buffer, current_piece).await?;
            let granted = state.lock().await;
            // println!(
            //     "{:}Sha comparing: \n{:?}\n{:?}",
            //     String::from_utf8_lossy(&peer.peer_id),
            //     &Sha1::digest(&piece_buffer),
            //     &granted.metainfo.info.pieces[current_piece]
            // );
            if &granted.metainfo.info.pieces[current_piece]
                == &Sha1::digest(&piece_buffer).as_slice()
            {
                fp_tx
                    .send(FilePiece {
                        piece: piece_buffer,
                        offset: (current_piece as u64)
                            * (granted.metainfo.info.piece_length as u64),
                    })
                    .map_err(|_| DownloadError::WrongPiece)?;
            }
        }
    }
}
async fn peer_download_piece(
    stream: &mut TcpStream,
    piece_buffer: &mut Vec<u8>,
    piece_ind: usize,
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
                index: piece_ind as u32,
                begin: (block_id * BLOCK_LENGTH) as u32,
                length: block_length as u32,
            },
        )
        .await?;
        let mut message = read_message(stream)
            .await
            .map_err(|e| DownloadError::ReadingMessage(e))?;
        loop {
            match message {
                Message::Choke => choked = true,
                Message::Piece { index, begin, data } if index as usize == piece_ind => {
                    piece_buffer[(begin as usize)..(begin as usize) + data.len()]
                        .copy_from_slice(&data);
                    break;
                }
                _ => {}
            }
            message = read_message(stream)
                .await
                .map_err(|e| DownloadError::ReadingMessage(e))?;
        }
        block_id += 1;
        if block_id == blocks_num {
            return Ok(choked);
        }
    }
}
fn gen_empty_piece(
    peer_bitfield: &Vec<u8>,
    state: &mut TorrentState,
) -> Result<(usize, Vec<u8>), DownloadError> {
    for i in 0..state.piece_queue.len() {
        if read_bit_at(peer_bitfield, state.piece_queue[i]) {
            let new_piece = state.piece_queue.swap_remove(i);
            let info = &state.metainfo.info;
            let piece_buf_len = if new_piece == info.pieces.len() - 1 {
                let remainder = info.length % info.piece_length as u64;
                if remainder == 0 {
                    info.piece_length
                } else {
                    remainder as usize
                }
            } else {
                info.piece_length
            };
            return Ok((new_piece, vec![0u8; piece_buf_len]));
        }
    }
    Err(DownloadError::NoPiece)
}

fn read_bit_at(bitfield: &Vec<u8>, piece_index: usize) -> bool {
    let bitfield_ind = piece_index / 8;
    return (bitfield[bitfield_ind] >> (7 - (piece_index % 8))) & 1 == 1;
}
fn _set_bit_at(bitfield: &mut Vec<u8>, piece_index: usize, state: bool) {
    let bitfield_ind = piece_index / 8;
    let mask = 1 << (7 - (piece_index % 8));
    // println!("Mask is {:b}", mask);
    if state {
        bitfield[bitfield_ind] |= mask;
    } else {
        bitfield[bitfield_ind] &= !mask;
    }
}
