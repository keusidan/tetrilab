use std::fs::File;
use std::io::BufReader;
use std::path::Path;

use rodio::{Decoder, OutputStream, OutputStreamHandle, Sink};

pub(super) struct AudioPlayer {
    _stream: OutputStream,
    handle: OutputStreamHandle,
}

impl AudioPlayer {
    pub(super) fn new() -> Option<Self> {
        OutputStream::try_default()
            .ok()
            .map(|(_stream, handle)| Self { _stream, handle })
    }

    pub(super) fn play(&self, pack_dir: &Path, event: &str, volume: f32) {
        if volume <= 0.0 {
            return;
        }
        let Some(path) = event_candidates(event)
            .iter()
            .map(|name| pack_dir.join(format!("{name}.wav")))
            .find(|path| path.is_file())
        else {
            return;
        };
        let Ok(file) = File::open(path) else {
            return;
        };
        let Ok(source) = Decoder::new_wav(BufReader::new(file)) else {
            return;
        };
        let Ok(sink) = Sink::try_new(&self.handle) else {
            return;
        };
        sink.set_volume(volume.clamp(0.0, 1.0));
        sink.append(source);
        sink.detach();
    }
}

fn event_candidates(event: &str) -> &'static [&'static str] {
    match event {
        "clearquad" => &["clearquad", "clearline"],
        "clearspin" => &["clearspin", "clearline"],
        "allclear" => &["allclear", "clearline"],
        "topout" => &["topout", "death", "failure"],
        "softdrop" => &["softdrop", "move"],
        "kick" => &["spin", "rotate"],
        "move" => &["move"],
        "rotate" => &["rotate"],
        "harddrop" => &["harddrop"],
        "hold" => &["hold"],
        "clearline" => &["clearline"],
        _ => &[],
    }
}
