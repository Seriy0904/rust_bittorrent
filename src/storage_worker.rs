use std::{io::SeekFrom, sync::Arc};

use tokio::{
    fs::OpenOptions,
    io::{AsyncSeekExt, AsyncWriteExt},
    sync::{Mutex, mpsc::UnboundedReceiver},
};

use crate::{bencode::metainfo::TorrentSingleFileInfo, network::TorrentState};

pub async fn start_worker(
    mut rx: UnboundedReceiver<FilePiece>,
    torren_state: Arc<Mutex<TorrentState>>,
) -> Result<(), Box<dyn std::error::Error>> {
    let (files, torrent_name, length) = {
        let granted = torren_state.lock().await;
        (
            granted.metainfo.info.files.clone(),
            granted.metainfo.info.name.clone(),
            granted.metainfo.info.length,
        )
    };
    let mut downloaded = 0;
    if files.len() == 1 {
        let mut file = OpenOptions::new()
            .write(true)
            .create(true)
            .open(torrent_name)
            .await
            .unwrap();

        while let Some(req) = rx.recv().await {
            file.seek(SeekFrom::Start(req.offset)).await?;
            downloaded += req.piece.len();
            file.write(&req.piece).await?;
            print!("                                               \r");
            print!(
                "Wrote piece with offset: {}%",
                (downloaded as f32 / length as f32)
            );
        }
    } else {
        todo!()
    }
    Ok(())
}

pub struct FilePiece {
    pub piece: Vec<u8>,
    pub offset: u64,
}
