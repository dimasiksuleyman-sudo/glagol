//! Pinned sherpa-onnx 2.0.3 C API, used only in the disposable ONNX worker.

use libloading::Library;
use std::{
    ffi::{c_char, c_void, CStr, CString},
    path::Path,
    ptr::NonNull,
};

/// Layout of SherpaOnnxOfflineRecognizerConfig in c-api.h at 38016c6.
/// The zeroed ranges cover unused model families and optional decoders.
/// The size and offsets below were checked against the header with MSVC x64.
#[repr(C)]
struct Config {
    sample_rate: i32,
    feature_dim: i32,
    unused_transducer_paraformer: [u64; 4],
    nemo_ctc_model: *const c_char,
    unused_whisper_tdnn: [u64; 7],
    tokens: *const c_char,
    num_threads: i32,
    debug: i32,
    provider: *const c_char,
    unused_model_configs_and_lm: [u64; 50],
    decoding_method: *const c_char,
    max_active_paths: i32,
    unused_decoding_options: [u64; 10],
}

#[cfg(target_pointer_width = "64")]
const _: () = {
    use std::mem::{offset_of, size_of};
    assert!(size_of::<Config>() == 624);
    assert!(offset_of!(Config, nemo_ctc_model) == 40);
    assert!(offset_of!(Config, tokens) == 104);
    assert!(offset_of!(Config, num_threads) == 112);
    assert!(offset_of!(Config, provider) == 120);
    assert!(offset_of!(Config, decoding_method) == 528);
    assert!(offset_of!(Config, max_active_paths) == 536);
};

#[repr(C)]
struct ResultText {
    text: *const c_char,
}

type CreateStream = unsafe extern "C" fn(*mut c_void) -> *mut c_void;
type Destroy = unsafe extern "C" fn(*mut c_void);
type Accept = unsafe extern "C" fn(*mut c_void, i32, *const f32, i32);
type Decode = unsafe extern "C" fn(*mut c_void, *mut c_void);
type GetResult = unsafe extern "C" fn(*mut c_void) -> *mut ResultText;
type DestroyResult = unsafe extern "C" fn(*mut ResultText);

pub(super) struct Engine {
    recognizer: NonNull<c_void>,
    destroy: Destroy,
    create_stream: CreateStream,
    destroy_stream: Destroy,
    accept: Accept,
    decode: Decode,
    get_result: GetResult,
    destroy_result: DestroyResult,
    _sherpa: Library,
    _ort: Library,
}

fn load_verified(path: &Path) -> Result<Library, String> {
    if !path.is_absolute() {
        return Err("Invalid ONNX runtime directory.".into());
    }
    #[cfg(all(windows, target_arch = "x86_64"))]
    {
        // SAFETY: the caller verified the pinned DLLs. Dependencies are
        // resolved only beside this DLL and in the Windows system directory.
        unsafe {
            libloading::os::windows::Library::load_with_flags(path, 0x100 | 0x800)
                .map(Into::into)
                .map_err(|e| e.to_string())
        }
    }
    #[cfg(not(all(windows, target_arch = "x86_64")))]
    Err("The ONNX pilot requires Windows x64.".into())
}

