#[derive(Debug, Clone)]
pub struct VideoPacketHeader {
    pub stream_id: u32,
    pub sequence_no: u32,
    pub timestamp_ms: u64,
    pub frame_id: u32,
    pub flags: u8,
    pub payload_len: u16,
}

impl VideoPacketHeader {
    pub const SIZE: u32 = 24;

    pub fn serialize(&self, buffer: &mut [u8]) {
        buffer[0..4].copy_from_slice(&self.stream_id.to_be_bytes());
        buffer[4..8].copy_from_slice(&self.sequence_no.to_be_bytes());
        buffer[8..16].copy_from_slice(&self.timestamp_ms.to_be_bytes());
        buffer[16..20].copy_from_slice(&self.frame_id.to_be_bytes());
        buffer[20] = self.flags;
        buffer[21] = 0;
        buffer[22..24].copy_from_slice(&self.payload_len.to_be_bytes());
    }

    pub fn deserialize(&self, buffer: &mut [u8]) -> Self {
        Self {
            stream_id: u32::from_be_bytes(buffer[0..4].try_into().unwrap()),
            sequence_no: u32::from_be_bytes(buffer[4..8].try_into().unwrap()),
            timestamp_ms: u64::from_be_bytes(buffer[8..16].try_into().unwrap()),
            frame_id: u32::from_be_bytes(buffer[16..20].try_into().unwrap()),
            flags: buffer[20],
            payload_len: u16::from_be_bytes(buffer[22..24].try_into().unwrap()),
        }
    }
}

pub const FLAG_KEYFRAME: u8 = 0b0000_0001;
pub const FLAG_FRAME_START: u8 = 0b0000_0010;
pub const FLAG_FRAME_END: u8 = 0b0000_0100;
