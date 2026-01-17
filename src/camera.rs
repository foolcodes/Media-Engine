use anyhow::Ok;
use nokhwa::{
    Camera,
    utils::{CameraIndex, RequestedFormat, RequestedFormatType},
};

pub struct CameraCapture {
    camera: Camera,
}

impl CameraCapture {
    pub fn new() -> anyhow::Result<Self> {
        let index = CameraIndex::Index(0);
        let format = RequestedFormat::new(AbsoluteHighestFrameRate);

        let mut camera = Camera::new(index, format)?;
        camera.open_stream()?;
        Ok(Self { camera })
    }

    pub fn next_frame(&mut self) -> anyhow::Result<Vec<u8>> {
        let frame = self.camera.frame()?;
        Ok(frame.buffer().to_vec())
    }
}
