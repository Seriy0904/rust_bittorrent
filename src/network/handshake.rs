use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpStream,
};

use crate::network::DownloadError;

pub async fn single_peer_handshake(
    stream: &mut TcpStream,
    handshake_payload: [u8; 68],
) -> Result<[u8; 20], DownloadError> {
    stream
        .write(&handshake_payload)
        .await
        .map_err(|_| DownloadError::HandshakeError)?;
    let mut handshake_response = [0u8; 68];
    stream
        .read(&mut handshake_response)
        .await
        .map_err(|_| DownloadError::HandshakeError)?;

    if !correct_handshake_response(&handshake_response, &handshake_payload) {
        return Err(DownloadError::HandshakeError);
    }
    let mut peer_id = [0u8; 20];
    peer_id.copy_from_slice(&handshake_response[48..68]);
    Ok(peer_id)
}
pub fn gen_handhshake_payload(info_hash: &[u8; 20], peer_id: &[u8; 20]) -> [u8; 68] {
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
