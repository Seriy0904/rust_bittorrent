use std::io::SeekFrom;

use thiserror::Error;
use tokio::{
    fs::OpenOptions,
    io::{self, AsyncSeekExt, AsyncWriteExt},
    sync::mpsc::UnboundedReceiver,
};

use crate::bencode::metainfo::TorrrentMetaInfo;

pub async fn start_storage_worker(
    mut rx: UnboundedReceiver<FilePiece>,
    metainfo: TorrrentMetaInfo,
) -> Result<(), StorageError> {
    let files = metainfo.info.files;
    let torrent_name = metainfo.info.name;
    let length_size = metainfo.info.length;
    let mut downloaded: usize = 0;

    let length = metainfo.info.pieces.len();
    let mut downloaded_size: u64 = 0;

    if files.len() == 1 {
        let mut file = OpenOptions::new()
            .write(true)
            .create(true)
            .open(torrent_name)
            .await
            .unwrap();

        while let Some(req) = rx.recv().await {
            file.seek(SeekFrom::Start(
                req.index as u64 * metainfo.info.piece_length as u64,
            ))
            .await?;
            // {
            //     let mut granted = torren_state.lock().await;
            //     granted.downloaded += req.piece.len() as u64;
            //     downloaded += req.piece.len() as u64;
            // }
            downloaded += 1;
            downloaded_size += req.piece.len() as u64;
            println!("Written: {}/{}", downloaded_size, length_size,);
            file.write(&req.piece).await?;
            if downloaded == length {
                println!("Finished downloading");
                return Ok(());
            }
        }
    } else {
        todo!()
    }
    Ok(())
}

pub struct FilePiece {
    pub piece: Vec<u8>,
    pub index: usize,
}
#[derive(Debug, Error)]
#[error("Error while opening/writing the file")]
pub struct StorageError(#[from] io::Error);
