use std::{env, sync::Arc};

use thiserror::Error;
use tokio::sync::{Mutex, mpsc};

use crate::{
    bencode::{ParsingError, torrent_reader::read_torrent},
    network::{
        TorrentState, TrackerError, downloader::peer_download, handshake::peers_handshake,
        tracker::request_peers_list,
    },
    storage_worker::{FilePiece, start_worker},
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
}
async fn torrent_manager(torrent_file_path: &str) -> Result<(), TorrentError> {
    let metainfo = read_torrent(torrent_file_path).map_err(|e| TorrentError::Parsing(e))?;
    let peer_id = b"76433642664923430943";
    let potential_peer_list = request_peers_list(&metainfo, peer_id).await?;
    let mut peer_tasks = peers_handshake(potential_peer_list, peer_id, &metainfo.info.info_hash);
    let torrent_state_arc = Arc::new(Mutex::new(TorrentState::new(metainfo)));

    let (tx, rx) = mpsc::unbounded_channel::<FilePiece>();
    let tx = Arc::new(tx);
    let torrent_state_cloned = torrent_state_arc.clone();
    // tokio::spawn(async move {
    // });

    while let Some(peer_task) = peer_tasks.join_next().await {
        if let Ok(Ok((peer, stream))) = peer_task {
            let torrent_state_cloned = torrent_state_arc.clone();
            let file_piece_tx = tx.clone();
            tokio::spawn(peer_download(
                stream,
                peer,
                torrent_state_cloned,
                file_piece_tx,
            ));
        } else if let Ok(Err(_)) = peer_task {
            println!("HandshakeError")
        }
    }
    start_worker(rx, torrent_state_cloned).await.unwrap();

    Ok(())
}
