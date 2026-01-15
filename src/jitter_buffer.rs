use std::collections::BTreeMap;

use crate::{packet::FLAG_KEYFRAME, udp_receiver::ReceivedPacket};

pub struct CompleteFrame {
    pub frame_id: u32,
    pub timestamp_ms: u64,
    pub packets: Vec<ReceivedPacket>,
}

pub struct JitterBuffer {
    frames: BTreeMap<u32, FrameBuffer>,
    payload_delay_ms: u64,
    max_wait_ms: u64,
}

struct FrameBuffer {
    packets: Vec<ReceivedPacket>,
    first_arrival_ms: u64,
    last_arrival_ms: u64,
    is_keyframe: bool,
}

impl JitterBuffer {
    pub fn new(payload_delay_ms: u64, max_wait_ms: u64) -> Self {
        Self {
            frames: BTreeMap::new(),
            payload_delay_ms,
            max_wait_ms,
        }
    }

    pub fn push(&mut self, packet: ReceivedPacket) {
        let frame_id = packet.header.frame_id;

        let entry = self.frames.entry(frame_id).or_insert_with(|| FrameBuffer {
            packets: Vec::new(),
            first_arrival_ms: packet.arrival_time_ms,
            last_arrival_ms: packet.arrival_time_ms,
            is_keyframe: packet.header.flags & FLAG_KEYFRAME != 0,
        });

        entry.last_arrival_ms = packet.arrival_time_ms;
        entry.packets.push(packet);
    }

    pub fn pop_ready_frames(&mut self, now_ms: u64) -> Vec<CompleteFrame> {
        let mut ready = Vec::new();
        let mut to_remove = Vec::new();

        for (&frame_id, frame) in &self.frames {
            let target_playout = frame.packets[0].arrival_time_ms + self.payload_delay_ms;
            let waited_ms = now_ms - frame.first_arrival_ms;

            let has_end = frame
                .packets
                .iter()
                .any(|p| p.header.flags & FLAG_KEYFRAME != 0);

            if has_end && now_ms >= target_playout {
                ready.push(CompleteFrame {
                    frame_id,
                    timestamp_ms: frame.packets[0].arrival_time_ms,
                    packets: frame.packets.clone(),
                });
                to_remove.push(frame_id);
            } else if waited_ms > self.max_wait_ms {
                to_remove.push(frame_id);
            }
        }

        for id in to_remove {
            self.frames.remove(&id);
        }
        ready
    }
}
