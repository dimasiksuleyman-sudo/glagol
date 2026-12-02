//! Optional offline Russian-to-English translation component.
mod worker;

use crate::stt::local::{catalog, download};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs::{self, File, Metadata, OpenOptions},
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    time::Duration,
};
use tokio::sync::Mutex;

use worker::Worker;

const MANIFEST: &str =
    include_str!("../../../docs/workstreams/dictation-translation/T6-artifacts.json");
pub(crate) const MODEL_ID: &str = "hy-mt3-1.8b-q4-k-m";
pub(crate) const EXECUTABLE: &str = "glagol-hy-mt3-worker.exe";
#[cfg(all(windows, target_arch = "x86_64"))]
const WORKER_SHA256: &str = "cc0860f0d1885b46ff602823ab2be80df88eac0b70ee8c9acdcd594d8f65695d";
const ACTIVE: &str = "hy-mt3-1.8b-q4-k-m";
const STAGING: &str = "hy-mt3-1.8b-q4-k-m.incoming";
const DOWNLOAD: &str = "hy-mt3-download";
const PACKAGE: catalog::Artifact = catalog::Artifact {
    file: "Glagol-Hy-MT3-1.8B-Q4-windows-x64.zip",
    url: "https://github.com/dimasiksuleyman-sudo/glagol/releases/download/v0.9.0/Glagol-Hy-MT3-1.8B-Q4-windows-x64.zip",
    bytes: 1_353_583_016,
    sha256: "6b2240bbaa1bc8699d0680973db43314a0ecdfe9c157b9637eff9583b11840a1",
};
const MAX_WORKER_BYTES: u64 = 64 * 1024 * 1024;
const START_TIMEOUT: Duration = Duration::from_secs(15);
const TRANSLATE_TIMEOUT: Duration = Duration::from_secs(30);

/// On-disk availability. A valid install does not imply that a worker is running.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Missing,
    Installing,
    Ready,
    Repair,
    Unavailable,
}

#[derive(Clone, Copy, Serialize)]
pub struct InstallProgress {
    pub copied: u64,
    pub total: u64,
}

pub fn download_bytes() -> u64 {
    PACKAGE.bytes
}

/// Stable errors for callers. No paths, requests, or replies cross this boundary.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("The translation worker is unavailable in this build.")]
    Unavailable,
    #[error("The translation component files could not be accessed.")]
    Files,
    #[error("The translation component failed verification.")]
    Integrity,
    #[error("The translation component installation was cancelled.")]
    Cancelled,
    #[error("The translation input is empty or too long.")]
    Input,
    #[error("The translation worker could not start or stopped unexpectedly.")]
    Worker,
    #[error("The translation worker timed out.")]
    Timeout,
    #[error("The translation worker could not return a complete translation.")]
    Inference,
}

#[derive(Deserialize)]
struct Manifest {
    payload: BTreeMap<String, Artifact>,
}

#[derive(Deserialize)]
struct Artifact {
    bytes: u64,
    sha256: String,
}

/// Owns one versioned component and serializes access to its model and process.
pub struct Translation {
    root: PathBuf,
    slot: Arc<Mutex<Option<Worker>>>,
    installing: Arc<AtomicBool>,
}

impl Translation {
    /// Resolves the component lazily. Normal application startup does no worker I/O.
    pub fn new(root: PathBuf) -> Self {
        Self {
            root,
            slot: Arc::default(),
            installing: Arc::default(),
        }
    }

