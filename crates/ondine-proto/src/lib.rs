//! Wire format shared by the daemon and the Plasma bridge.
//!
//! A frame is little-endian: magic, schema, channel count, monotonic time as
//! `f64`, one `f32` per channel, then the extras, then the shape of the two
//! simulated fields, then their texels.
//!
//! The six channels are what the rules computed. The extras are the sky the
//! rules did not have to touch: a scene can bake a value into its shader or
//! take it live from here, without spending a channel on it. The fields are
//! what the solver produced this tick — a bed of stems and a water surface —
//! and they are empty for the great majority of scenes, which pay eight bytes
//! of shape and nothing else.

pub mod png;

pub const MAGIC: u32 = 0x4944_4e4f; // "ONDI" once written little-endian
pub const SCHEMA: u16 = 4;
pub const CHANNELS: usize = 6;
pub const EXTRAS: usize = 5;

/// Magic, schema, channel count and time.
pub const HEADER_LEN: usize = 16;
/// The six channels and the five extras.
pub const VALUES_LEN: usize = (CHANNELS + EXTRAS) * 4;
/// Four `u16` describing the two fields: nodes, stems, columns, rows.
pub const SHAPE_LEN: usize = 8;
/// A frame with no field: what every scene that simulates nothing sends.
pub const BASE_LEN: usize = HEADER_LEN + VALUES_LEN + SHAPE_LEN;
/// The smallest a frame can be.
pub const FRAME_LEN: usize = BASE_LEN;

/// Where each extra sits in `Frame::extras`.
pub const EXTRA_MOON_PHASE: usize = 0;
pub const EXTRA_MOON_HEIGHT: usize = 1;
pub const EXTRA_SUN_HEIGHT: usize = 2;
pub const EXTRA_CLOUD: usize = 3;
/// Where the palette sits, `0.5` when the scene does not follow a value.
pub const EXTRA_PALETTE: usize = 4;

/// How far a stem node may travel from its rest pose, in frame heights. A byte
/// holds `[-range, range]`, so a step is `range / 127`: under two pixels on a
/// 1080p screen, which is why a stem never shows a stair.
pub const FROND_RANGE: f64 = 0.25;
/// How far the water may stand above or below its level, in frame heights.
/// Tighter than the stems because a ripple is what carries the slope the
/// shader lights, and a coarse step there would read as banding.
pub const WATER_RANGE: f64 = 0.05;

/// One solved field: `width * height` RGBA texels, row-major.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Field {
    pub width: u16,
    pub height: u16,
    pub rgba: Vec<u8>,
}

impl Field {
    pub fn new(width: u16, height: u16, rgba: Vec<u8>) -> Self {
        debug_assert_eq!(rgba.len(), width as usize * height as usize * 4);
        Self {
            width,
            height,
            rgba,
        }
    }

    /// A field of the given shape whose texels are all zero: a resting surface.
    pub fn resting(width: u16, height: u16) -> Self {
        Self::new(width, height, vec![0; width as usize * height as usize * 4])
    }

    pub fn cells(&self) -> usize {
        self.width as usize * self.height as usize
    }

    pub fn len(&self) -> usize {
        self.rgba.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rgba.is_empty()
    }
}

/// A value in `[-range, range]` as one byte, with 128 standing for zero.
pub fn quantise(value: f64, range: f64) -> u8 {
    let t = (value / range).clamp(-1.0, 1.0);
    (t * 127.0 + 128.0).round().clamp(0.0, 255.0) as u8
}

