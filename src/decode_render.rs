use std::collections::VecDeque;

use crate::{clock::Clock, depacketizer::DecodedFrameInput};

pub struct DecodedFrame {
    pub frame_id: u32,
    pub timestamp_ms: u64,
    pub pixels: Vec<u8>,
}

pub trait VideoRenderer {
    fn render(&mut self, frame: &DecodedFrame);
}

pub trait VideoDecoder {
    fn decode(&mut self, frame: &DecodedFrameInput) -> Option<DecodedFrame>;
}

pub struct DecodeRenderPipeline<D, R> {
    decoder: D,
    renderer: R,
    clock: Clock,
    max_late_ms: u64,
    render_queue: VecDeque<DecodedFrame>,
    playout_delay_ms: u64,
}

impl<D: VideoDecoder, R: VideoRenderer> DecodeRenderPipeline<D, R> {
    pub fn new(decoder: D, renderer: R, playout_delay_ms: u64, max_late_ms: u64) -> Self {
        Self {
            decoder,
            renderer,
            playout_delay_ms,
            max_late_ms,
            render_queue: VecDeque::new(),
            clock: Clock::new(),
        }
    }

    pub fn push_encoded(&mut self, frame: DecodedFrameInput) {
        if let Some(decoded) = self.decoder.decode(&frame) {
            self.render_queue.push_back(decoded);
        }
    }

    pub fn render_tick(&mut self) {
        let now_ms = self.clock.now_ms();

        while let Some(frame) = self.render_queue.front() {
            let render_time = frame.timestamp_ms + self.playout_delay_ms;

            if now_ms + self.max_late_ms < render_time {
                break;
            }
            let frame = self.render_queue.pop_front().unwrap();
            if now_ms > render_time + self.max_late_ms {
                continue;
            }
            self.renderer.render(&frame);
        }
    }
}