    fn pin() -> Result<&'static str, Error> {
        #[cfg(all(windows, target_arch = "x86_64"))]
        if std::is_x86_feature_detected!("avx2") {
            return Ok(WORKER_SHA256);
        }
        Err(Error::Unavailable)
    }

    /// Checks whether an installed Hy-MT3 directory exists before upgrading preferences.
    pub(crate) fn has_installation(&self) -> Result<bool, Error> {
        Ok(directory_exists(&self.root)? && directory_exists(&self.root.join(ACTIVE))?)
    }

    /// Removes only the retired app-owned component. Retried on later startups.
    pub(crate) fn remove_retired_model(&self) -> Result<(), Error> {
        if directory_exists(&self.root)? {
            remove_directory(&self.root.join("opus-mt-ct2-4.9.1.incoming"))?;
            remove_directory(&self.root.join("opus-mt-ct2-4.9.1"))?;
        }
        Ok(())
    }

    /// Checks the installed files without loading the model.
    pub async fn status(&self) -> Status {
        let Ok(pin) = Self::pin() else {
            return Status::Unavailable;
        };
        let guard = match self.slot.clone().try_lock_owned() {
            Ok(guard) => guard,
            Err(_) if self.installing.load(Ordering::Acquire) => return Status::Installing,
            Err(_) => self.slot.clone().lock_owned().await,
        };
        let root = self.root.clone();
        tokio::task::spawn_blocking(move || {
            let _guard = guard;
            match directory_exists(&root) {
                Ok(false) => return Status::Missing,
                Err(_) => return Status::Repair,
                Ok(true) => {}
            }
            let active = root.join(ACTIVE);
            match fs::symlink_metadata(&active) {
                Err(err) if err.kind() == std::io::ErrorKind::NotFound => Status::Missing,
                Ok(_) if verify_bundle(&active, pin).is_ok() => Status::Ready,
                _ => Status::Repair,
            }
        })
        .await
        .unwrap_or(Status::Repair)
    }

    pub fn partial_bytes(&self) -> u64 {
        let directory = self.root.join(DOWNLOAD);
        if !matches!(directory_exists(&self.root), Ok(true))
            || !matches!(directory_exists(&directory), Ok(true))
        {
            return 0;
        }
        fs::symlink_metadata(directory.join(format!("{}.part", PACKAGE.file)))
            .ok()
            .filter(|meta| meta.is_file() && !is_link(meta))
            .map_or(0, |meta| meta.len().min(PACKAGE.bytes))
    }

    /// Downloads the pinned ZIP with the same resume and integrity checks as local STT.
    pub async fn download(
        &self,
        cancel: &AtomicBool,
        progress: impl Fn(u64),
    ) -> Result<PathBuf, String> {
        Self::pin().map_err(|error| error.to_string())?;
        let stage = self.root.join(DOWNLOAD);
        for folder in [&self.root, &stage] {
            if !directory_exists(folder).map_err(|error| error.to_string())? {
                fs::create_dir_all(folder).map_err(|_| Error::Files.to_string())?;
            }
        }
        let archive = stage.join(PACKAGE.file);
        let partial = stage.join(format!("{}.part", PACKAGE.file));
        for path in [&archive, &partial] {
            match fs::symlink_metadata(path) {
                Ok(meta) if meta.is_file() && !is_link(&meta) => {}
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                _ => return Err(Error::Files.to_string()),
            }
        }
        let client = reqwest::Client::builder()
            .connect_timeout(Duration::from_secs(15))
            .read_timeout(Duration::from_secs(30))
            .https_only(true)
            .user_agent("Glagol local-model downloader")
            .build()
            .map_err(|_| Error::Files.to_string())?;
        download::fetch(&client, &PACKAGE, &stage, cancel, progress).await?;
        Ok(archive)
    }

    pub async fn install_archive(
        &self,
        path: PathBuf,
        cancel: Arc<AtomicBool>,
        progress: impl FnMut(InstallProgress) + Send + 'static,
    ) -> Result<(), Error> {
        let pin = Self::pin()?;
        let mut guard = self.slot.clone().lock_owned().await;
        check_cancel(&cancel)?;
        if let Some(worker) = guard.take() {
            worker.shutdown().await;
        }
        let root = self.root.clone();
        self.installing.store(true, Ordering::Release);
        let installing = Installing(self.installing.clone());
        tokio::task::spawn_blocking(move || {
            let _guard = guard;
            let _installing = installing;
            install_from_zip(&root, &path, pin, &cancel, progress)?;
            let _ = remove_directory(&root.join(DOWNLOAD));
            Ok(())
        })
        .await
        .map_err(|_| Error::Files)?
    }

    /// Stops the process and removes this component's active files and interrupted downloads.
    pub async fn remove(&self) -> Result<(), Error> {
        let mut guard = self.slot.clone().lock_owned().await;
        if let Some(worker) = guard.take() {
            worker.shutdown().await;
        }
        let root = self.root.clone();
        tokio::task::spawn_blocking(move || {
            let _guard = guard;
            if !directory_exists(&root)? {
                return Ok(());
            }
            remove_directory(&root.join(STAGING))?;
            remove_directory(&root.join(DOWNLOAD))?;
            remove_directory(&root.join(ACTIVE))
        })
        .await
        .map_err(|_| Error::Files)?
    }

    /// Returns a complete translation from the warm worker or an error.
    pub async fn translate(&self, input: &str) -> Result<String, Error> {
        if input.trim().is_empty() || input.len() > worker::MAX_REQUEST {
            return Err(Error::Input);
        }
        let pin = Self::pin()?;
        let mut slot = self.slot.lock().await;
        // Keep the worker outside the slot while I/O is pending, so cancelling the
        // caller kills the process instead of leaving a stale response in the pipe.
        let mut worker = match slot.take() {
            Some(worker) => worker,
            None => {
                let root = self.root.join(ACTIVE);
                let store = self.root.clone();
                let checked = tokio::task::spawn_blocking(move || {
                    if !directory_exists(&store)? {
                        return Err(Error::Files);
                    }
                    verify_bundle(&store.join(ACTIVE), pin)
                })
                .await
                .map_err(|_| Error::Files)??;
                tokio::time::timeout(START_TIMEOUT, Worker::start(&root, checked))
                    .await
                    .map_err(|_| Error::Timeout)??
            }
        };
        match tokio::time::timeout(TRANSLATE_TIMEOUT, worker.translate(input)).await {
            Ok(Ok(text)) => {
                *slot = Some(worker);
                Ok(text)
            }
            Ok(Err(error)) => {
                worker.shutdown().await;
                Err(error)
            }
            Err(_) => {
                worker.shutdown().await;
                Err(Error::Timeout)
            }
        }
    }
}

