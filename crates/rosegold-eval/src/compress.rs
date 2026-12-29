use std::io::{Read, Write};

use flate2::read::{DeflateDecoder, GzDecoder, ZlibDecoder};
use flate2::write::{DeflateEncoder, GzEncoder, ZlibEncoder};
use flate2::Compression;

const MAX_OUT: usize = 64 * 1024 * 1024;

pub fn gzip(input: &[u8]) -> Result<Vec<u8>, String> {
    encode(input, Kind::Gzip)
}

pub fn gunzip(input: &[u8]) -> Result<Vec<u8>, String> {
    decode(input, Kind::Gzip)
}

pub fn deflate(input: &[u8]) -> Result<Vec<u8>, String> {
    encode(input, Kind::Deflate)
}

pub fn inflate(input: &[u8]) -> Result<Vec<u8>, String> {
    decode(input, Kind::Deflate)
}

pub fn zlib(input: &[u8]) -> Result<Vec<u8>, String> {
    encode(input, Kind::Zlib)
}

pub fn unzlib(input: &[u8]) -> Result<Vec<u8>, String> {
    decode(input, Kind::Zlib)
}

#[derive(Clone, Copy)]
enum Kind {
    Gzip,
    Deflate,
    Zlib,
}

impl Kind {
    fn encode_fail(self) -> &'static str {
        match self {
            Kind::Gzip => "gzip compress failed",
            Kind::Deflate => "deflate compress failed",
            Kind::Zlib => "zlib compress failed",
        }
    }

    fn decode_fail(self) -> &'static str {
        match self {
            Kind::Gzip => "invalid gzip",
            Kind::Deflate => "invalid deflate",
            Kind::Zlib => "invalid zlib",
        }
    }
}

fn encode(input: &[u8], kind: Kind) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    let result = match kind {
        Kind::Gzip => {
            let mut enc = GzEncoder::new(&mut out, Compression::default());
            enc.write_all(input).and_then(|_| enc.finish().map(|_| ()))
        }
        Kind::Deflate => {
            let mut enc = DeflateEncoder::new(&mut out, Compression::default());
            enc.write_all(input).and_then(|_| enc.finish().map(|_| ()))
        }
        Kind::Zlib => {
            let mut enc = ZlibEncoder::new(&mut out, Compression::default());
            enc.write_all(input).and_then(|_| enc.finish().map(|_| ()))
        }
    };
    result.map_err(|_| kind.encode_fail().to_string())?;
    Ok(out)
}

fn decode(input: &[u8], kind: Kind) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    let result = match kind {
        Kind::Gzip => GzDecoder::new(input)
            .take(MAX_OUT as u64 + 1)
            .read_to_end(&mut out),
        Kind::Deflate => DeflateDecoder::new(input)
            .take(MAX_OUT as u64 + 1)
            .read_to_end(&mut out),
        Kind::Zlib => ZlibDecoder::new(input)
            .take(MAX_OUT as u64 + 1)
            .read_to_end(&mut out),
    };
    result.map_err(|_| kind.decode_fail().to_string())?;
    if out.len() > MAX_OUT {
        return Err("decompressed data too large".to_string());
    }
    Ok(out)
}
