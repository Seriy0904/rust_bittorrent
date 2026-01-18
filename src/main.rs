use std::{env, net::SocketAddr, sync::Arc};

use thiserror::Error;
use tokio::{
    sync::{Mutex, mpsc},
    task::JoinSet,
};

use crate::{
    bencode::{ParsingError, torrent_reader::read_torrent},
    network::{
        PieceInfo, TrackerError, downloader::start_downloader, handshake::gen_handhshake_payload,
        tracker::request_peers_list,
    },
    storage_worker::{FilePiece, StorageError, start_storage_worker},
};

mod bencode;
mod network;
mod storage_worker;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();
    torrent_manager(&args[1]).await?;

    Ok(())
}
#[derive(Debug, Error)]
enum TorrentError {
    #[error("Torrent file error: {0}")]
    Parsing(#[from] ParsingError),
    #[error("Tracker error: {0}")]
    Tracker(#[from] TrackerError),
    #[error("Storage Error: {0}")]
    Stotage(#[from] StorageError),
}
enum StatusMessage {
    PeerConnectionFailed(SocketAddr),
    HandshakeFailed(SocketAddr),
    PeerConnected(SocketAddr),
    PeerDisconnected(SocketAddr),
    PieceDownloaded(SocketAddr, usize),
    PieceDownloadError(SocketAddr, usize),
}
async fn torrent_manager(torrent_file_path: &str) -> Result<(), TorrentError> {
    let metainfo = read_torrent(torrent_file_path).map_err(|e| TorrentError::Parsing(e))?;
    let peer_id = b"76433642664923430943";
    let potential_peer_list = request_peers_list(&metainfo, peer_id).await?;
    let mut pieces = Vec::with_capacity(metainfo.info.pieces.len());
    for piece_ind in 0..metainfo.info.pieces.len() {
        pieces.push(PieceInfo {
            index: piece_ind,
            length: if piece_ind == metainfo.info.pieces.len() - 1
                && metainfo.info.length % metainfo.info.piece_length as u64 != 0
            {
                (metainfo.info.length % metainfo.info.piece_length as u64) as usize
            } else {
                metainfo.info.piece_length
            },
            hash: metainfo.info.pieces[piece_ind],
        });
    }
    println!("Pieces: {}", pieces.len());
    let pieces_overall = metainfo.info.pieces.len();
    let pieces_mutex = Arc::new(Mutex::new(pieces));

    let handshake_payload = gen_handhshake_payload(&metainfo.info.info_hash, peer_id);
    let (file_tx, file_rx) = mpsc::unbounded_channel::<FilePiece>();
    let file_tx = Arc::new(file_tx);
    let mut peers_num = potential_peer_list.len();
    let (status_tx, mut status_rx) = mpsc::unbounded_channel::<StatusMessage>();
    let status_tx = Arc::new(status_tx);
    let storage_worker = tokio::spawn(start_storage_worker(file_rx, metainfo));
    for potential_peer_addr in potential_peer_list {
        let pieces_arc = pieces_mutex.clone();
        let file_t_arcx = file_tx.clone();
        let status_tx_arc = status_tx.clone();
        tokio::spawn(async move {
            start_downloader(
                handshake_payload,
                potential_peer_addr,
                pieces_arc,
                file_t_arcx,
                status_tx_arc,
            )
            .await
        });
    }
    let mut pieces_num = 0;
    while let Some(status) = status_rx.recv().await {
        match status {
            StatusMessage::PeerConnectionFailed(socket_addr) => {
                peers_num -= 1;
                // print!("{} Couldn't connect", socket_addr)
            }
            StatusMessage::HandshakeFailed(socket_addr) => {
                peers_num -= 1;
                // print!("{} Handshake failed", socket_addr)
            }
            StatusMessage::PeerConnected(socket_addr) => {
                // print!("{} Peer connected", socket_addr)
            }
            StatusMessage::PeerDisconnected(socket_addr) => {
                peers_num -= 1;
                // print!("{} Peer disconnected", socket_addr)
            }
            StatusMessage::PieceDownloaded(socket_addr, piece) => {
                println!(
                    "{:.2}% peers: {}",
                    (100.0 * pieces_num as f32) / (pieces_overall as f32),
                    peers_num
                );
                pieces_num += 1;
                if pieces_num == pieces_overall {
                    break;
                }
            }
            StatusMessage::PieceDownloadError(socket_addr, piece) => {
                // print!("{} {} piece error", socket_addr, piece)
            }
        }
    }
    storage_worker.await.unwrap()?;
    print!("Finished");
    // peer_tasks.abort_all();
    Ok(())
}
