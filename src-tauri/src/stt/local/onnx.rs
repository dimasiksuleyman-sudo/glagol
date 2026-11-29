//! Optional CPU-only GigaAM v4 pilot. All executable artifacts are pinned.
use super::{
    catalog::{Artifact, Model},
    download,
    engine::RunStats,
    onnx_engine::Engine,
    ModelStatus,
};
use crate::stt::moonshine::worker::{self, Request, Worker};
use std::{
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    time::{Duration, Instant},
};
use tokio::{process::Command, sync::Mutex};

pub const ID: &str = "gigaam-v4-ctc-onnx";
pub(super) const ROOT: &str = "gigaam-v4-onnx-2.0.3";
const FLAG: &str = "--gigaam-onnx-worker";
const BACKEND: &str = "ONNX CPU";
const MAX_SAMPLES: usize = 16_000 * 60 * 10;
const ERROR_START: &str =
    "The GigaAM v4 ONNX worker could not start. Verify the pilot files or select GigaAM v3.";
const ERROR_RUN: &str =
    "The GigaAM v4 ONNX worker stopped. Try the dictation again or select GigaAM v3.";

pub const MODEL: Model = Model {
    id: ID,
    name: "GigaAM v4 · CTC ONNX (INT8)",
    description: "Experimental Russian dictation on the processor.",
    artifact: Artifact {
        file: "model.int8.onnx",
        url: "https://huggingface.co/ai-babai/gigaam-v4-onnx/resolve/d39e2a200f596315acef7003d246b65a73e9a327/ctc-e2e/model.int8.onnx",
        bytes: 242_080_937,
        sha256: "0f61ec8ca69517cb68e24531c5000053b80ab84cf7071cc294571edfae493462",
    },
};

const TOKENS: Artifact = Artifact {
    file: "tokens.txt",
    url: "https://huggingface.co/ai-babai/gigaam-v4-onnx/resolve/d39e2a200f596315acef7003d246b65a73e9a327/ctc-e2e/tokens.txt",
    bytes: 843,
    sha256: "c6a37fab667d53c37e66835c90083808daa116c3993c5e93ce518b5a3896de6e",
};

const WHEEL: Artifact = Artifact {
    file: "sherpa_onnx_core-2.0.3-py3-none-win_amd64.whl",
    url: "https://files.pythonhosted.org/packages/86/60/267823e104a5856b38601784ae6ca388cd00f219b49c8e78de380ceb63b0/sherpa_onnx_core-2.0.3-py3-none-win_amd64.whl",
    bytes: 17_216_593,
    sha256: "798ba3803b6461bac9eca5a7f3927f04e7a54173155e3f0479e6abd89bb4bc59",
};

const DLLS: [Artifact; 2] = [
    Artifact {
        file: "onnxruntime.dll",
        url: "",
        bytes: 17_799_168,
        sha256: "7f66f939a881baf4f46a2216496798edf4a1429878b646d12674aa62f27d8a25",
    },
    Artifact {
        file: "sherpa-onnx-c-api.dll",
        url: "",
        bytes: 4_795_392,
        sha256: "7e68a48e07aec932f19193e9a6e11edf3b7de6ee80b5275c61ae2e1a59df99f6",
    },
];

struct LiveWorker {
    threads: u32,
    // Worker is the same pipe transport used by Moonshine.
    worker: Worker,
}

pub(super) struct Pilot {
    root: PathBuf,
    live: Mutex<Option<LiveWorker>>,
}

pub(super) const fn default_threads() -> u32 {
    4
}

impl Pilot {
    pub(super) fn new(root: PathBuf) -> Self {
        Self {
            root,
            live: Mutex::new(None),
        }
    }

    pub(super) fn backend(&self) -> Option<String> {
        self.live
            .try_lock()
            .ok()?
            .as_ref()
            .map(|_| BACKEND.to_owned())
    }

