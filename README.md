A little torrent downloader written in rust just for fun, it implements the first [spec](https://www.bittorrent.org/beps/bep_0003.html). The bencode decoder is also implemented. This project doesn't implement uTP, web seeds, ot any flags yet

# Usage
To try it you can just run
```bash
cargo run torrent_file_name
```
This command will download the torrent file into the same directory

# Used libraries
* [tokio](https://github.com/tokio-rs/tokio) for tcp and async runtime
* [reqwest](https://github.com/seanmonstar/reqwest?tab=readme-ov-file) for requesting tracker throught http
* [thiserror](https://github.com/dtolnay/thiserror) for error types
* [sha1](https://github.com/RustCrypto/hashes/tree/master/sha1) for hashing
