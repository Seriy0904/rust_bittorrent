use std::{env, sync::Arc};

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
    let pieces_mutex = Arc::new(Mutex::new(pieces));

    let handshake_payload = gen_handhshake_payload(&metainfo.info.info_hash, peer_id);
    let (tx, rx) = mpsc::unbounded_channel::<FilePiece>();
    let tx = Arc::new(tx);
    let mut peer_tasks = JoinSet::new();
    let mut peers = potential_peer_list.len();
    for potential_peer_addr in potential_peer_list {
        let pieces_arc = pieces_mutex.clone();
        let file_piece_tx = tx.clone();
        peer_tasks.spawn(async move {
            start_downloader(
                handshake_payload,
                potential_peer_addr,
                pieces_arc,
                file_piece_tx,
            )
            .await
        });
    }

    tokio::spawn(async move {
        while let Some(Ok(res)) = peer_tasks.join_next().await {
            peers -= 1;
            println!("Peer overall: {}", peers);
            match res {
                Ok(_) => println!("Peer has  finished"),
                Err(e) => println!("Err: {}", e),
            };
        }
    });
    start_storage_worker(rx, metainfo).await?;
    // peer_tasks.abort_all();
    Ok(())
}
