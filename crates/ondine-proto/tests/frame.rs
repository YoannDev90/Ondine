use ondine_proto::{decode_frame, encode_frame, Frame, FRAME_LEN, MAGIC};

fn sample() -> Frame {
    Frame {
        time: 12.5,
        values: [0.1, -0.2, 3.0, 0.4, 0.5, 0.6],
    }
}

#[test]
fn encodes_forty_byte_frame() {
    let mut buffer = Vec::new();
    encode_frame(&sample(), &mut buffer);

    assert_eq!(buffer.len(), FRAME_LEN);
    assert_eq!(buffer.len(), 40);
    assert_eq!(&buffer[0..4], b"ONDI");
    assert_eq!(
        u32::from_le_bytes(buffer[0..4].try_into().unwrap()),
        MAGIC
    );
    assert_eq!(u16::from_le_bytes(buffer[4..6].try_into().unwrap()), 1);
    assert_eq!(u16::from_le_bytes(buffer[6..8].try_into().unwrap()), 6);
    assert!((f64::from_le_bytes(buffer[8..16].try_into().unwrap()) - 12.5).abs() < 1e-12);
}

#[test]
fn round_trips_through_decode() {
    let original = sample();
    let mut buffer = Vec::new();
    encode_frame(&original, &mut buffer);

    let decoded = decode_frame(&buffer).expect("decodes");
    assert!((decoded.time - original.time).abs() < 1e-12);
    for (actual, expected) in decoded.values.iter().zip(original.values.iter()) {
        assert!((actual - expected).abs() < 1e-6);
    }
}

#[test]
fn rejects_wrong_magic() {
    let mut buffer = Vec::new();
    encode_frame(&sample(), &mut buffer);
    buffer[0] = b'X';
    assert!(decode_frame(&buffer).is_none());
}

#[test]
fn rejects_short_buffer() {
    let mut buffer = Vec::new();
    encode_frame(&sample(), &mut buffer);
    buffer.truncate(FRAME_LEN - 1);
    assert!(decode_frame(&buffer).is_none());
}

#[test]
fn rejects_wrong_schema() {
    let mut buffer = Vec::new();
    encode_frame(&sample(), &mut buffer);
    buffer[4..6].copy_from_slice(&9u16.to_le_bytes());
    assert!(decode_frame(&buffer).is_none());
}
