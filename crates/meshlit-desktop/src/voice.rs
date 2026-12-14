// SPDX-License-Identifier: Apache-2.0
use serde::{Deserialize, Serialize};
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Voice {
    #[default]
    Warm,
    Playful,
    Wise,
    Robot,
}
impl Voice {
    pub const ALL: [Self; 4] = [Self::Warm, Self::Playful, Self::Wise, Self::Robot];
    pub fn name(self) -> &'static str {
        match self {
            Self::Warm => "Warm",
            Self::Playful => "Playful",
            Self::Wise => "Wise",
            Self::Robot => "Robot",
        }
    }
    pub fn sample(self) -> &'static str {
        match self {
            Self::Warm => "Come closer. Tell me about your day.",
            Self::Playful => "Hello, trouble. What shall we try next?",
            Self::Wise => "Take a breath. We can work through this together.",
            Self::Robot => "Systems ready. Companion voice interface online.",
        }
    }
}
#[cfg(target_os = "macos")]
static SPEAKER: std::sync::Mutex<Option<std::process::Child>> = std::sync::Mutex::new(None);
pub fn stop() {
    #[cfg(target_os = "macos")]
    if let Some(mut child) = SPEAKER.lock().unwrap().take() {
        let _ = child.kill();
        let _ = child.wait();
    }
    #[cfg(target_os = "android")]
    unsafe {
        mesh_voice_stop(0);
    }
}
pub fn speak(style: Voice, text: &str) -> Result<(), String> {
    let text: String = text.chars().take(1800).collect();
    #[cfg(target_os = "macos")]
    {
        use std::{
            io::Write,
            process::{Command, Stdio},
        };
        stop();
        let (voice, rate) = match style {
            Voice::Warm => ("Samantha", "160"),
            Voice::Playful => ("Karen", "184"),
            Voice::Wise => ("Daniel", "146"),
            Voice::Robot => ("Fred", "165"),
        };
        let mut child = Command::new("/usr/bin/say")
            .args(["-v", voice, "-r", rate, "-f", "-"])
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| e.to_string())?;
        child
            .stdin
            .take()
            .unwrap()
            .write_all(text.as_bytes())
            .map_err(|e| e.to_string())?;
        *SPEAKER.lock().unwrap() = Some(child);
        Ok(())
    }
    #[cfg(target_os = "android")]
    {
        let (pitch, rate) = match style {
            Voice::Warm => (0.96, 0.92),
            Voice::Playful => (1.18, 1.08),
            Voice::Wise => (0.81, 0.83),
            Voice::Robot => (0.69, 1.07),
        };
        let bytes: Vec<u16> = text.encode_utf16().collect();
        match unsafe {mesh_voice_play(bytes.as_ptr(),bytes.len() as i32,pitch,rate)}{
            0=>Ok(()),1=>Err("Speech engine is starting. Tap Replay when ready, or select an installed offline Android voice.".into()),_=>Err("Choose an installed offline text-to-speech voice in Android settings.".into())}
    }
    #[cfg(not(any(target_os = "macos", target_os = "android")))]
    {
        let _ = (text, style);
        Err("Spoken replies are available on macOS and Android.".into())
    }
}
#[cfg(target_os = "android")]
extern "C" {
    pub fn mesh_voice_init(vm: *mut std::ffi::c_void, activity: *mut std::ffi::c_void);
    pub fn mesh_voice_stop(shutdown: i32);
    fn mesh_voice_play(text: *const u16, len: i32, pitch: f32, rate: f32) -> i32;
}
