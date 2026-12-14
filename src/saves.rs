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
    read_failed: bool,
    failed: Arc<AtomicBool>,
    #[cfg(not(target_arch = "wasm32"))]
    channel: Option<(mpsc::Sender<Save>, thread::JoinHandle<()>)>,
    #[cfg(target_arch = "wasm32")]
    directory: Option<PathBuf>,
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
fn load(mut read: impl FnMut() -> io::Result<Vec<u8>>) -> io::Result<Save> {
    let bytes = match read() {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Save::default()),
        Err(_) => {
            #[cfg(not(target_arch = "wasm32"))]
            thread::sleep(std::time::Duration::from_millis(50));
            read()?
        }
    };
    let save: Save = serde_json::from_slice(&bytes)?;
    if !save.valid() {
        return Err(io::ErrorKind::InvalidData.into());
    }
    Ok(save)
}
fn persist(folder: &Path, save: &Save) -> io::Result<()> {
    fs::create_dir_all(folder)?;
    let temp = folder.join("voyage.tmp");
    fs::write(&temp, serde_json::to_vec(save)?)?;
    fs::rename(temp, folder.join("voyage.json"))
}
impl Writer {
    pub fn open(check: bool) -> (Self, Save) {
        Self::open_in(directory(), check)
    }
    pub(crate) fn open_in(folder: PathBuf, check: bool) -> (Self, Save) {
        let loaded = if check {
            Ok(Save::default())
        } else if cfg!(target_arch = "wasm32") && env::var_os("WIND_SAVE_READ_FAILED").is_some() {
            Err(io::ErrorKind::PermissionDenied.into())
        } else {
            load(|| fs::read(folder.join("voyage.json")))
        };
        let read_failed = loaded.is_err();
        let writable = !check && !read_failed;
        let failed = Arc::new(AtomicBool::new(false));
        #[cfg(not(target_arch = "wasm32"))]
        let channel = writable.then(|| {
            let (sender, receiver) = mpsc::channel::<Save>();
            let status = failed.clone();
            let handle = thread::spawn(move || {
                use std::time::Duration;

                while let Ok(mut state) = receiver.recv() {
                    let mut delay = Duration::from_millis(100);
                    loop {
                        if let Some(latest) = receiver.try_iter().last() {
                            state = latest;
                        }
                        let failed = persist(&folder, &state).is_err();
                        status.store(failed, Ordering::Relaxed);
                        if !failed {
                            break;
                        }
                        match receiver.recv_timeout(delay) {
                            Ok(latest) => state = latest,
                            Err(mpsc::RecvTimeoutError::Timeout) => {
                                delay = (delay * 2).min(Duration::from_secs(2));
                            }
                            Err(mpsc::RecvTimeoutError::Disconnected) => {
                                status.store(persist(&folder, &state).is_err(), Ordering::Relaxed);
                                return;
                            }
                        }
                    }
                }
            });
            (sender, handle)
        });
        (
            Self {
                read_failed,
                failed,
                #[cfg(not(target_arch = "wasm32"))]
                channel,
                #[cfg(target_arch = "wasm32")]
                directory: writable.then_some(folder),
            },
            loaded.unwrap_or_default(),
        )
    }
    pub fn read_failed(&self) -> bool {
        self.read_failed
    }
    pub fn write(&self, save: &Save) {
        #[cfg(target_arch = "wasm32")]
        if let Some(folder) = &self.directory {
            self.failed
                .store(persist(folder, save).is_err(), Ordering::Relaxed);
        }
        #[cfg(not(target_arch = "wasm32"))]
        if let Some((sender, _)) = &self.channel {
            if sender.send(save.clone()).is_err() {
                self.failed.store(true, Ordering::Relaxed);
            }
        }
    }
    pub fn failed(&self) -> bool {
        self.failed.load(Ordering::Relaxed)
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

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn retries_a_read_error_before_starting_a_journey() {
        let progress = Save {
            begun: true,
            taught: true,
            order: vec![2, 1],
            safe: 6,
            ..Save::default()
        };
        let mut attempts = [
            Err(io::ErrorKind::Interrupted.into()),
            Ok(serde_json::to_vec(&progress).unwrap()),
        ]
        .into_iter();
        assert_eq!(load(|| attempts.next().unwrap()).unwrap(), progress);
        assert!(load(|| Err(io::ErrorKind::PermissionDenied.into())).is_err());
    }

    #[test]
    fn retries_a_failed_checkpoint_without_another_save_trigger() -> io::Result<()> {
        use std::time::{Duration, Instant};

        let folder = env::temp_dir().join(format!("windbell-retry-{}", std::process::id()));
        fs::create_dir(&folder)?;
        let blocker = folder.join("voyage.tmp");
        fs::create_dir(&blocker)?;
        let progress = Save {
            begun: true,
            taught: true,
            order: vec![1, 2],
            safe: 5,
            ..Save::default()
        };
        let (writer, _) = Writer::open_in(folder.clone(), false);
        writer.write(&progress);
        let deadline = Instant::now() + Duration::from_secs(4);
        while !writer.failed() {
            assert!(Instant::now() < deadline, "write failure was not reported");
            thread::sleep(Duration::from_millis(10));
        }
        fs::remove_dir(&blocker)?;
        let file = folder.join("voyage.json");
        while !file.is_file() || writer.failed() {
            assert!(Instant::now() < deadline, "checkpoint was not retried");
            thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(load(|| fs::read(&file))?, progress);
        drop(writer);
        fs::remove_file(file)?;
        fs::remove_dir(folder)
    }

    #[test]
    fn protects_invalid_voyages_and_allows_first_saves() -> io::Result<()> {
        let folder = env::temp_dir().join(format!("windbell-save-{}", std::process::id()));
        fs::create_dir(&folder)?;
        let file = folder.join("voyage.json");
        let journey = Save {
            begun: true,
            ..Save::default()
        };
        let invalid = Save {
            order: vec![1, 1],
            ..journey.clone()
        };
        for bytes in [b"{".to_vec(), serde_json::to_vec(&invalid)?] {
            fs::write(&file, &bytes)?;
            let (writer, _) = Writer::open_in(folder.clone(), false);
            assert!(writer.read_failed());
            writer.write(&journey);
            drop(writer);
            assert_eq!(fs::read(&file)?, bytes);
        }
        fs::remove_file(&file)?;
        let (writer, _) = Writer::open_in(folder.clone(), false);
        assert!(!writer.read_failed());
        writer.write(&journey);
        drop(writer);
        assert_eq!(load(|| fs::read(&file))?, journey);
        fs::remove_file(file)?;
        fs::remove_dir(folder)
    }
}