struct Installing(Arc<AtomicBool>);

impl Drop for Installing {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

fn check_cancel(cancel: &AtomicBool) -> Result<(), Error> {
    if cancel.load(Ordering::Acquire) {
        return Err(Error::Cancelled);
    }
    Ok(())
}

fn manifest() -> Result<Manifest, Error> {
    serde_json::from_str(MANIFEST).map_err(|_| Error::Integrity)
}

fn install_from_zip(
    root: &Path,
    path: &Path,
    pin: &str,
    cancel: &AtomicBool,
    mut progress: impl FnMut(InstallProgress),
) -> Result<(), Error> {
    let bundle = manifest()?;
    let (file, _) = open_artifact(path, Some(PACKAGE.bytes))?;
    let mut archive = zip::ZipArchive::new(file).map_err(|_| Error::Integrity)?;
    if archive.len() != bundle.payload.len() + 1 {
        return Err(Error::Integrity);
    }
    let worker_bytes = archive
        .by_name(EXECUTABLE)
        .map_err(|_| Error::Integrity)?
        .size();
    if worker_bytes == 0 || worker_bytes > MAX_WORKER_BYTES {
        return Err(Error::Integrity);
    }
    let total = bundle.payload.values().map(|file| file.bytes).sum::<u64>() + worker_bytes;
    let mut copied = 0;
    let mut reported = 0;
    progress(InstallProgress { copied, total });
    let mut advance = |bytes| {
        copied += bytes;
        if copied - reported >= 4 * 1024 * 1024 {
            progress(InstallProgress { copied, total });
            reported = copied;
        }
    };
    if !directory_exists(root)? {
        fs::create_dir_all(root).map_err(|_| Error::Files)?;
    }
    let stage = root.join(STAGING);
    let active = root.join(ACTIVE);
    remove_directory(&stage)?;
    // Refuse junctions before writing or removing anything in an active location.
    let active_exists = directory_exists(&active)?;
    fs::create_dir(&stage).map_err(|_| Error::Files)?;
    let result = (|| {
        for (name, artifact) in bundle.payload {
            let entry = archive.by_name(&name).map_err(|_| Error::Integrity)?;
            if !entry.is_file() || entry.size() != artifact.bytes {
                return Err(Error::Integrity);
            }
            write_verified(
                entry,
                &stage.join(name),
                artifact.bytes,
                &artifact.sha256,
                cancel,
                &mut advance,
            )?;
        }
        let entry = archive.by_name(EXECUTABLE).map_err(|_| Error::Integrity)?;
        if !entry.is_file() {
            return Err(Error::Integrity);
        }
        write_verified(
            entry,
            &stage.join(EXECUTABLE),
            worker_bytes,
            pin,
            cancel,
            &mut advance,
        )?;
        check_cancel(cancel)?;
        if active_exists {
            if verify_bundle(&active, pin).is_ok() {
                return Ok(());
            }
            check_cancel(cancel)?;
            remove_directory(&active)?;
        }
        fs::rename(&stage, &active).map_err(|_| Error::Files)
    })();
    let cleanup = remove_directory(&stage);
    result.and(cleanup)?;
    progress(InstallProgress {
        copied: total,
        total,
    });
    Ok(())
}

fn directory_exists(path: &Path) -> Result<bool, Error> {
    match fs::symlink_metadata(path) {
        Ok(meta) if meta.is_dir() && !is_link(&meta) => Ok(true),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(false),
        _ => Err(Error::Files),
    }
}

fn is_link(meta: &Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        // FILE_ATTRIBUTE_REPARSE_POINT includes junctions.
        meta.file_attributes() & 0x400 != 0
    }
    #[cfg(not(windows))]
    {
        meta.file_type().is_symlink()
    }
}

