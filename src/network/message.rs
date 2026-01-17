use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpStream,
};

use crate::network::MessageError;
#[derive(Debug)]
pub enum Message {
    KeepAlive,
    Choke,
    UnChoke,
    Interested,
    NotInterested,
    Have(u32),
    Bitfield(Vec<u8>),
    Request {
        index: u32,
        begin: u32,
        length: u32,
    },
    Piece {
        index: u32,
        begin: u32,
        data: Vec<u8>,
    },
}

pub async fn read_message(stream: &mut TcpStream) -> Result<Message, MessageError> {
    let message_len = stream
        .read_u32()
        .await
        .map_err(|_| MessageError::MessageLen)? as usize;
    if message_len == 0 {
        return Ok(Message::KeepAlive);
    }
    let message_type = stream
        .read_u8()
        .await
        .map_err(|_| MessageError::MessageLen)?;

    return match message_type {
        0 => Ok(Message::Choke),
        1 => Ok(Message::UnChoke),
        2 => Ok(Message::Interested),
        3 => Ok(Message::NotInterested),
        _ => match message_type {
            4 => {
                let piece_index = stream
                    .read_u32()
                    .await
                    .map_err(|_| MessageError::MessageLen)?;
                Ok(Message::Have(piece_index))
            }
            5 => {
                let mut message = vec![0u8; message_len - 1];
                stream
                    .read_exact(&mut message)
                    .await
                    .map_err(|_| MessageError::MessageLen)?;
                Ok(Message::Bitfield(message))
            }
            6 => {
                let index = stream
                    .read_u32()
                    .await
                    .map_err(|_| MessageError::MessageRequest)?;
                let begin = stream
                    .read_u32()
                    .await
                    .map_err(|_| MessageError::MessageRequest)?;
                let length = stream
                    .read_u32()
                    .await
                    .map_err(|_| MessageError::MessageRequest)?;
                Ok(Message::Request {
                    index,
                    begin,
                    length,
                })
            }
            7 => {
                let index = stream
                    .read_u32()
                    .await
                    .map_err(|_| MessageError::MessagePiece)?;
                let begin = stream
                    .read_u32()
                    .await
                    .map_err(|_| MessageError::MessagePiece)?;
                let mut data = vec![0u8; message_len - 9];
                stream
                    .read_exact(&mut data)
                    .await
                    .map_err(|_| MessageError::MessagePiece)?;
                Ok(Message::Piece { index, begin, data })
            }
            _ => Err(MessageError::MessageUnknown),
        },
    };
}

pub async fn send_message(stream: &mut TcpStream, message: Message) -> Result<(), MessageError> {
    let buf: Vec<u8> = match message {
        Message::Choke => vec![0, 0, 0, 1, 0],
        Message::UnChoke => vec![0, 0, 0, 1, 1],
        Message::Interested => vec![0, 0, 0, 1, 2],
        Message::NotInterested => vec![0, 0, 0, 1, 3],
        Message::Have(peer_id) => {
            let pb = peer_id.to_be_bytes();
            vec![0, 0, 0, 1, 4, pb[0], pb[1], pb[2], pb[3]]
        }
        Message::Bitfield(bitfield) => {
            let mut message_bytes = Vec::with_capacity(5 + bitfield.len());
            message_bytes.extend((1 + bitfield.len() as u32).to_be_bytes());
            message_bytes.push(5);
            message_bytes.extend_from_slice(&bitfield);
            message_bytes
        }
        Message::Request {
            index,
            begin,
            length,
        } => {
            let mut message_bytes = Vec::with_capacity(17);
            message_bytes.extend([0, 0, 0, 13, 6]);
            message_bytes.extend(index.to_be_bytes());
            message_bytes.extend(begin.to_be_bytes());
            message_bytes.extend(length.to_be_bytes());
            message_bytes
        }
        Message::Piece { index, begin, data } => {
            let mut message_bytes = Vec::with_capacity(13 + data.len());
            message_bytes.extend((9 + data.len()).to_be_bytes());
            message_bytes.push(7);
            message_bytes.extend(index.to_be_bytes());
            message_bytes.extend(begin.to_be_bytes());
            message_bytes.extend(data);
            message_bytes
        }
        Message::KeepAlive => vec![0, 0, 0, 0],
    };
    stream
        .write(&buf)
        .await
        .map_err(|_| MessageError::CouldntSend)?;
    Ok(())
}
