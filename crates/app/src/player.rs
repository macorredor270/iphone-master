//! GStreamer pipelines for the live HEVC stream: GPU playback inside QML, and MP4 recording.

use std::ffi::c_void;
use std::path::{Path, PathBuf};

use gstreamer as gst;
use gstreamer::prelude::*;
use gstreamer_app::AppSrc;

const HEVC_CAPS: &str = "video/x-h265,stream-format=byte-stream,alignment=au";

fn text(e: impl std::fmt::Display) -> String {
    e.to_string()
}

/// Must run before the QML engine loads: creating the sink registers `GstGLQt6VideoItem`.
pub fn init() -> Result<(), String> {
    gst::init().map_err(text)?;
    gst::ElementFactory::make("qml6glsink")
        .build()
        .map_err(|_| "Falta el plugin de GStreamer qml6 (paquete gst-plugin-qml6)".to_string())?;
    Ok(())
}

struct Pipeline {
    pipeline: gst::Pipeline,
    source: AppSrc,
}

impl Pipeline {
    fn new(tail: &str) -> Result<Self, String> {
        let pipeline = gst::parse::launch(&format!(
            "appsrc name=source is-live=true do-timestamp=true format=time caps=\"{HEVC_CAPS}\" ! {tail}"
        ))
        .map_err(text)?
        .downcast::<gst::Pipeline>()
        .map_err(|_| "Pipeline de GStreamer inválido".to_string())?;
        let source = pipeline
            .by_name("source")
            .and_then(|e| e.downcast::<AppSrc>().ok())
            .ok_or("Pipeline de GStreamer sin origen")?;
        Ok(Self { pipeline, source })
    }

    fn push(&self, frame: &[u8]) -> Result<(), String> {
        self.source
            .push_buffer(gst::Buffer::from_slice(frame.to_vec()))
            .map_err(text)?;
        self.error()
    }

    fn error(&self) -> Result<(), String> {
        let message = self
            .pipeline
            .bus()
            .and_then(|bus| bus.pop_filtered(&[gst::MessageType::Error]));
        match message.as_ref().map(|m| m.view()) {
            Some(gst::MessageView::Error(e)) => Err(format!("Vídeo: {}", e.error())),
            _ => Ok(()),
        }
    }
}

impl Drop for Pipeline {
    fn drop(&mut self) {
        let _ = self.pipeline.set_state(gst::State::Null);
    }
}

pub struct Player {
    inner: Pipeline,
    sink: gst::Element,
}

impl Player {
    /// # Safety
    /// `item` must point to a live `GstGLQt6VideoItem`, and this must run on the Qt GUI thread.
    pub unsafe fn new(item: *mut c_void) -> Result<Self, String> {
        // Without a display delay NVDEC hands over each frame at once, not one frame late.
        let decoder = if gst::ElementFactory::find("nvh265dec").is_some() {
            "nvh265dec max-display-delay=0"
        } else {
            "decodebin"
        };
        let inner = Pipeline::new(&format!(
            "h265parse ! {decoder} ! glupload ! glcolorconvert ! qml6glsink name=sink sync=false"
        ))?;
        let sink = inner
            .pipeline
            .by_name("sink")
            .ok_or("Pipeline de GStreamer sin salida")?;
        sink.set_property("widget", item);
        inner
            .pipeline
            .set_state(gst::State::Playing)
            .map_err(text)?;
        Ok(Self { inner, sink })
    }

    /// Size of the decoded picture, once the first frame arrived.
    pub fn size(&self) -> Option<(i32, i32)> {
        let caps = self.sink.static_pad("sink")?.current_caps()?;
        let caps = caps.structure(0)?;
        Some((caps.get("width").ok()?, caps.get("height").ok()?))
    }

    pub fn push(&self, frame: &[u8]) -> Result<(), String> {
        self.inner.push(frame)
    }
}

/// Stores the phone's own HEVC in an MP4, without re-encoding.
pub struct Recorder {
    inner: Pipeline,
    path: PathBuf,
}

impl Recorder {
    pub fn start(path: &Path) -> Result<Self, String> {
        let inner = Pipeline::new("h265parse ! mp4mux ! filesink name=file")?;
        inner
            .pipeline
            .by_name("file")
            .ok_or("Pipeline de GStreamer sin archivo")?
            .set_property("location", path.to_string_lossy().as_ref());
        inner
            .pipeline
            .set_state(gst::State::Playing)
            .map_err(text)?;
        Ok(Self {
            inner,
            path: path.to_owned(),
        })
    }

    pub fn push(&self, frame: &[u8]) -> Result<(), String> {
        self.inner.push(frame)
    }

    /// Blocks until the MP4 index is written.
    pub fn finish(self) -> Result<PathBuf, String> {
        self.inner.source.end_of_stream().map_err(text)?;
        let bus = self.inner.pipeline.bus().ok_or("Pipeline sin bus")?;
        let message = bus.timed_pop_filtered(
            gst::ClockTime::from_seconds(10),
            &[gst::MessageType::Eos, gst::MessageType::Error],
        );
        match message.as_ref().map(|m| m.view()) {
            Some(gst::MessageView::Eos(_)) => Ok(self.path),
            Some(gst::MessageView::Error(e)) => Err(format!("Grabación: {}", e.error())),
            _ => Err("La grabación no terminó de escribirse".into()),
        }
    }
}

/// True if the access unit holds an IRAP picture (NAL types 16-23), where a decoder can start.
pub fn is_keyframe(frame: &[u8]) -> bool {
    frame
        .windows(4)
        .any(|w| w[..3] == [0, 0, 1] && (16..=23).contains(&((w[3] >> 1) & 0x3f)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_keyframes_by_nal_type() {
        assert!(is_keyframe(&[0, 0, 0, 1, 0x40, 1, 0, 0, 0, 1, 19 << 1, 1]));
        assert!(!is_keyframe(&[0, 0, 0, 1, 1 << 1, 1, 0x80]));
    }
}
