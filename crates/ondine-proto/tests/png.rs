//! The HTTP transport hands the solved fields over as PNG, so the encoder is
//! part of the wire contract: a decoder must get the exact texels back, alpha
//! included. The reader below is written independently of the encoder.

use ondine_proto::png::encode_rgba;

const SIGNATURE: &[u8] = b"\x89PNG\r\n\x1a\n";

fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = 0xffff_ffff_u32;
    for byte in bytes {
        crc ^= *byte as u32;
        for _ in 0..8 {
            crc = if crc & 1 == 1 {
                (crc >> 1) ^ 0xedb8_8320
            } else {
                crc >> 1
            };
        }
    }
    !crc
}

fn adler32(bytes: &[u8]) -> u32 {
    let (mut a, mut b) = (1_u32, 0_u32);
    for byte in bytes {
        a = (a + *byte as u32) % 65521;
        b = (b + a) % 65521;
    }
    (b << 16) | a
}

/// Every chunk with its CRC verified, so a corrupt length or type is caught.
fn chunks(png: &[u8]) -> Vec<(String, Vec<u8>)> {
    assert_eq!(&png[..8], SIGNATURE, "PNG signature");
    let mut out = Vec::new();
    let mut at = 8;
    while at < png.len() {
        let len = u32::from_be_bytes(png[at..at + 4].try_into().unwrap()) as usize;
        let kind = String::from_utf8(png[at + 4..at + 8].to_vec()).unwrap();
        let data = png[at + 8..at + 8 + len].to_vec();
        let crc = u32::from_be_bytes(png[at + 8 + len..at + 12 + len].try_into().unwrap());
        assert_eq!(crc, crc32(&png[at + 4..at + 8 + len]), "CRC of {kind}");
        out.push((kind, data));
        at += 12 + len;
    }
    out
}

/// Inflates a zlib stream made of stored blocks and checks its checksum.
fn inflate_stored(zlib: &[u8]) -> Vec<u8> {
    assert_eq!(zlib[0], 0x78, "zlib header");
    assert_eq!(
        (u16::from_be_bytes([zlib[0], zlib[1]]) % 31),
        0,
        "zlib header check bits"
    );
    let mut out = Vec::new();
    let mut at = 2;
    loop {
        let header = zlib[at];
        at += 1;
        assert_eq!(header & 0b110, 0, "stored blocks only");
        let len = u16::from_le_bytes([zlib[at], zlib[at + 1]]) as usize;
        let nlen = u16::from_le_bytes([zlib[at + 2], zlib[at + 3]]);
        assert_eq!(!(len as u16), nlen, "stored block length check");
        at += 4;
        out.extend_from_slice(&zlib[at..at + len]);
        at += len;
        if header & 1 == 1 {
            break;
        }
    }
    let checksum = u32::from_be_bytes(zlib[at..at + 4].try_into().unwrap());
    assert_eq!(checksum, adler32(&out), "zlib adler-32");
    assert_eq!(at + 4, zlib.len(), "nothing after the checksum");
    out
}

fn decode(png: &[u8]) -> (u16, u16, Vec<u8>) {
    let chunks = chunks(png);
    let kinds: Vec<&str> = chunks.iter().map(|(kind, _)| kind.as_str()).collect();
    assert_eq!(kinds.first(), Some(&"IHDR"));
    assert_eq!(kinds.last(), Some(&"IEND"));

    let (_, header) = &chunks[0];
    let width = u32::from_be_bytes(header[0..4].try_into().unwrap()) as u16;
    let height = u32::from_be_bytes(header[4..8].try_into().unwrap()) as u16;
    assert_eq!(header[8], 8, "eight bits per channel");
    assert_eq!(header[9], 6, "RGBA, colour type 6");
    assert_eq!(&header[10..13], &[0, 0, 0], "no interlace, plain deflate");

    let mut compressed = Vec::new();
    for (kind, data) in &chunks {
        if kind == "IDAT" {
            compressed.extend_from_slice(data);
        }
    }
    let raw = inflate_stored(&compressed);

    let stride = width as usize * 4;
    assert_eq!(raw.len(), (stride + 1) * height as usize);
    let mut texels = Vec::with_capacity(stride * height as usize);
    for row in raw.chunks(stride + 1) {
        assert_eq!(row[0], 0, "the encoder uses no row filter");
        texels.extend_from_slice(&row[1..]);
    }
    (width, height, texels)
}

#[test]
fn a_two_by_two_image_decodes_to_the_texels_it_was_given() {
    let texels: [u8; 16] = [
        255, 0, 0, 255, // red, opaque
        0, 255, 0, 128, // green, half live
        0, 0, 255, 255, // blue, opaque
        9, 9, 9, 0, // black, not live
    ];
    let (width, height, back) = decode(&encode_rgba(2, 2, &texels));
    assert_eq!((width, height), (2, 2));
    assert_eq!(back, texels);
}

#[test]
fn a_field_larger_than_one_stored_block_decodes_whole() {
    // 200x100 RGBA is 80 400 bytes of scanlines: more than one stored block.
    let width = 200_u16;
    let height = 100_u16;
    let texels: Vec<u8> = (0..width as usize * height as usize * 4)
        .map(|i| (i % 251) as u8)
        .collect();
    let (w, h, back) = decode(&encode_rgba(width, height, &texels));
    assert_eq!((w, h), (width, height));
    assert_eq!(back, texels);
}
