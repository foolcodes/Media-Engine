use crate::{
    jitter_buffer::CompleteFrame,
    packet::{FLAG_FRAME_END, FLAG_FRAME_START, FLAG_KEYFRAME},
};

pub struct DecodedFrameInput {
    pub frame_id: u32,
    pub data: Vec<u8>,
    pub timestamp_ms: u64,
    pub is_keyframe: bool,
}

pub struct Depaketizer;

impl Depaketizer {
    pub fn depacketize(frame: CompleteFrame) -> Option<DecodedFrameInput> {
        let mut packets = frame.packets;
        packets.sort_by_key(|p| p.header.sequence_no);

        let has_start = packets.first()?.header.flags & FLAG_FRAME_START != 0;
        let has_end = packets.last()?.header.flags & FLAG_FRAME_END != 0;

        if !has_start || !has_end {
            return None;
        }

        let total_size: usize = packets.iter().map(|p| p.payload.len()).sum();
        let mut data = Vec::with_capacity(total_size);

        for packet in &packets {
            data.extend_from_slice(&packet.payload);
        }
        Some(DecodedFrameInput {
            timestamp_ms: frame.timestamp_ms,
            data,
            frame_id: frame.frame_id,
            is_keyframe: packets[0].header.flags & FLAG_KEYFRAME != 0,
        })
    }
}
