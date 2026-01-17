use std::net::{IpAddr, Ipv4Addr, SocketAddr, ToSocketAddrs};

use crate::{
    bencode::{
        decoder::{Bencode, decode_bencoded_value},
        metainfo::TorrentFileMeta,
    },
    network::{TrackerError, bytes_to_url_encoded},
};

pub async fn request_peers_list(
    torrent_meta: &TorrentFileMeta,
    self_peer_id: &[u8; 20],
) -> Result<Vec<SocketAddr>, TrackerError> {
    let bencode = request_tracker(torrent_meta, self_peer_id, 0, 0).await?;
    println!("Response from tracker: {:?}", bencode);
    let peers_list = if let Bencode::Map(response_map) = bencode {
        if let Some(peers_bencode) = response_map.get("peers") {
            if let Bencode::String(peers) = peers_bencode {
                let mut ips_ports = vec![];
                for i in 0..(peers.len() / 6) {
                    let offset = i * 6;
                    if peers.len() < offset + 6 {
                        return Err(TrackerError::InvalidIP);
                    }
                    let ip_addr = Ipv4Addr::new(
                        peers[offset],
                        peers[offset + 1],
                        peers[offset + 2],
                        peers[offset + 3],
                    );
                    let port: u16 = peers[offset + 4] as u16 * 256 + peers[offset + 5] as u16;
                    let new_socket_addr = SocketAddr::new(IpAddr::V4(ip_addr), port);
                    println!("New addr: {:?}", new_socket_addr);
                    ips_ports.push(new_socket_addr);
                }
                if !ips_ports.is_empty() {
                    ips_ports
                } else {
                    return Err(TrackerError::IPListEmpty);
                }
            } else if let Bencode::List(peers) = peers_bencode {
                let mut ips_ports = vec![];
                for peer_bencode in peers {
                    if let Bencode::Map(peer_map) = peer_bencode
                        && let Some(Bencode::String(ip)) = peer_map.get("ip")
                        && let Some(Bencode::Int(port)) = peer_map.get("port")
                    {
                        if let Ok(parsed_ip) = String::from_utf8_lossy(&ip).parse::<IpAddr>() {
                            ips_ports.push(SocketAddr::new(parsed_ip, (*port) as u16));
                        }
                    }
                }
                if !ips_ports.is_empty() {
                    ips_ports
                } else {
                    return Err(TrackerError::IPListEmpty);
                }
            } else {
                return Err(TrackerError::NoPeers);
            }
        } else {
            return Err(TrackerError::NoPeers);
        }
    } else {
        return Err(TrackerError::NotMap);
    };
    Ok(peers_list)
}
pub async fn request_tracker(
    torrent_meta: &TorrentFileMeta,
    self_peer_id: &[u8; 20],
    downloaded: u64,
    uploaded: u64,
) -> Result<Bencode, TrackerError> {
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
    println!("Torrent request: {:?}", req);
    let result = req.send().await.map_err(|_| TrackerError::RequestSending)?;

    let body = result
        .bytes()
        .await
        .map_err(|_| TrackerError::RequestSending)?;
    Ok(decode_bencoded_value(&body)?.0)
}