fn remove_directory(path: &Path) -> Result<(), Error> {
    if directory_exists(path)? {
        fs::remove_dir_all(path).map_err(|_| Error::Files)?;
    }
    Ok(())
}

fn open_artifact(path: &Path, expected_bytes: Option<u64>) -> Result<(File, u64), Error> {
    let meta = fs::symlink_metadata(path).map_err(|_| Error::Files)?;
    if !meta.is_file() || is_link(&meta) {
        return Err(Error::Integrity);
    }
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        // Hold the verified executable against writes/deletion through process launch.
        options.share_mode(1);
    }
    let file = options.open(path).map_err(|_| Error::Files)?;
    let bytes = file.metadata().map_err(|_| Error::Files)?.len();
    if bytes == 0 || expected_bytes.map_or(bytes > MAX_WORKER_BYTES, |size| size != bytes) {
        return Err(Error::Integrity);
    }
    Ok((file, bytes))
}

fn write_verified(
    mut input: impl Read,
    destination: &Path,
    bytes: u64,
    expected: &str,
    cancel: &AtomicBool,
    advance: &mut dyn FnMut(u64),
) -> Result<(), Error> {
    let output = File::create_new(destination).map_err(|_| Error::Files)?;
    let mut output = std::io::BufWriter::new(output);
    let mut hash = Sha256::new();
    let mut buffer = [0u8; 65536];
    let mut remaining = bytes;
    loop {
        check_cancel(cancel)?;
        let count = input.read(&mut buffer).map_err(|_| Error::Files)?;
        if count == 0 {
            break;
        }
        remaining = remaining
            .checked_sub(count as u64)
            .ok_or(Error::Integrity)?;
        hash.update(&buffer[..count]);
        output
            .write_all(&buffer[..count])
            .map_err(|_| Error::Files)?;
        advance(count as u64);
    }
    if remaining != 0 || !format!("{:x}", hash.finalize()).eq_ignore_ascii_case(expected) {
        return Err(Error::Integrity);
    }
    output.flush().map_err(|_| Error::Files)?;
    output.get_ref().sync_all().map_err(|_| Error::Files)
}

