use crate::packet::{FLAG_FRAME_END, FLAG_FRAME_START, FLAG_KEYFRAME, VideoPacketHeader};

pub struct VideoPacket {
    pub header: VideoPacketHeader,
    pub payload: Vec<u8>,
}

pub struct Packetizer {
    stream_id: u32,
    sequence_no: u32,
    max_payload_size: usize,
}

impl Packetizer {
    pub fn new(stream_id: u32, max_payload_size: usize) -> Self {
        Self {
            stream_id,
            sequence_no: 0,
            max_payload_size,
        }
    }

    pub fn packetize(
        &mut self,
        frame_data: &[u8],
        frame_id: u32,
        timestamp_ms: u64,
        is_keyframe: bool,
    ) -> Vec<VideoPacket> {
        let mut packets = Vec::new();
        let mut offset = 0;
        let total_len = frame_data.len();

        while offset < total_len {
            let remaining = total_len - offset;
            let payload_len = remaining.min(self.max_payload_size);

            let mut flags = 0;
            if offset == 0 {
                flags |= FLAG_FRAME_START;
            }
            if offset + payload_len >= total_len {
                flags |= FLAG_FRAME_END;
            }
            if is_keyframe {
                flags |= FLAG_KEYFRAME;
            }

            let header = VideoPacketHeader {
                stream_id: self.stream_id,
                sequence_no: self.sequence_no,
                timestamp_ms,
                frame_id,
                flags,
                payload_len: payload_len as u16,
            };

            self.sequence_no += 1;
            let payload = frame_data[offset..offset + payload_len].to_vec();
            packets.push(VideoPacket { header, payload });
            offset += payload_len;
        }
        packets
    }
}
