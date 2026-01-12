use std::{env, net::Ipv4Addr, vec};

use crate::{
    bencode::torrent_reader::read_torrent,
    network::{TorrentState, handshake::peers_handshake, tracker::request_peers_list},
};

mod bencode;
mod network;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();
    let torrent_meta = read_torrent(&args[1])?;
    let peer_id = b"76433642664923430943";
    let potential_peer_list = request_peers_list(&torrent_meta, peer_id).await?;
    let mut peer_tasks =
        peers_handshake(potential_peer_list, peer_id, &torrent_meta.info.info_hash);
    let mut peers = vec![];
    while let Some(peer_task) = peer_tasks.join_next().await {
        if let Ok(Ok((peer, stream))) = peer_task {
            peers.push(peer);
        }
    }

    let torrent_state = TorrentState {
        peers,
        metainfo: torrent_meta,
        downloaded: 0,
        uploaded: 0,
    };

    Ok(())
}
