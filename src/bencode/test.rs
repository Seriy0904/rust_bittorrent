use std::collections::BTreeMap;

use crate::bencode::decoder::*;

#[test]
fn test_decoding_int() {
    assert_eq!(
        decode_bencoded_value("i123e".as_bytes()).unwrap().0,
        Bencode::Int(123)
    );
    assert_eq!(
        decode_bencoded_value("i5e".as_bytes()).unwrap().0,
        Bencode::Int(5)
    );
    assert_eq!(
        decode_bencoded_value("i-54321e".as_bytes()).unwrap().0,
        Bencode::Int(-54321)
    );
}

#[test]
fn test_decoding_string() {
    assert_eq!(
        decode_bencoded_value(b"10:HelloWorld").unwrap().0,
        Bencode::String("HelloWorld".as_bytes().to_vec())
    );
    assert_eq!(
        decode_bencoded_value(b"4:RUST").unwrap().0,
        Bencode::String("RUST".as_bytes().to_vec())
    );
    assert_eq!(
        decode_bencoded_value(b"5:HelloWorld").unwrap().0,
        Bencode::String("Hello".as_bytes().to_vec())
    );
}

#[test]
fn test_decoding_list() {
    assert_eq!(
        decode_bencoded_value("li1ei2ei3ei4ei5ee".as_bytes())
            .unwrap()
            .0,
        Bencode::List(vec![
            Bencode::Int(1),
            Bencode::Int(2),
            Bencode::Int(3),
            Bencode::Int(4),
            Bencode::Int(5)
        ])
    );
    assert_eq!(
        decode_bencoded_value("l5:hello5:worldl5:hello5:worldl5:hello5:worldeee".as_bytes())
            .unwrap()
            .0,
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
        decode_bencoded_value("lllllllllleeeeeeeeee".as_bytes())
            .unwrap()
            .0,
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
    assert_eq!(
        decode_bencoded_value(b"de").unwrap().0,
        Bencode::Map(BTreeMap::new())
    );

    let mut expected = BTreeMap::new();
    expected.insert(
        String::from("cow"),
        Bencode::String("moo".as_bytes().to_vec()),
    );
    expected.insert(
        String::from("spam"),
        Bencode::String("eggs".as_bytes().to_vec()),
    );

    assert_eq!(
        decode_bencoded_value(b"d3:cow3:moo4:spam4:eggse")
            .unwrap()
            .0,
        Bencode::Map(expected)
    );
}
#[test]
fn test_decoding_nested() {
    let bencode = "d8:announce59:http://bt2.t-ru.org/ann?pk=0a3624315ffb6c15111a1360502435b413:announce-listll59:http://bt2.t-ru.org/ann?pk=0a3624315ffb6c15111a1360502435b4el31:http://retracker.local/announceeee";
    let mut map = BTreeMap::new();
    map.insert(
        String::from("announce"),
        Bencode::String(b"http://bt2.t-ru.org/ann?pk=0a3624315ffb6c15111a1360502435b4".to_vec()),
    );
    map.insert(
        String::from("announce-list"),
        Bencode::List(vec![
            Bencode::List(vec![Bencode::String(
                b"http://bt2.t-ru.org/ann?pk=0a3624315ffb6c15111a1360502435b4".to_vec(),
            )]),
            Bencode::List(vec![Bencode::String(
                b"http://retracker.local/announce".to_vec(),
            )]),
        ]),
    );
    assert_eq!(
        decode_bencoded_value(bencode.as_bytes()).unwrap().0,
        Bencode::Map(map)
    );
}
