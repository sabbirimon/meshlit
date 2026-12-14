// SPDX-License-Identifier: Apache-2.0
use std::sync::atomic::{AtomicBool, Ordering};
static PLAYING: AtomicBool = AtomicBool::new(false);

/// Drop overlapping cues so rapid routines do not pile up sounds or threads.
pub fn cue(playful: bool) {
    if PLAYING.swap(true, Ordering::AcqRel) {
        return;
    }
    if std::thread::Builder::new()
        .name("companion-cue".into())
        .spawn(move || {
            play(playful);
            PLAYING.store(false, Ordering::Release);
        })
        .is_err()
    {
        PLAYING.store(false, Ordering::Release);
    }
}

#[cfg(target_os = "macos")]
fn play(playful: bool) {
    let tone = if playful { "Pop" } else { "Tink" };
    let _ = std::process::Command::new("/usr/bin/afplay")
        .args(["-v", "0.22", &format!("/System/Library/Sounds/{tone}.aiff")])
        .status();
}
#[cfg(target_os = "windows")]
fn play(playful: bool) {
    #[link(name = "kernel32")]
    extern "system" {
        fn Beep(freq: u32, duration: u32) -> i32;
    }
    unsafe {
        Beep(if playful { 660 } else { 520 }, 90);
    }
}
#[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "android")))]
fn play(playful: bool) {
    let _ = std::process::Command::new("canberra-gtk-play")
        .args([
            "--id",
            if playful {
                "complete"
            } else {
                "button-pressed"
            },
        ])
        .status();
}

#[cfg(target_os = "android")]
fn play(playful: bool) {
    use std::{ffi::c_void, ptr};
    #[link(name = "aaudio")]
    extern "C" {
        fn AAudio_createStreamBuilder(b: *mut *mut c_void) -> i32;
        fn AAudioStreamBuilder_setFormat(b: *mut c_void, f: i32);
        fn AAudioStreamBuilder_setChannelCount(b: *mut c_void, n: i32);
        fn AAudioStreamBuilder_openStream(b: *mut c_void, s: *mut *mut c_void) -> i32;
        fn AAudioStreamBuilder_delete(b: *mut c_void) -> i32;
        fn AAudioStream_requestStart(s: *mut c_void) -> i32;
        fn AAudioStream_getSampleRate(s: *mut c_void) -> i32;
        fn AAudioStream_write(s: *mut c_void, buf: *const c_void, frames: i32, timeout: i64)
            -> i32;
        fn AAudioStream_close(s: *mut c_void) -> i32;
    }
    unsafe {
        let mut builder = ptr::null_mut();
        if AAudio_createStreamBuilder(&mut builder) != 0 {
            return;
        }
        AAudioStreamBuilder_setFormat(builder, 2); // AAUDIO_FORMAT_PCM_FLOAT
        AAudioStreamBuilder_setChannelCount(builder, 1);
        let mut stream = ptr::null_mut();
        let result = AAudioStreamBuilder_openStream(builder, &mut stream);
        AAudioStreamBuilder_delete(builder);
        if result != 0 {
            return;
        }
        let rate = AAudioStream_getSampleRate(stream);
        if (8000..=192000).contains(&rate) && AAudioStream_requestStart(stream) == 0 {
            let count = (rate / 8) as usize;
            let frequency = if playful { 660.0 } else { 520.0 };
            let samples: Vec<f32> = (0..count)
                .map(|i| {
                    let phase = i as f32 / count as f32;
                    0.1 * (std::f32::consts::PI * phase).sin()
                        * (std::f32::consts::TAU * frequency * i as f32 / rate as f32).sin()
                })
                .collect();
            AAudioStream_write(stream, samples.as_ptr().cast(), count as i32, 300_000_000);
            std::thread::sleep(std::time::Duration::from_millis(160));
        }
        AAudioStream_close(stream);
    }
}