fn verify_bundle(path: &Path, pin: &str) -> Result<Vec<File>, Error> {
    if !directory_exists(path)? {
        return Err(Error::Files);
    }
    let bundle = manifest()?;
    let mut files = Vec::with_capacity(bundle.payload.len() + 1);
    for (name, artifact) in bundle.payload {
        files.push(verify_file(
            &path.join(name),
            Some(artifact.bytes),
            &artifact.sha256,
        )?);
    }
    files.push(verify_file(&path.join(EXECUTABLE), None, pin)?);
    Ok(files)
}

fn verify_file(path: &Path, bytes: Option<u64>, expected: &str) -> Result<File, Error> {
    let (mut file, length) = open_artifact(path, bytes)?;
    let mut hash = Sha256::new();
    let count =
        std::io::copy(&mut (&mut file).take(length + 1), &mut hash).map_err(|_| Error::Files)?;
    if count != length || !format!("{:x}", hash.finalize()).eq_ignore_ascii_case(expected) {
        return Err(Error::Integrity);
    }
    Ok(file)
}

#[cfg(all(test, windows, target_arch = "x86_64"))]
mod tests {
    use super::*;

    struct Profile(PathBuf);

    impl Drop for Profile {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[tokio::test]
    #[ignore = "requires the released Hy-MT3 ZIP and its public download URL"]
    async fn native_translation_download_resumes_and_installs() {
        let archive = PathBuf::from(std::env::var_os("GLAGOL_HY_MT3_ARCHIVE").unwrap());
        let profile =
            Profile(std::env::temp_dir().join(format!("Glagol тест {}", uuid::Uuid::new_v4())));
        let directory = profile.0.join(DOWNLOAD);
        fs::create_dir_all(&directory).unwrap();
        let component = Translation::new(profile.0.clone());
        let first_bytes = PACKAGE.bytes - 65_536;
        let partial = directory.join(format!("{}.part", PACKAGE.file));
        let mut file = File::create_new(partial).unwrap();
        let mut source = File::open(archive).unwrap().take(first_bytes);
        assert_eq!(std::io::copy(&mut source, &mut file).unwrap(), first_bytes);
        drop(file);
        assert_eq!(component.partial_bytes(), first_bytes);
        let cancel = Arc::new(AtomicBool::new(true));
        assert!(component.download(&cancel, |_| {}).await.is_err());
        assert_eq!(component.partial_bytes(), first_bytes);
        assert_eq!(component.status().await, Status::Missing);

        cancel.store(false, Ordering::Release);
        let offset = std::cell::Cell::new(None);
        let archive = component
            .download(&cancel, |bytes| {
                if offset.get().is_none() {
                    offset.set(Some(bytes));
                }
            })
            .await
            .unwrap();
        assert_eq!(offset.get(), Some(first_bytes));
        component
            .install_archive(archive, cancel, |_| {})
            .await
            .unwrap();
        assert_eq!(component.status().await, Status::Ready);
        assert!(!directory.exists());
        component.remove().await.unwrap();
        assert_eq!(component.status().await, Status::Missing);
        eprintln!("Hy-MT3 PASS: public range resume, package and payload verification, install and removal");
    }