    pub(super) fn status(&self) -> ModelStatus {
        let fits = |a: &Artifact| {
            std::fs::metadata(self.root.join(a.file))
                .is_ok_and(|metadata| metadata.len() == a.bytes)
        };
        let models = [MODEL.artifact, TOKENS];
        let runtime_installed = DLLS.iter().all(fits);
        let download_bytes = models
            .iter()
            .filter(|a| !fits(a))
            .map(|a| a.bytes)
            .sum::<u64>()
            + if runtime_installed { 0 } else { WHEEL.bytes };
        let partial_bytes = models
            .iter()
            .chain([&WHEEL])
            .map(|a| {
                std::fs::metadata(self.root.join(format!("{}.part", a.file)))
                    .map(|metadata| metadata.len().min(a.bytes))
                    .unwrap_or(0)
            })
            .sum();
        ModelStatus {
            id: ID,
            name: MODEL.name,
            description: crate::i18n::error(MODEL.description.into()),
            language: "ru",
            provider: "gigaam",
            runtime_bytes: WHEEL.bytes,
            download_bytes,
            bytes: MODEL.artifact.bytes + TOKENS.bytes,
            installed: download_bytes == 0,
            partial_bytes,
        }
    }

    pub(super) async fn close(&self) {
        if let Some(mut live) = self.live.lock().await.take() {
            live.worker.shutdown().await;
        }
    }

    async fn ensure_worker(
        &self,
        slot: &mut Option<LiveWorker>,
        threads: u32,
    ) -> Result<(), String> {
        if slot.as_ref().is_some_and(|live| live.threads == threads) {
            return Ok(());
        }
        *slot = None;
        let started = Instant::now();
        let exe = std::env::current_exe().map_err(|_| ERROR_START)?;
        #[cfg(test)]
        let exe = std::env::var_os("GLAGOL_ONNX_TEST_EXE")
            .map(PathBuf::from)
            .unwrap_or(exe);
        let mut command = Command::new(exe);
        command
            .arg(FLAG)
            .arg(&self.root)
            .arg(std::process::id().to_string())
            .arg(threads.to_string());
        let worker = Worker::spawn(command, &AtomicBool::new(false))
            .await
            .map_err(|_| {
                tracing::warn!(
                    model = ID,
                    backend = BACKEND,
                    "local STT worker start failed"
                );
                ERROR_START
            })?;
        tracing::info!(
            model = ID,
            backend = BACKEND,
            threads,
            elapsed_ms = started.elapsed().as_millis() as u64,
            "local STT model loaded"
        );
        *slot = Some(LiveWorker { threads, worker });
        Ok(())
    }

    pub(super) async fn prepare(&self, threads: u32) -> Result<(), String> {
        let mut slot = self.live.lock().await;
        self.ensure_worker(&mut slot, threads).await
    }

    pub(super) async fn recognize(
        &self,
        pcm: &[f32],
        threads: u32,
    ) -> Result<(String, RunStats, u64, u64, String), String> {
        if pcm.len() > MAX_SAMPLES {
            return Err("Запись слишком длинная для локальной диктовки.".into());
        }
        let waiting = Instant::now();
        let mut slot = self.live.lock().await;
        let lock_wait_ms = waiting.elapsed().as_millis() as u64;
        let started = Instant::now();
        self.ensure_worker(&mut slot, threads).await?;
        let prepare_ms = started.elapsed().as_millis() as u64;
        let mut live = slot.take().ok_or(ERROR_START)?;
        let cancel = AtomicBool::new(false);
        let recognized = tokio::time::timeout(Duration::from_secs(90), async {
            live.worker.request(Request::Begin, &cancel).await?;
            for samples in pcm.chunks(4096) {
                live.worker
                    .request(
                        Request::Audio {
                            samples: samples.to_vec(),
                        },
                        &cancel,
                    )
                    .await?;
            }
            live.worker.request(Request::Finish, &cancel).await
        })
        .await;
        match recognized {
            Ok(Ok(text)) => {
                *slot = Some(live);
                let stats = RunStats {
                    segments: super::engine::segments(pcm).len(),
                    ..RunStats::default()
                };
                Ok((text, stats, prepare_ms, lock_wait_ms, BACKEND.into()))
            }
            _ => {
                live.worker.shutdown().await;
                tracing::warn!(
                    model = ID,
                    backend = BACKEND,
                    "local STT worker inference failed"
                );
                Err(ERROR_RUN.into())
            }
        }
    }

    pub(super) fn idle_task(self: &Arc<Self>) {
        let this = self.clone();
        tauri::async_runtime::spawn(async move {
            loop {
                tokio::time::sleep(Duration::from_secs(30)).await;
                let mut slot = this.live.lock().await;
                if slot.as_ref().is_some_and(|live| {
                    live.worker.last_used.elapsed() >= Duration::from_secs(15 * 60)
                }) {
                    if let Some(mut live) = slot.take() {
                        live.worker.shutdown().await;
                    }
                }
            }
        });
    }

