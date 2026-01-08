use std::{env, fs, str::Bytes};

mod bencode;
fn main() {
    let args: Vec<String> = env::args().collect();
    let file =
        fs::read(format!("{}", args[1])).expect(&format!("File is not present: {}", args[1]));
    println!(
        "Decoded: len({})\n{:?}",
        file.len(),
        bencode::decoder::decode_bencoded_value(
            file.as_slice() // "d8:announce17:http://test.local4:infod6:lengthi1024e4:name10:test.videoee".as_bytes()
        )
    );
}