    #[tokio::test]
    #[ignore = "requires the Hy-MT3 package and its matching build pin"]
    async fn native_translation_component() {
        let archive = PathBuf::from(std::env::var_os("GLAGOL_HY_MT3_ARCHIVE").unwrap());
        let profile =
            Profile(std::env::temp_dir().join(format!("Glagol тест {}", uuid::Uuid::new_v4())));
        fs::create_dir(&profile.0).unwrap();
        let root = profile.0.join("dictation_translation");
        let component = Translation::new(root.clone());
        let cancel = Arc::new(AtomicBool::new(true));

        assert_eq!(component.status().await, Status::Missing);
        assert!(matches!(
            component
                .install_archive(archive.clone(), cancel.clone(), |_| {})
                .await,
            Err(Error::Cancelled)
        ));
        assert_eq!(component.status().await, Status::Missing);
        cancel.store(false, Ordering::Release);
        let stop_copy = cancel.clone();
        assert!(matches!(
            component
                .install_archive(archive.clone(), cancel.clone(), move |progress| {
                    if progress.copied > 0 {
                        stop_copy.store(true, Ordering::Release);
                    }
                })
                .await,
            Err(Error::Cancelled)
        ));
        assert_eq!(component.status().await, Status::Missing);
        assert!(!root.join(STAGING).exists());
        cancel.store(false, Ordering::Release);

        // Remnants from an interrupted installation must never become active files.
        fs::create_dir_all(root.join(STAGING)).unwrap();
        fs::write(root.join(STAGING).join("model.bin"), "partial").unwrap();
        fs::write(root.join("other-component"), "preserve").unwrap();
        let reports = Arc::new(std::sync::Mutex::new(Vec::new()));
        let channel = reports.clone();
        component
            .install_archive(archive.clone(), cancel.clone(), move |progress| {
                channel.lock().unwrap().push(progress);
            })
            .await
            .unwrap();
        {
            let reports = reports.lock().unwrap();
            let last = reports.last().unwrap();
            assert_eq!(reports.first().unwrap().copied, 0);
            assert_eq!(last.copied, last.total);
            assert!(reports.len() > 2);
            assert!(reports
                .windows(2)
                .all(|pair| pair[0].copied <= pair[1].copied));
        }
        assert_eq!(component.status().await, Status::Ready);

        let sample = "Проверьте время и откройте новое окно.";
        assert!(!component.translate(sample).await.unwrap().is_empty());
        let pid = component.slot.lock().await.as_ref().unwrap().id().unwrap();
        assert!(!component.translate(sample).await.unwrap().is_empty());
        assert_eq!(
            component.slot.lock().await.as_ref().unwrap().id(),
            Some(pid)
        );

        component
            .slot
            .lock()
            .await
            .as_mut()
            .unwrap()
            .interrupt()
            .await;
        assert!(matches!(
            component.translate(sample).await,
            Err(Error::Worker)
        ));
        assert!(!component.translate(sample).await.unwrap().is_empty());
        assert!(component.slot.lock().await.is_some());

        // Remove stops the worker while its verification handles are still held.
        component.remove().await.unwrap();
        assert_eq!(component.status().await, Status::Missing);
        assert!(!root.join(STAGING).exists());
        assert_eq!(
            fs::read_to_string(root.join("other-component")).unwrap(),
            "preserve"
        );

        component
            .install_archive(archive.clone(), cancel.clone(), |_| {})
            .await
            .unwrap();
        let path = root.join(ACTIVE).join(EXECUTABLE);
        let mut corrupt = fs::read(&path).unwrap();
        corrupt[0] ^= 1;
        fs::write(&path, corrupt).unwrap();
        assert_eq!(component.status().await, Status::Repair);
        assert!(matches!(
            component.translate(sample).await,
            Err(Error::Integrity)
        ));
        // A modified archive must fail before it can replace the repairable install.
        let invalid = profile.0.join("invalid.zip");
        fs::write(&invalid, "invalid archive").unwrap();
        assert!(matches!(
            component
                .install_archive(invalid, cancel.clone(), |_| {})
                .await,
            Err(Error::Integrity)
        ));
        assert_eq!(component.status().await, Status::Repair);
        assert!(!root.join(STAGING).exists());
        component
            .install_archive(archive, cancel, |_| {})
            .await
            .unwrap();
        assert_eq!(component.status().await, Status::Ready);
        component.remove().await.unwrap();
        assert_eq!(component.status().await, Status::Missing);
        println!(
            "Hy-MT3 PASS: staging recovery, warm reuse, worker restart, integrity, repair, removal"
        );
    }
}