    pub(super) async fn install(
        &self,
        cancel: &AtomicBool,
        progress: impl Fn(&str, u64, u64),
    ) -> Result<(), String> {
        self.close().await;
        std::fs::create_dir_all(&self.root).map_err(|e| e.to_string())?;
        let root = self.root.clone();
        let runtime_valid = tokio::task::spawn_blocking(move || check_dlls(&root).is_ok())
            .await
            .map_err(|e| e.to_string())?;
        let files = [MODEL.artifact, TOKENS, WHEEL];
        let files = if runtime_valid {
            &files[..2]
        } else {
            &files[..]
        };
        let total = files.iter().map(|a| a.bytes).sum::<u64>();
        let remaining = files
            .iter()
            .filter(|a| {
                !std::fs::metadata(self.root.join(a.file))
                    .is_ok_and(|metadata| metadata.len() == a.bytes)
            })
            .map(|a| {
                a.bytes.saturating_sub(
                    std::fs::metadata(self.root.join(format!("{}.part", a.file)))
                        .map(|m| m.len())
                        .unwrap_or(0),
                )
            })
            .sum::<u64>();
        if fs2::available_space(&self.root).map_err(|e| e.to_string())? < remaining + 30_000_000 {
            return Err("Not enough disk space for the GigaAM v4 ONNX pilot.".into());
        }
        let client = reqwest::Client::builder()
            .https_only(true)
            .connect_timeout(Duration::from_secs(20))
            .read_timeout(Duration::from_secs(30))
            .build()
            .map_err(|e| e.to_string())?;
        let mut complete = 0;
        for artifact in files {
            download::fetch(&client, artifact, &self.root, cancel, |n| {
                progress("downloading", complete + n, total);
            })
            .await?;
            complete += artifact.bytes;
        }
        if cancel.load(Ordering::Relaxed) {
            return Err("Загрузка отменена.".into());
        }
        progress("verifying", total, total);
        let root = self.root.clone();
        tokio::task::spawn_blocking(move || {
            if !runtime_valid {
                unpack(&root)?;
            }
            for (name, text) in [
                (
                    "GigaAM-LICENSE.txt",
                    include_str!("../../../../docs/third-party/GigaAM-LICENSE.txt"),
                ),
                (
                    "Sherpa-ONNX-LICENSE.txt",
                    include_str!("../../../../docs/third-party/Sherpa-ONNX-LICENSE.txt"),
                ),
                (
                    "ONNX-Runtime-LICENSE.txt",
                    include_str!("../../../../docs/third-party/ONNX-Runtime-LICENSE.txt"),
                ),
                (
                    "ONNX-Runtime-ThirdPartyNotices.txt",
                    include_str!("../../../../docs/third-party/ONNX-Runtime-ThirdPartyNotices.txt"),
                ),
            ] {
                std::fs::write(root.join(name), text).map_err(|e| e.to_string())?;
            }
            Ok(())
        })
        .await
        .map_err(|e| e.to_string())?
    }

    pub(super) async fn remove(&self) -> Result<(), String> {
        self.close().await;
        for name in [MODEL.artifact.file, TOKENS.file, WHEEL.file] {
            for file in [name.to_owned(), format!("{name}.part")] {
                match std::fs::remove_file(self.root.join(file)) {
                    Ok(()) => {}
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                    Err(e) => return Err(e.to_string()),
                }
            }
        }
        Ok(())
    }
}

fn check_dlls(root: &Path) -> Result<(), String> {
    for artifact in DLLS {
        download::verify(&root.join(artifact.file), &artifact)?;
    }
    Ok(())
}

pub(super) fn verify(root: &Path) -> Result<(), String> {
    check_dlls(root)?;
    for artifact in [MODEL.artifact, TOKENS] {
        download::verify(&root.join(artifact.file), &artifact)?;
    }
    Ok(())
}

fn unpack(root: &Path) -> Result<(), String> {
    let path = root.join(WHEEL.file);
    download::verify(&path, &WHEEL)?;
    let file = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let mut wheel = zip::ZipArchive::new(file).map_err(|e| e.to_string())?;
    for artifact in DLLS {
        let entry_name = format!("sherpa_onnx/lib/{}", artifact.file);
        let mut entry = wheel.by_name(&entry_name).map_err(|e| e.to_string())?;
        if !entry.is_file() || entry.is_symlink() || entry.size() != artifact.bytes {
            return Err("Invalid ONNX runtime archive.".into());
        }
        let partial = root.join(format!("{}.tmp", artifact.file));
        {
            let mut file = std::fs::File::create(&partial).map_err(|e| e.to_string())?;
            std::io::copy(&mut entry, &mut file).map_err(|e| e.to_string())?;
        }
        download::verify(&partial, &artifact)?;
        std::fs::rename(partial, root.join(artifact.file)).map_err(|e| e.to_string())?;
    }
    Ok(())
}

