use std::{fmt, path::Display};

pub mod decoder;
pub mod metainfo;
#[cfg(test)]
mod test;
pub mod torrent_reader;

#[derive(Debug)]
pub enum ParsingError {
    MapKeyIsNotString,
    UnexpectedEOF,
    UnacceptableSymbol,
    CollectionWithoutStart,
    MapNotFinished,
    TorrentFieldNotValid(String),
}
impl fmt::Display for ParsingError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParsingError::MapKeyIsNotString => {
                f.write_str("One of the map keys is not a UTF8 string")
            }
            ParsingError::UnexpectedEOF => {
                f.write_str("Bencode ended unexpectedly without valid ending")
            }
            ParsingError::UnacceptableSymbol => f.write_str("Unacceptable character, not "),
            ParsingError::CollectionWithoutStart => {
                f.write_str("Map or List ended without a start")
            }
            ParsingError::MapNotFinished => f.write_str("Map has key but not a value to it"),
            ParsingError::TorrentFieldNotValid(field) => {
                writeln!(f, "Torrent field {} is not valid", field)
            }
        }?;
        Ok(())
    }
}
impl std::error::Error for ParsingError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        None
    }
}
