use core::fmt;
use std::{collections::BTreeMap, fmt::Debug, ops::Range, vec};

use crate::bencode::ParsingError;

#[derive(PartialEq)]
pub enum Bencode {
    Int(i64),
    String(Vec<u8>),
    List(Vec<Bencode>),
    Map(BTreeMap<String, Bencode>),
}
impl fmt::Debug for Bencode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Int(n) => write!(f, "\"{}\"", n),
            Self::String(s) => match str::from_utf8(s) {
                Ok(v) => write!(f, "{:?}", v),
                Err(_) => write!(f, "\"<binary len={}>\"", s.len()),
            },
            Self::List(l) => f.debug_list().entries(l).finish(),
            Self::Map(m) => {
                let mut map = f.debug_map();
                for (k, v) in m {
                    map.entry(&k, v);
                }
                map.finish()
            }
        }
    }
}
enum StackItem {
    List(Vec<Bencode>),
    Map(BTreeMap<String, Bencode>),
    MapWaitingForValue(BTreeMap<String, Bencode>, String),
}
impl Debug for StackItem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::List(arg0) => f.debug_tuple(&format!("List: {}", arg0.len())).finish(),
            Self::Map(_) => f.debug_tuple("Map").finish(),
            Self::MapWaitingForValue(..) => f.debug_tuple("MapWaitingForValue").finish(),
        }
    }
}
pub fn decode_bencoded_value(
    encoded_bytes: &[u8],
) -> Result<(Bencode, Range<usize>), ParsingError> {
    let mut collection_stack: Vec<StackItem> = vec![];
    let mut read_ind = 0;
    let mut info_range = 0..0;
    while read_ind < encoded_bytes.len() {
        let current_byte = encoded_bytes[read_ind];
        let new_element = match current_byte {
            b'i' => Bencode::Int(decode_int(encoded_bytes, &mut read_ind)),
            b'0'..=b'9' => Bencode::String(decode_string(encoded_bytes, &mut read_ind)),
            b'e' => {
                read_ind += 1;
                let last_collection = match collection_stack
                    .pop()
                    .ok_or_else(|| ParsingError::CollectionWithoutStart)?
                {
                    StackItem::List(list) => Bencode::List(list),
                    StackItem::Map(map) => Bencode::Map(map),
                    _ => return Err(ParsingError::MapNotFinished),
                };
                if collection_stack.is_empty() {
                    return Ok((last_collection, info_range));
                }
                last_collection
            }
            b'l' | b'd' => {
                collection_stack.push(if current_byte == b'l' {
                    StackItem::List(vec![])
                } else {
                    StackItem::Map(BTreeMap::new())
                });
                read_ind += 1;
                continue;
            }
            _ => return Err(ParsingError::UnacceptableSymbol),
        };
        if let Some(last_collection) = collection_stack.last_mut() {
            match last_collection {
                StackItem::List(list) => list.push(new_element),
                StackItem::Map(_) => {
                    if let Bencode::String(key) = new_element
                        && let StackItem::Map(map) = collection_stack.pop().unwrap()
                    {
                        if collection_stack.len() == 0 && key == b"info" {
                            info_range = read_ind..0;
                        }
                        collection_stack.push(StackItem::MapWaitingForValue(
                            map,
                            String::from_utf8(key).or(Err(ParsingError::MapKeyIsNotString))?,
                        ));
                    } else {
                        return Err(ParsingError::MapKeyIsNotString);
                    }
                }
                StackItem::MapWaitingForValue(..) => {
                    let (mut map, key) = match collection_stack.pop().unwrap() {
                        StackItem::MapWaitingForValue(map, key) => (map, key),
                        _ => unreachable!(),
                    };
                    if collection_stack.len() == 0 && key == "info" {
                        info_range = info_range.start..(read_ind - 1);
                    }
                    map.insert(key, new_element);
                    collection_stack.push(StackItem::Map(map));
                }
            }
            continue;
        }
        return Ok((new_element, info_range));
    }
    return Err(ParsingError::UnexpectedEOF);
}
fn decode_int(encoded_bytes: &[u8], read_ind: &mut usize) -> i64 {
    *read_ind += 1;
    let minus = encoded_bytes[*read_ind] == b'-';
    if minus {
        *read_ind += 1;
    }
    let mut read_int = 0;
    while encoded_bytes[*read_ind] != b'e' {
        read_int =
            read_int * 10 + (if minus { -1 } else { 1 } * (encoded_bytes[*read_ind] - b'0') as i64);
        *read_ind += 1;
    }
    *read_ind += 1;
    return read_int;
}

fn decode_string(encoded_bytes: &[u8], read_ind: &mut usize) -> Vec<u8> {
    let mut string_len = 0;
    while encoded_bytes[*read_ind] != b':' {
        string_len = string_len * 10 + (encoded_bytes[*read_ind] - b'0') as usize;
        *read_ind += 1;
    }
    *read_ind += string_len + 1;
    return encoded_bytes[*read_ind - string_len..*read_ind].to_vec();
}
