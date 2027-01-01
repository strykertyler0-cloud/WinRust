//! SHA-256 of files and bytes, as lower-case hex.
use sha2::{Digest, Sha256};

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

pub fn sha256_hex(data: &[u8]) -> String {
    hex(&Sha256::digest(data))
}

/// Everything `r` gives, read in pieces so that a large file never sits in memory. `go_on` gets the bytes read so far after
/// each piece; None when it said stop.
pub fn sha256_read(r: &mut impl std::io::Read, mut go_on: impl FnMut(u64) -> bool) -> std::io::Result<Option<String>> {
    let (mut sha, mut buf, mut read) = (Sha256::new(), vec![0u8; 1 << 20], 0u64);
    loop {
        let n = r.read(&mut buf)?;
        if n == 0 { break; }
        sha.update(&buf[..n]);
        read += n as u64;
        if !go_on(read) { return Ok(None); }
    }
    Ok(Some(hex(&sha.finalize())))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pieces_give_the_hash_of_the_whole_and_stop_when_told() {
        assert_eq!(sha256_hex(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        let data = vec![7u8; (1 << 20) + 5];
        assert_eq!(sha256_read(&mut &data[..], |_| true).unwrap().unwrap(), sha256_hex(&data));
        assert_eq!(sha256_read(&mut &data[..], |_| false).unwrap(), None);
    }
}