impl Engine {
    pub(super) fn open(root: &Path, threads: u32) -> Result<Self, String> {
        super::onnx::verify(root)?;
        let ort = load_verified(&root.join("onnxruntime.dll"))?;
        let sherpa = load_verified(&root.join("sherpa-onnx-c-api.dll"))?;
        let path = |name| -> Result<CString, String> {
            CString::new(root.join(name).to_str().ok_or("Invalid ONNX model path.")?)
                .map_err(|e| e.to_string())
        };
        let model = path("model.int8.onnx")?;
        let tokens = path("tokens.txt")?;
        let mut config: Config = {
            // SAFETY: the configuration contains only integers and pointers.
            // Nulls and zeroes are the C API defaults for unused fields.
            unsafe { std::mem::zeroed() }
        };
        config.sample_rate = 16_000;
        config.feature_dim = 64;
        config.nemo_ctc_model = model.as_ptr();
        config.tokens = tokens.as_ptr();
        config.num_threads = threads.clamp(1, 64) as i32;
        config.provider = c"cpu".as_ptr();
        config.decoding_method = c"greedy_search".as_ptr();
        config.max_active_paths = 4;

        // SAFETY: all signatures and offsets match the versioned, hashed
        // x64 DLL and its header. CStrings stay live throughout creation.
        unsafe {
            let version = sherpa
                .get::<unsafe extern "C" fn() -> *const c_char>(b"SherpaOnnxGetVersionStr\0")
                .map_err(|e| e.to_string())?();
            if version.is_null() || CStr::from_ptr(version).to_bytes() != b"2.0.3" {
                return Err("Incompatible ONNX pilot runtime.".into());
            }
            let create = sherpa
                .get::<unsafe extern "C" fn(*const Config) -> *mut c_void>(
                    b"SherpaOnnxCreateOfflineRecognizer\0",
                )
                .map_err(|e| e.to_string())?;
            let destroy = *sherpa
                .get::<Destroy>(b"SherpaOnnxDestroyOfflineRecognizer\0")
                .map_err(|e| e.to_string())?;
            let create_stream = *sherpa
                .get::<CreateStream>(b"SherpaOnnxCreateOfflineStream\0")
                .map_err(|e| e.to_string())?;
            let destroy_stream = *sherpa
                .get::<Destroy>(b"SherpaOnnxDestroyOfflineStream\0")
                .map_err(|e| e.to_string())?;
            let accept = *sherpa
                .get::<Accept>(b"SherpaOnnxAcceptWaveformOffline\0")
                .map_err(|e| e.to_string())?;
            let decode = *sherpa
                .get::<Decode>(b"SherpaOnnxDecodeOfflineStream\0")
                .map_err(|e| e.to_string())?;
            let get_result = *sherpa
                .get::<GetResult>(b"SherpaOnnxGetOfflineStreamResult\0")
                .map_err(|e| e.to_string())?;
            let destroy_result = *sherpa
                .get::<DestroyResult>(b"SherpaOnnxDestroyOfflineRecognizerResult\0")
                .map_err(|e| e.to_string())?;
            let recognizer =
                NonNull::new(create(&config)).ok_or("Could not open the ONNX model.")?;
            Ok(Self {
                recognizer,
                destroy,
                create_stream,
                destroy_stream,
                accept,
                decode,
                get_result,
                destroy_result,
                _sherpa: sherpa,
                _ort: ort,
            })
        }
    }

    pub(super) fn transcribe(&self, pcm: &[f32]) -> Result<String, String> {
        let mut parts = Vec::new();
        for range in super::engine::segments(pcm) {
            let samples = &pcm[range];
            let engine = self.recognizer.as_ptr();
            // SAFETY: the child owns the recognizer and calls it serially.
            // Samples are bounded to 24 s and valid for accept/decode. Copy
            // the C result before releasing the result and the stream.
            let text = unsafe {
                let stream = NonNull::new((self.create_stream)(engine))
                    .ok_or("Could not create an ONNX recognition stream.")?;
                (self.accept)(
                    stream.as_ptr(),
                    16_000,
                    samples.as_ptr(),
                    samples.len() as i32,
                );
                (self.decode)(engine, stream.as_ptr());
                let result = (self.get_result)(stream.as_ptr());
                let text = match result.as_ref() {
                    Some(result) if !result.text.is_null() => Ok(CStr::from_ptr(result.text)
                        .to_string_lossy()
                        .trim()
                        .to_owned()),
                    _ => Err("The ONNX engine returned no result."),
                };
                if !result.is_null() {
                    (self.destroy_result)(result);
                }
                (self.destroy_stream)(stream.as_ptr());
                text?
            };
            if !text.is_empty() {
                parts.push(text);
            }
        }
        Ok(parts.join(" "))
    }
}

impl Drop for Engine {
    fn drop(&mut self) {
        // SAFETY: this object owns the recognizer and both libraries.
        unsafe { (self.destroy)(self.recognizer.as_ptr()) };
    }
}
