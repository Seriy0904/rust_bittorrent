use std::{net::Ipv4Addr, str::Utf8Error};

use tokio::net::TcpStream;

use crate::{
    bencode::{
        decoder::{Bencode, decode_bencoded_value},
        metainfo::TorrentFileMeta,
    },
    network::bytes_to_url_encoded,
};

pub async fn request_peers_list(
    torrent_meta: &TorrentFileMeta,
    self_peer_id: &[u8; 20],
) -> Result<Vec<(Ipv4Addr, u16)>, Box<dyn std::error::Error>> {
    let bencode = request_tracker(torrent_meta, self_peer_id, 0, 0).await?;

    let peers_list = if let Bencode::Map(response_map) = bencode {
        if let Some(peers_bencode) = response_map.get("peers")
            && let Bencode::String(peers) = peers_bencode
        {
            let mut ips_ports = vec![];
            println!("Ip encoded: {:?}", peers);
            for i in 0..(peers.len() / 6) {
                let offset = i * 6;
                if peers.len() < offset + 6 {
                    panic!("Invalid ip encoded");
                }
                let ip_addr = Ipv4Addr::new(
                    peers[offset],
                    peers[offset + 1],
                    peers[offset + 2],
                    peers[offset + 3],
                );
                let port: u16 = peers[offset + 4] as u16 * 256 + peers[offset + 5] as u16;
                ips_ports.push((ip_addr, port));

                println!("Ip: {:?} port: {}", ip_addr, port);
            }
            if !ips_ports.is_empty() {
                ips_ports
            } else {
                panic!("Ip list is empty");
            }
        } else {
            panic!("Peers field is not present in the response");
        }
    } else {
        panic!("Response is not a bencode map");
    };
    Ok(peers_list)
}
pub async fn request_tracker(
    torrent_meta: &TorrentFileMeta,
    self_peer_id: &[u8; 20],
    downloaded: u64,
    uploaded: u64,
) -> Result<Bencode, Box<dyn std::error::Error>> {
    let query = format!(
        "{}{}peer_id={}&info_hash={}&left={}&compact=1&downloaded={}&uploaded={}&port={}",
        torrent_meta.announce,
        if torrent_meta.announce.contains("?") {
            "&"
        } else {
            "?"
        },
        bytes_to_url_encoded(self_peer_id),
        bytes_to_url_encoded(&torrent_meta.info.info_hash),
        torrent_meta.info.length.to_string(),
        downloaded,
        uploaded,
        "6881",
    );

    let c = reqwest::Client::new();
    let req = c
        .get(query)
        .header("User-Agent", "MyRustClient/1.0")
        .header("Connection", "close");

    println!("Request: {:?}\n", req);

    let result = req.send().await?;

    let body = result.bytes().await?;
    Ok(decode_bencoded_value(&body)?.0)
}
