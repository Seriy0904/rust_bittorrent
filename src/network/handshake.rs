use std::{net::Ipv4Addr, u8};

use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpStream,
    task::JoinSet,
};

use crate::network::Peer;

pub struct HandshakeError;
pub fn peers_handshake(
    addrs: Vec<(Ipv4Addr, u16)>,
    peer_id: &[u8; 20],
    info_hash: &[u8; 20],
) -> JoinSet<Result<(Peer, TcpStream), HandshakeError>> {
    let mut peers_handshake_tasks = JoinSet::new();
    for addr in addrs {
        let handshake_payload = gen_handhshake_payload(info_hash, peer_id);
        peers_handshake_tasks.spawn(single_peer_handshake(addr, handshake_payload));
    }
    peers_handshake_tasks
}
async fn single_peer_handshake(
    addr: (Ipv4Addr, u16),
    handshake_payload: [u8; 68],
) -> Result<(Peer, TcpStream), HandshakeError> {
    let mut stream = TcpStream::connect(addr).await.map_err(|_| HandshakeError)?;
    stream
        .write(&handshake_payload)
        .await
        .map_err(|_| HandshakeError)?;
    let mut handshake_response = [0u8; 68];
    stream
        .read(&mut handshake_response)
        .await
        .map_err(|_| HandshakeError)?;
    println!(
        "Tcp recieved: {:?}",
        String::from_utf8_lossy(&handshake_response)
    );
    if !correct_handshake_response(&handshake_response, &handshake_payload) {
        return Err(HandshakeError);
    }
    let mut peer_id = [0u8; 20];
    peer_id.copy_from_slice(&handshake_response[48..68]);
    Ok((
        Peer {
            ip: addr.0,
            port: addr.1,
            peer_id,
            choked: true,
        },
        stream,
    ))
}
fn gen_handhshake_payload(info_hash: &[u8; 20], peer_id: &[u8; 20]) -> [u8; 68] {
    let mut handshake_payload = [0u8; 68];
    handshake_payload[0] = 19;
    handshake_payload[1..20].copy_from_slice(b"BitTorrent protocol");
    handshake_payload[28..48].copy_from_slice(info_hash);
    handshake_payload[48..68].copy_from_slice(peer_id);
    return handshake_payload;
}
fn correct_handshake_response(handshake_payload: &[u8; 68], handshake_response: &[u8; 68]) -> bool {
    return handshake_payload[0] == 19
        && &handshake_payload[1..20] == b"BitTorrent protocol"
        && handshake_payload[28..48] == handshake_response[28..48];
}
