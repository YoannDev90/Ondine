use ondine_proto::{
    decode_frame, dequantise, encode_frame, needed_len, quantise, Field, Frame, BASE_LEN,
    FRAME_LEN, FROND_RANGE, MAGIC, SCHEMA, WATER_RANGE,
};

fn sample() -> Frame {
    Frame {
        time: 12.5,
        values: [0.1, -0.2, 3.0, 0.4, 0.5, 0.6],
        extras: [0.25, 0.5, 0.75, 1.0, 0.5],
        ..Frame::default()
    }
}

fn with_fields() -> Frame {
    let mut frame = sample();
    frame.fronds = Some(Field::new(4, 2, (0..4 * 2 * 4).map(|i| i as u8).collect()));
    frame.water = Some(Field::new(3, 3, vec![128; 3 * 3 * 4]));
    frame
}

#[test]
fn encodes_a_sixty_eight_byte_frame() {
    let mut buffer = Vec::new();
    encode_frame(&sample(), &mut buffer);

    assert_eq!(buffer.len(), FRAME_LEN);
    assert_eq!(buffer.len(), 68);
    assert_eq!(&buffer[0..4], b"ONDI");
    assert_eq!(u32::from_le_bytes(buffer[0..4].try_into().unwrap()), MAGIC);
    assert_eq!(u16::from_le_bytes(buffer[4..6].try_into().unwrap()), SCHEMA);
    assert_eq!(u16::from_le_bytes(buffer[4..6].try_into().unwrap()), 4);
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
    for (actual, expected) in decoded.extras.iter().zip(original.extras.iter()) {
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

#[test]
fn a_schema_one_frame_is_refused() {
    let mut buffer = Vec::new();
    encode_frame(&sample(), &mut buffer);
    buffer[4..6].copy_from_slice(&1u16.to_le_bytes());
    assert!(decode_frame(&buffer).is_none(), "the wire changed shape");
}

#[test]
fn the_extras_survive_the_round_trip() {
    let frame = sample();
    let mut buffer = Vec::new();
    encode_frame(&frame, &mut buffer);
    let decoded = decode_frame(&buffer).expect("decodes");
    assert!((decoded.extras[ondine_proto::EXTRA_MOON_PHASE] - 0.25).abs() < 1e-6);
    assert!((decoded.extras[ondine_proto::EXTRA_MOON_HEIGHT] - 0.5).abs() < 1e-6);
    assert!((decoded.extras[ondine_proto::EXTRA_PALETTE] - 0.5).abs() < 1e-6);
}

#[test]
fn channels_only_frames_leave_the_sky_at_zero() {
    let frame = Frame::of_channels(1.0, [0.0; 6]);
    assert_eq!(frame.extras, [0.0; 5]);
}

#[test]
fn a_frame_carries_the_shape_of_what_it_simulates() {
    let frame = with_fields();
    let mut buffer = Vec::new();
    encode_frame(&frame, &mut buffer);

    assert_eq!(buffer.len(), frame.wire_len());
    assert_eq!(buffer.len(), BASE_LEN + 4 * 2 * 4 + 3 * 3 * 4);
    assert_eq!(needed_len(&buffer), Some(buffer.len()));
    // Nodes, stems, columns, rows, right after the values.
    let shape = 16 + (6 + 5) * 4;
    assert_eq!(
        u16::from_le_bytes(buffer[shape..shape + 2].try_into().unwrap()),
        4
    );
    assert_eq!(
        u16::from_le_bytes(buffer[shape + 6..shape + 8].try_into().unwrap()),
        3
    );
}

#[test]
fn the_fields_survive_the_round_trip() {
    let decoded = decode_frame(&{
        let mut buffer = Vec::new();
        encode_frame(&with_fields(), &mut buffer);
        buffer
    })
    .expect("decodes");
    let fronds = decoded.fronds.expect("fronds");
    assert_eq!((fronds.width, fronds.height), (4, 2));
    assert_eq!(fronds.rgba.len(), 4 * 2 * 4);
    let water = decoded.water.expect("water");
    assert_eq!((water.width, water.height), (3, 3));
    assert!(water.rgba.iter().all(|byte| *byte == 128));
}

#[test]
fn a_scene_that_simulates_nothing_sends_no_texels() {
    let frame = sample();
    assert_eq!(frame.wire_len(), BASE_LEN);
    let mut buffer = Vec::new();
    encode_frame(&frame, &mut buffer);
    let decoded = decode_frame(&buffer).expect("decodes");
    assert!(decoded.fronds.is_none());
    assert!(decoded.water.is_none());
}

#[test]
fn a_partial_field_is_not_a_frame_yet() {
    let mut buffer = Vec::new();
    encode_frame(&with_fields(), &mut buffer);
    // The header is enough to know the shape, so the length is known before the
    // texels are: that is what lets a reader wait instead of guessing.
    assert_eq!(needed_len(&buffer[..BASE_LEN]), Some(buffer.len()));
    assert_eq!(needed_len(&buffer[..BASE_LEN - 1]), None);
    assert!(decode_frame(&buffer[..buffer.len() - 1]).is_none());
}

#[test]
fn a_byte_stands_for_a_known_step_of_travel() {
    assert_eq!(quantise(0.0, FROND_RANGE), 128);
    assert_eq!(quantise(FROND_RANGE, FROND_RANGE), 255);
    assert_eq!(quantise(-FROND_RANGE, FROND_RANGE), 1);
    // Beyond the range is pinned, not wrapped: a gale must not fold a stem back.
    assert_eq!(quantise(10.0, FROND_RANGE), 255);
    assert_eq!(quantise(-10.0, FROND_RANGE), 1);
    // The step is what the scene language and the daemon both have to agree on.
    let step = dequantise(129, WATER_RANGE) - dequantise(128, WATER_RANGE);
    assert!(step.abs() < WATER_RANGE / 100.0, "a cell steps by {step}");
}
