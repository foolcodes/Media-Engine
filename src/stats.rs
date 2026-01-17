pub struct StreamStats {
    last_seq: Option<u32>,
    received: u64,
    arrival_ms: u64,
    jitter_ms: f64,
    last_arrival_ms: Option<u64>,
    lost: u64,
}

impl StreamStats {
    pub fn new() -> Self {
        Self {
            last_seq: None,
            received: 0,
            arrival_ms: 0,
            jitter_ms: 0.0,
            lost: 0,
            last_arrival_ms: None,
        }
    }

    pub fn on_packet(&mut self, seq: u32, arrival_ms: u64, timestamp_ms: u64) {
        self.received += 1;

        if let Some(last) = self.last_seq {
            if seq > last + 1 {
                self.lost += 1;
            }
        }

        if let Some(prev_transit) = self.last_arrival_ms {
            let transmit_time = arrival_ms as i64 - timestamp_ms as i64;
            let prev_transmit_time = prev_transit as i64 - transmit_time as i64;

            let difference = (transmit_time - prev_transmit_time).abs() as f64;
            self.jitter_ms = (difference - self.jitter_ms) / 16.0; // this is how rtp formulates jitter.
        }

        self.last_arrival_ms = Some(arrival_ms);
        self.last_seq = Some(seq);
    }

    pub fn loss_rate(&self) -> f64 {
        let total = self.received + self.lost;
        if total == 0 {
            0.0
        } else {
            self.lost as f64 / total as f64
        }
    }
}
