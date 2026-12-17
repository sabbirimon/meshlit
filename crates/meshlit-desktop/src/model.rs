// SPDX-License-Identifier: Apache-2.0
use std::{
    io,
    net::TcpListener,
    path::PathBuf,
    process::{Child, Command, Stdio},
};

pub struct Model {
    pub file: PathBuf,
    pub port: u16,
    pub key: String,
    pub process: Child,
}

#[cfg(not(target_os = "android"))]
pub fn files() -> Option<(PathBuf, PathBuf)> {
    let executable = std::env::current_exe().ok()?;
    let dir = executable.parent()?;
    let paths = [dir.to_path_buf(), dir.parent()?.join("Resources")];
    for root in paths {
        let server = root.join(format!("llama-server{}", std::env::consts::EXE_SUFFIX));
        let model = root.join("qwen2.5-0.5b-instruct-q4_k_m.gguf");
        if server.is_file() && model.is_file() {
            return Some((server, model));
        }
    }
    None
}

impl Model {
    pub fn name(&self) -> String {
        self.file
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned()
    }

    pub fn start() -> io::Result<Self> {
        let (server, model) = files()
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "Bundled model missing"))?;
        Self::start_with_files(server, model)
    }

    pub fn start_with_files(server: PathBuf, model: PathBuf) -> io::Result<Self> {
        let listener = TcpListener::bind(("127.0.0.1", 0))?;
        let port = listener.local_addr()?.port();
        drop(listener);
        let threads = std::thread::available_parallelism().map_or(1, |n| n.get().min(4));
        let mut random = [0u8; 32];
        getrandom::fill(&mut random).map_err(|e| io::Error::other(e.to_string()))?;
        let key: String = random.iter().map(|n| format!("{n:02x}")).collect();
        let file = model.canonicalize()?;
        // Include working space for the context and the CPU server on desktop.
        // Keep the smaller Android model on its existing mobile startup path.
        #[cfg(not(target_os = "android"))]
        let _startup = meshlit_native::hyperl::memory::reserve(
            file.metadata()?.len().saturating_add(512 * 1024 * 1024),
        )?;
        let process = Command::new(server)
            .env("LLAMA_API_KEY", &key)
            .arg("--model")
            .arg(model)
            .args([
                "--host",
                "127.0.0.1",
                "--port",
                &port.to_string(),
                "--parallel",
                "1",
                "--threads",
                &threads.to_string(),
                "--ctx-size",
                if cfg!(target_os = "android") {
                    "2048"
                } else {
                    "4096"
                },
                "--n-gpu-layers",
                "0",
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?;
        Ok(Self {
            port,
            process,
            key,
            file,
        })
    }
}

impl Drop for Model {
    fn drop(&mut self) {
        let _ = self.process.kill();
        let _ = self.process.wait();
    }
}

#[cfg(target_os = "android")]
pub fn android_bin(name: &str) -> io::Result<PathBuf> {
    // NativeActivity loads our extracted library from the installer's executable directory.
    let maps = std::fs::read_to_string("/proc/self/maps")?;
    for line in maps.lines() {
        if let Some((_, path)) = line.split_once('/') {
            let path = PathBuf::from(format!("/{path}"));
            if path
                .file_name()
                .is_some_and(|p| p == "libmeshlit_desktop.so")
            {
                let exe = path.with_file_name(name);
                if exe.is_file() {
                    return Ok(exe);
                }
            }
        }
    }
    Err(io::Error::other(
        "Android native executable missing from installation",
    ))
}
#[cfg(target_os = "android")]
pub fn prepare_android(app: &android_activity::AndroidApp) -> io::Result<()> {
    use sha2::{Digest, Sha256};
    use std::io::{Read, Write};
    let dir = app
        .internal_data_path()
        .ok_or_else(|| io::Error::other("App storage unavailable"))?;
    let manifest: serde_json::Value = serde_json::from_str(include_str!(
        "../../../app/src/main/assets/models/bundled-model.json"
    ))?;
    let name = manifest["filename"].as_str().unwrap();
    let target = dir.join(name);
    let size = manifest["sizeBytes"].as_u64().unwrap();
    std::fs::create_dir_all(&dir)?;
    if target.metadata().map(|m| m.len()).ok() != Some(size) {
        let assets = app.asset_manager();
        let mut asset = assets
            .open(&std::ffi::CString::new(name).unwrap())
            .ok_or_else(|| io::Error::other("Starter model missing from APK"))?;
        let mut f = tempfile::NamedTempFile::new_in(&dir)?;
        let mut hash = Sha256::new();
        let mut buf = [0u8; 65536];
        loop {
            let n = asset.read(&mut buf)?;
            if n == 0 {
                break;
            }
            hash.update(&buf[..n]);
            f.write_all(&buf[..n])?;
        }
        if format!("{:x}", hash.finalize()) != manifest["sha256"].as_str().unwrap() {
            return Err(io::Error::other("Starter model failed verification"));
        }
        f.as_file().sync_all()?;
        f.persist(&target)?;
    }
    ANDROID_FILES
        .set((android_bin("libmeshlit_server.so")?, target))
        .ok();
    Ok(())
}
#[cfg(target_os = "android")]
static ANDROID_FILES: std::sync::OnceLock<(PathBuf, PathBuf)> = std::sync::OnceLock::new();

#[cfg(target_os = "android")]
pub fn files() -> Option<(PathBuf, PathBuf)> {
    ANDROID_FILES.get().cloned()
}
