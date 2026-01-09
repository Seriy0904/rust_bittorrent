use crate::bencode::{
    ParsingError,
    decoder::{Bencode, decode_bencoded_value},
    metainfo::{FileInfo, TorrentFileMeta, TorrentInfo, calculate_info_hash},
};
use std::fs;

pub fn read_torrent(path: &str) -> Result<TorrentFileMeta, ParsingError> {
    let file = fs::read(path).expect(&format!("File is not present: {}", path));

    let (bencode_decoded, info_range) = decode_bencoded_value(&file)?;
    println!("{:?}", bencode_decoded);

    let torrent_meta = if let Bencode::Map(torrent_map) = bencode_decoded {
        let announce = if let Some(Bencode::String(announce)) = &torrent_map.get("announce") {
            String::from_utf8_lossy(announce).to_string()
        } else {
            return Err(ParsingError::TorrentFieldNotValid(String::from(
                "Announce is not a invalid",
            )));
        };
        let info = if let Some(Bencode::Map(info)) = &torrent_map.get("info") {
            let piece_length = if let Some(Bencode::Int(piece_length)) = &info.get("piece length") {
                *piece_length
            } else {
                return Err(ParsingError::TorrentFieldNotValid(String::from(
                    "Piece length invalid",
                )));
            };

            let name = if let Some(Bencode::String(name)) = &info.get("name") {
                String::from_utf8_lossy(name).to_string()
            } else {
                return Err(ParsingError::TorrentFieldNotValid(String::from(
                    "Name invalid",
                )));
            };
            let pieces = if let Some(Bencode::String(pieces)) = &info.get("pieces") {
                pieces.clone()
            } else {
                return Err(ParsingError::TorrentFieldNotValid(String::from(
                    "Pieces are not invalid",
                )));
            };
            let files = if let Some(Bencode::Int(length)) = &info.get("length") {
                vec![FileInfo {
                    file_path: vec![name.clone()],
                    file_length: *length,
                }]
            } else if let Some(Bencode::List(files_list)) = &info.get("files") {
                let mut files = vec![];
                for file in files_list {
                    if let Bencode::Map(file_details) = file {
                        let file_path =
                            if let Some(Bencode::List(file_path)) = &file_details.get("path") {
                                let mut path = vec![];
                                for dir in file_path {
                                    if let Bencode::String(dir_str) = dir {
                                        path.push(String::from_utf8_lossy(dir_str).to_string());
                                    } else {
                                        return Err(ParsingError::TorrentFieldNotValid(
                                            String::from("File path is not valid"),
                                        ));
                                    }
                                }
                                path
                            } else {
                                return Err(ParsingError::TorrentFieldNotValid(String::from(
                                    "Files info are not valid",
                                )));
                            };
                        let file_length =
                            if let Some(Bencode::Int(length)) = &file_details.get("length") {
                                *length
                            } else {
                                return Err(ParsingError::TorrentFieldNotValid(String::from(
                                    "Files info are not valid",
                                )));
                            };
                        files.push(FileInfo {
                            file_path,
                            file_length,
                        });
                    }
                }
                files
            } else {
                return Err(ParsingError::TorrentFieldNotValid(String::from(
                    "Files info are not valid",
                )));
            };
            let info_hash = calculate_info_hash(&file[info_range.start..info_range.end + 1]);
            TorrentInfo {
                pieces,
                piece_length,
                name,
                files,
                info_hash,
            }
        } else {
            return Err(ParsingError::TorrentFieldNotValid(String::from(
                "Info field is not valid",
            )));
        };
        TorrentFileMeta { announce, info }
    } else {
        return Err(ParsingError::TorrentFieldNotValid(String::from(
            "Announce field is not valid",
        )));
    };
    return Ok(torrent_meta);
}