/// The byte back as a value, for tests and for anyone reading the wire by hand.
/// The shader does the same arithmetic in floating point.
pub fn dequantise(byte: u8, range: f64) -> f64 {
    (byte as f64 - 128.0) / 127.0 * range
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Frame {
    pub time: f64,
    pub values: [f32; CHANNELS],
    pub extras: [f32; EXTRAS],
    /// One texel per node of the bed, one row per stem: `(dx, dy, speed, width)`.
    pub fronds: Option<Field>,
    /// One texel per cell of the water grid: `(height, slope, 0, 1)`.
    pub water: Option<Field>,
}

impl Frame {
    /// A frame whose extras and fields say nothing, for callers that only have
    /// channels.
    pub fn of_channels(time: f64, values: [f32; CHANNELS]) -> Self {
        Self {
            time,
            values,
            extras: [0.0; EXTRAS],
            fronds: None,
            water: None,
        }
    }

    /// How many bytes this frame takes on the wire.
    pub fn wire_len(&self) -> usize {
        BASE_LEN
            + self.fronds.as_ref().map_or(0, Field::len)
            + self.water.as_ref().map_or(0, Field::len)
    }
}

/// The shapes as they sit on the wire, in order: nodes, stems, columns, rows.
fn shapes(frame: &Frame) -> [u16; 4] {
    let fronds = frame.fronds.as_ref();
    let water = frame.water.as_ref();
    [
        fronds.map_or(0, |field| field.width),
        fronds.map_or(0, |field| field.height),
        water.map_or(0, |field| field.width),
        water.map_or(0, |field| field.height),
    ]
}

pub fn encode_frame(frame: &Frame, out: &mut Vec<u8>) {
    out.extend_from_slice(&MAGIC.to_le_bytes());
    out.extend_from_slice(&SCHEMA.to_le_bytes());
    out.extend_from_slice(&(CHANNELS as u16).to_le_bytes());
    out.extend_from_slice(&frame.time.to_le_bytes());
    for value in frame.values.iter().chain(frame.extras.iter()) {
        out.extend_from_slice(&value.to_le_bytes());
    }
    for shape in shapes(frame) {
        out.extend_from_slice(&shape.to_le_bytes());
    }
    for field in [&frame.fronds, &frame.water].into_iter().flatten() {
        out.extend_from_slice(&field.rgba);
    }
}

fn shape_at(bytes: &[u8]) -> Option<[u16; 4]> {
    let mut shape = [0u16; 4];
    for (index, slot) in shape.iter_mut().enumerate() {
        let start = HEADER_LEN + VALUES_LEN + index * 2;
        *slot = u16::from_le_bytes(bytes[start..start + 2].try_into().ok()?);
    }
    Some(shape)
}

/// How long the message at the front of `bytes` is, once its shape is readable.
///
/// `None` means "not yet": the header is still arriving, or it is not one of
/// ours. A reader keeps the bytes and asks again after the next read.
pub fn needed_len(bytes: &[u8]) -> Option<usize> {
    if bytes.len() < BASE_LEN {
        return None;
    }
    let magic = u32::from_le_bytes(bytes[0..4].try_into().ok()?);
    let schema = u16::from_le_bytes(bytes[4..6].try_into().ok()?);
    let channels = u16::from_le_bytes(bytes[6..8].try_into().ok()?);
    if magic != MAGIC || schema != SCHEMA || channels as usize != CHANNELS {
        return None;
    }
    let shape = shape_at(bytes)?;
    let texels =
        (shape[0] as usize * shape[1] as usize + shape[2] as usize * shape[3] as usize) * 4;
    Some(BASE_LEN + texels)
}

pub fn decode_frame(bytes: &[u8]) -> Option<Frame> {
    let needed = needed_len(bytes)?;
    if bytes.len() < needed {
        return None;
    }
    let time = f64::from_le_bytes(bytes[8..16].try_into().ok()?);
    let mut values = [0.0f32; CHANNELS];
    let mut extras = [0.0f32; EXTRAS];
    for (index, value) in values.iter_mut().enumerate() {
        let start = HEADER_LEN + index * 4;
        *value = f32::from_le_bytes(bytes[start..start + 4].try_into().ok()?);
    }
    for (index, value) in extras.iter_mut().enumerate() {
        let start = HEADER_LEN + (CHANNELS + index) * 4;
        *value = f32::from_le_bytes(bytes[start..start + 4].try_into().ok()?);
    }
    let shape = shape_at(bytes)?;
    let mut cursor = BASE_LEN;
    let mut take = |width: u16, height: u16| -> Option<Field> {
        if width == 0 || height == 0 {
            return None;
        }
        let len = width as usize * height as usize * 4;
        let field = Field::new(width, height, bytes[cursor..cursor + len].to_vec());
        cursor += len;
        Some(field)
    };
    let fronds = take(shape[0], shape[1]);
    let water = take(shape[2], shape[3]);
    Some(Frame {
        time,
        values,
        extras,
        fronds,
        water,
    })
}
