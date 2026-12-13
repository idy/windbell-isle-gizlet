use crate::game::Save;
use std::{
    env, fs, io,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
};
#[cfg(not(target_arch = "wasm32"))]
use std::{sync::mpsc, thread};

pub struct Writer {
    failed: Arc<AtomicBool>,
    #[cfg(not(target_arch = "wasm32"))]
    channel: Option<(mpsc::Sender<Save>, thread::JoinHandle<()>)>,
    #[cfg(target_arch = "wasm32")]
    directory: PathBuf,
}
fn directory() -> PathBuf {
    if let Some(path) = env::var_os("GIZLET_SAVE_DIR") {
        return path.into();
    }
    let mut path = PathBuf::from(env::var_os("HOME").unwrap_or_else(|| ".".into()));
    path.push(if cfg!(target_os = "macos") {
        "Library/Application Support/Windbell Isle"
    } else {
        ".local/share/windbell-isle"
    });
    path
}
fn persist(folder: &Path, save: &Save) -> io::Result<()> {
    fs::create_dir_all(folder)?;
    let temp = folder.join("voyage.tmp");
    fs::write(&temp, serde_json::to_vec(save)?)?;
    fs::rename(temp, folder.join("voyage.json"))
}
impl Writer {
    pub fn open(check: bool) -> (Self, Save) {
        let folder = directory();
        let save = if check {
            Save::default()
        } else {
            fs::read(folder.join("voyage.json"))
                .ok()
                .and_then(|text| serde_json::from_slice(&text).ok())
                .filter(Save::valid)
                .unwrap_or_default()
        };
        let failed = Arc::new(AtomicBool::new(false));
        #[cfg(not(target_arch = "wasm32"))]
        let channel = (!check).then(|| {
            let (sender, receiver) = mpsc::channel::<Save>();
            let status = failed.clone();
            let handle = thread::spawn(move || {
                for state in receiver {
                    status.store(persist(&folder, &state).is_err(), Ordering::Relaxed);
                }
            });
            (sender, handle)
        });
        (
            Self {
                failed,
                #[cfg(not(target_arch = "wasm32"))]
                channel,
                #[cfg(target_arch = "wasm32")]
                directory: folder,
            },
            save,
        )
    }
    pub fn write(&self, save: &Save) {
        #[cfg(target_arch = "wasm32")]
        self.failed
            .store(persist(&self.directory, save).is_err(), Ordering::Relaxed);
        #[cfg(not(target_arch = "wasm32"))]
        if let Some((sender, _)) = &self.channel {
            if sender.send(save.clone()).is_err() {
                self.failed.store(true, Ordering::Relaxed);
            }
        }
    }
    pub fn failed(&self) -> bool {
        self.failed.swap(false, Ordering::Relaxed)
    }
}
#[cfg(not(target_arch = "wasm32"))]
impl Drop for Writer {
    fn drop(&mut self) {
        if let Some((sender, handle)) = self.channel.take() {
            drop(sender);
            let _ = handle.join();
        }
    }
}
