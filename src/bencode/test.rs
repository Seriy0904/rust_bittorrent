use std::collections::BTreeMap;

use crate::bencode::decoder::*;

#[test]
fn test_decoding_int() {
    assert_eq!(decode_bencoded_value("i123e".as_bytes()), Bencode::Int(123));
    assert_eq!(decode_bencoded_value("i5e".as_bytes()), Bencode::Int(5));
    assert_eq!(
        decode_bencoded_value("i-54321e".as_bytes()),
        Bencode::Int(-54321)
    );
}

#[test]
fn test_decoding_string() {
    assert_eq!(
        decode_bencoded_value(b"10:HelloWorld"),
        Bencode::String("HelloWorld".as_bytes().to_vec())
    );
    assert_eq!(
        decode_bencoded_value(b"4:RUST"),
        Bencode::String("RUST".as_bytes().to_vec())
    );
    assert_eq!(
        decode_bencoded_value(b"5:HelloWorld"),
        Bencode::String("Hello".as_bytes().to_vec())
    );
}

#[test]
fn test_decoding_list() {
    assert_eq!(
        decode_bencoded_value("li1ei2ei3ei4ei5ee".as_bytes()),
        Bencode::List(vec![
            Bencode::Int(1),
            Bencode::Int(2),
            Bencode::Int(3),
            Bencode::Int(4),
            Bencode::Int(5)
        ])
    );
    assert_eq!(
        decode_bencoded_value("l5:hello5:worldl5:hello5:worldl5:hello5:worldeee".as_bytes()),
        Bencode::List(vec![
            Bencode::String("hello".as_bytes().to_vec()),
            Bencode::String("world".as_bytes().to_vec()),
            Bencode::List(vec![
                Bencode::String("hello".as_bytes().to_vec()),
                Bencode::String("world".as_bytes().to_vec()),
                Bencode::List(vec![
                    Bencode::String("hello".as_bytes().to_vec()),
                    Bencode::String("world".as_bytes().to_vec())
                ])
            ])
        ])
    );
    assert_eq!(
        decode_bencoded_value("lllllllllleeeeeeeeee".as_bytes()),
        Bencode::List(vec![Bencode::List(vec![Bencode::List(vec![
            Bencode::List(vec![Bencode::List(vec![Bencode::List(vec![
                Bencode::List(vec![Bencode::List(vec![Bencode::List(vec![
                    Bencode::List(vec![])
                ])])])
            ])])])
        ])])])
    );
}

#[test]
fn test_decoding_maps() {
    assert_eq!(decode_bencoded_value(b"de"), Bencode::Map(BTreeMap::new()));

    let mut expected = BTreeMap::new();
    expected.insert(b"cow".to_vec(), Bencode::String("moo".as_bytes().to_vec()));
    expected.insert(
        b"spam".to_vec(),
        Bencode::String("eggs".as_bytes().to_vec()),
    );

    assert_eq!(
        decode_bencoded_value(b"d3:cow3:moo4:spam4:eggse"),
        Bencode::Map(expected)
    );
}
