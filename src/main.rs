mod bencode;
fn main() {
    println!(
        "Decoded: {:?}",
        bencode::decoder::decode_bencoded_value(
            "d8:announce17:http://test.local4:infod6:lengthi1024e4:name10:test.videoee".as_bytes()
        )
    );
}
