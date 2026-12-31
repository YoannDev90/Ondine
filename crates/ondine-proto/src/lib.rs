//! Wire format shared by the daemon and the Plasma bridge.
//!
//! A frame is little-endian and fixed size: magic, schema, channel count,
//! monotonic time as `f64`, one `f32` per channel, then the extras.
//!
//! The six channels are what the rules computed. The extras are the sky the
//! rules did not have to touch: a scene can bake a value into its shader or
//! take it live from here, without spending a channel on it.

pub const MAGIC: u32 = 0x4944_4e4f; // "ONDI" once written little-endian
pub const SCHEMA: u16 = 2;
pub const CHANNELS: usize = 6;
pub const EXTRAS: usize = 4;
pub const HEADER_LEN: usize = 16;
pub const FRAME_LEN: usize = HEADER_LEN + (CHANNELS + EXTRAS) * 4;

/// Where each extra sits in `Frame::extras`.
pub const EXTRA_MOON_PHASE: usize = 0;
pub const EXTRA_MOON_HEIGHT: usize = 1;
pub const EXTRA_SUN_HEIGHT: usize = 2;
pub const EXTRA_CLOUD: usize = 3;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Frame {
    pub time: f64,
    pub values: [f32; CHANNELS],
    pub extras: [f32; EXTRAS],
}

impl Frame {
    /// A frame whose extras say nothing, for callers that only have channels.
    pub fn of_channels(time: f64, values: [f32; CHANNELS]) -> Self {
        Self {
            time,
            values,
            extras: [0.0; EXTRAS],
        }
    }
}

pub fn encode_frame(frame: &Frame, out: &mut Vec<u8>) {
    out.extend_from_slice(&MAGIC.to_le_bytes());
    out.extend_from_slice(&SCHEMA.to_le_bytes());
    out.extend_from_slice(&(CHANNELS as u16).to_le_bytes());
    out.extend_from_slice(&frame.time.to_le_bytes());
    for value in frame.values.iter().chain(frame.extras.iter()) {
        out.extend_from_slice(&value.to_le_bytes());
    }
}

pub fn decode_frame(bytes: &[u8]) -> Option<Frame> {
    if bytes.len() < FRAME_LEN {
        return None;
    }
    let magic = u32::from_le_bytes(bytes[0..4].try_into().ok()?);
    let schema = u16::from_le_bytes(bytes[4..6].try_into().ok()?);
    let channels = u16::from_le_bytes(bytes[6..8].try_into().ok()?);
    if magic != MAGIC || schema != SCHEMA || channels as usize != CHANNELS {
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
    Some(Frame {
        time,
        values,
        extras,
    })
}
