use crate::feedback::FeedbackPakcet;

pub struct AdaptationController {
    pub target_bitrate: u32,
    pub fec_ratio: f32,
}

impl AdaptationController {
    pub fn new() -> Self {
        Self {
            target_bitrate: 3000000,
            fec_ratio: 0.0,
        }
    }

    pub fn on_feeback(&mut self, feedback: &FeedbackPakcet) {
        if feedback.loss_rate > 0.05 {
            self.target_bitrate = (self.target_bitrate as f32 * 0.8) as u32;
            self.fec_ratio = 0.2;
        } else if feedback.loss_rate < 0.01 {
            self.target_bitrate = (self.target_bitrate as f32 * 1.05) as u32;
            self.fec_ratio = 0.05;
        }
        if feedback.jitter_ms > 20000.0 {
            self.fec_ratio += 0.05;
        }
    }
}