pub fn child_entry() -> Option<i32> {
    let args: Vec<_> = std::env::args_os().collect();
    if args.get(1).is_none_or(|arg| arg != FLAG) {
        return None;
    }
    if args.len() != 5 || !cfg!(all(windows, target_arch = "x86_64")) {
        return Some(2);
    }
    let parse = |ix: usize| args[ix].to_str()?.parse::<u32>().ok();
    let (Some(parent), Some(threads @ 1..=64)) = (parse(3), parse(4)) else {
        return Some(2);
    };
    let run = || -> Result<(), String> {
        worker::watch_parent(parent)?;
        let engine = Engine::open(Path::new(&args[2]), threads)?;
        let mut recording = None::<Vec<f32>>;
        worker::serve(|request| match request {
            Request::Begin => {
                recording = Some(Vec::new());
                Ok(String::new())
            }
            Request::Audio { samples } => {
                let pcm = recording.as_mut().ok_or("No active ONNX recording.")?;
                if pcm.len() + samples.len() > MAX_SAMPLES {
                    return Err("ONNX audio exceeded the limit.".into());
                }
                pcm.extend(samples);
                Ok(String::new())
            }
            Request::Finish => {
                let pcm = recording.take().ok_or("No active ONNX recording.")?;
                engine.transcribe(&pcm)
            }
        })
    };
    Some(if run().is_ok() { 0 } else { 1 })
}

#[cfg(all(test, windows, target_arch = "x86_64"))]
#[tokio::test]
#[ignore = "requires GLAGOL_ONNX_SMOKE_ROOT, GLAGOL_ONNX_TEST_EXE and GLAGOL_ONNX_WAV"]
async fn native_onnx_pilot_process() {
    let root = PathBuf::from(std::env::var_os("GLAGOL_ONNX_SMOKE_ROOT").unwrap());
    unpack(&root).unwrap();
    let mut models = super::LocalModels::new(root.clone());
    models.onnx = Arc::new(Pilot::new(root));
    let models = Arc::new(models);
    let pilot = &models.onnx;
    let wav = std::env::var_os("GLAGOL_ONNX_WAV").unwrap();
    let wav_bytes = std::fs::read(wav).unwrap();
    let mut reader = hound::WavReader::new(std::io::Cursor::new(&wav_bytes)).unwrap();
    assert_eq!(reader.spec().channels, 1);
    assert_eq!(reader.spec().sample_rate, 16_000);
    let pcm: Vec<f32> = reader
        .samples::<i16>()
        .map(|s| s.unwrap() as f32 / 32768.0)
        .collect();
    pilot.prepare(4).await.unwrap();
    assert_eq!(pilot.backend().as_deref(), Some(BACKEND));
    for attempt in 0..3 {
        let started = Instant::now();
        let (text, stats, _, _, backend) = pilot.recognize(&pcm, 4).await.unwrap();
        assert_eq!(backend, BACKEND);
        assert!(stats.segments > 1, "use the G2 long-pauses fixture");
        assert!(text
            .trim_end_matches('.')
            .ends_with("Конец контрольной фразы"));
        eprintln!(
            "ONNX pilot warm trial {attempt}: {} ms",
            started.elapsed().as_millis()
        );
    }
    {
        let mut slot = pilot.live.lock().await;
        slot.as_mut().unwrap().worker.shutdown().await;
    }
    assert!(pilot.recognize(&pcm, 4).await.is_err());
    assert!(pilot.backend().is_none());
    assert!(pilot.recognize(&pcm, 4).await.is_ok());
    use crate::stt::SttProvider;
    let provider = super::LocalProvider {
        models: models.clone(),
        id: ID.into(),
    };
    let result = provider.transcribe(wav_bytes, Some("ru")).await.unwrap();
    assert!(result
        .text
        .trim_end_matches('.')
        .ends_with("Конец контрольной фразы"));
    pilot.close().await;
    assert!(pilot.backend().is_none());
    eprintln!(
        "ONNX PILOT NATIVE PASS: pinned wheel, IPC, tail, warm reuse, worker failure and recovery"
    );
}
