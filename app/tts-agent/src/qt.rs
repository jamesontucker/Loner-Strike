//! qwentts.cpp's public C ABI (src/qwen.h, QT_ABI_VERSION 6), and a small safe wrapper.

use std::ffi::{c_char, c_int, c_void, CStr, CString};
use std::path::Path;

const QT_ABI_VERSION: c_int = 6;

#[repr(C)]
struct QtAudio {
    samples: *mut f32,
    n_samples: c_int,
    sample_rate: c_int,
    channels: c_int,
}

#[repr(C)]
struct QtInitParams {
    abi_version: c_int,
    talker_path: *const c_char,
    codec_path: *const c_char,
    use_fa: bool,
    clamp_fp16: bool,
    max_batch: c_int,
    codec_chunk_sec: f32,
    device: *const c_char,
}

type CancelCb = Option<unsafe extern "C" fn(*mut c_void) -> bool>;
type ChunkCb = Option<unsafe extern "C" fn(*const f32, c_int, *mut c_void) -> bool>;

#[repr(C)]
struct QtTtsParams {
    abi_version: c_int,
    text: *const c_char,
    lang: *const c_char,
    instruct: *const c_char,
    speaker: *const c_char,
    ref_audio_24k: *const f32,
    ref_n_samples: c_int,
    ref_text: *const c_char,
    seed: i64,
    max_new_tokens: c_int,
    temperature: f32,
    top_k: c_int,
    top_p: f32,
    repetition_penalty: f32,
    subtalker_temperature: f32,
    subtalker_top_k: c_int,
    subtalker_top_p: f32,
    dump_dir: *const c_char,
    cancel: CancelCb,
    cancel_user_data: *mut c_void,
    on_chunk: ChunkCb,
    on_chunk_user_data: *mut c_void,
    ref_spk_emb: *const f32,
    ref_spk_dim: c_int,
    ref_codes: *const i32,
    ref_t: c_int,
}

#[repr(C)]
struct QtContext {
    _private: [u8; 0],
}

type LogCb = Option<unsafe extern "C" fn(c_int, *const c_char, *mut c_void)>;

extern "C" {
    fn qt_last_error() -> *const c_char;
    fn qt_audio_free(a: *mut QtAudio);
    fn qt_init_default_params(p: *mut QtInitParams);
    fn qt_init(p: *const QtInitParams) -> *mut QtContext;
    fn qt_free(q: *mut QtContext);
    fn qt_tts_default_params(p: *mut QtTtsParams);
    fn qt_synthesize(q: *mut QtContext, p: *const QtTtsParams, out: *mut QtAudio) -> c_int;
    fn qt_model_type(q: *const QtContext) -> *const c_char;
    fn qt_log_set(cb: LogCb, user: *mut c_void);
    // ggml's device list (the same library qwentts links)
    fn ggml_backend_dev_count() -> usize;
    fn ggml_backend_dev_get(i: usize) -> *mut c_void;
    fn ggml_backend_dev_name(d: *mut c_void) -> *const c_char;
    fn ggml_backend_dev_description(d: *mut c_void) -> *const c_char;
    fn ggml_backend_dev_type(d: *mut c_void) -> c_int;
    fn ggml_backend_dev_memory(d: *mut c_void, free: *mut usize, total: *mut usize);
}

// enum ggml_backend_dev_type: CPU, GPU, IGPU, ACCEL
const DEV_GPU: c_int = 1;
const DEV_IGPU: c_int = 2;

fn last_error() -> String {
    unsafe {
        let p = qt_last_error();
        if p.is_null() {
            String::new()
        } else {
            CStr::from_ptr(p).to_string_lossy().into_owned()
        }
    }
}

unsafe extern "C" fn quiet_log(level: c_int, msg: *const c_char, _: *mut c_void) {
    // warnings and errors only (INFO is a line per frame stage)
    if level >= 2 && !msg.is_null() {
        eprintln!("ls-tts: {}", CStr::from_ptr(msg).to_string_lossy());
    }
}

/// A graphics card ggml can use: (its ggml name, e.g. "Vulkan0" / "MTL0", and a description)
pub struct Card {
    pub name: String,
    pub description: String,
    pub free_mb: usize,
}

/// The graphics cards this build sees (none in the processor build)
pub fn cards() -> Vec<Card> {
    let mut v = Vec::new();
    unsafe {
        for i in 0..ggml_backend_dev_count() {
            let d = ggml_backend_dev_get(i);
            if d.is_null() {
                continue;
            }
            let t = ggml_backend_dev_type(d);
            if t != DEV_GPU && t != DEV_IGPU {
                continue;
            }
            let s = |p: *const c_char| if p.is_null() { String::new() } else { CStr::from_ptr(p).to_string_lossy().into_owned() };
            let (mut free, mut total) = (0usize, 0usize);
            ggml_backend_dev_memory(d, &mut free, &mut total);
            v.push(Card { name: s(ggml_backend_dev_name(d)), description: s(ggml_backend_dev_description(d)), free_mb: free >> 20 });
        }
    }
    v
}

pub struct Model {
    q: *mut QtContext,
}

// qt_synthesize is blocking and thread safe (its worker thread owns every compute on the handle)
unsafe impl Send for Model {}
unsafe impl Sync for Model {}

/// One line to say
pub struct Ask<'a> {
    pub text: &'a str,
    /// "english", "german"... or None for "auto"
    pub lang: Option<&'a str>,
    pub instruct: &'a str,
    pub fingerprint: &'a [f32],
    pub seed: i64,
    pub max_frames: i32,
    /// polled every frame (~80 ms): true stops it
    pub stop: &'a (dyn Fn() -> bool + Sync),
}

unsafe extern "C" fn poll_stop(user: *mut c_void) -> bool {
    let f = &*(user as *const &(dyn Fn() -> bool + Sync));
    f()
}

impl Model {
    /// Loads both GGUFs on `device` (a ggml device name like "Vulkan0", "CPU"; None: the best one).
    /// `batch`: requests computed together (takes of one line).
    pub fn load(talker: &Path, codec: &Path, device: Option<&str>, batch: i32) -> Result<Model, String> {
        unsafe { qt_log_set(Some(quiet_log), std::ptr::null_mut()) };
        let t = CString::new(talker.to_string_lossy().as_bytes()).map_err(|e| e.to_string())?;
        let c = CString::new(codec.to_string_lossy().as_bytes()).map_err(|e| e.to_string())?;
        let d = device.map(|d| CString::new(d).unwrap());
        let mut p: QtInitParams = unsafe { std::mem::zeroed() };
        unsafe { qt_init_default_params(&mut p) };
        p.abi_version = QT_ABI_VERSION;
        p.talker_path = t.as_ptr();
        p.codec_path = c.as_ptr();
        p.max_batch = batch.max(1);
        p.device = d.as_ref().map_or(std::ptr::null(), |d| d.as_ptr());
        // (the whole line in one codec pass: lines are seconds long, far under its 24 s chunk)
        let q = unsafe { qt_init(&p) };
        if q.is_null() {
            return Err(last_error());
        }
        let kind = unsafe { CStr::from_ptr(qt_model_type(q)).to_string_lossy().into_owned() };
        if kind != "custom_voice" {
            unsafe { qt_free(q) };
            return Err(format!("the talker is a {kind} model, not custom_voice"));
        }
        Ok(Model { q })
    }

    /// The clip (mono, 24 kHz), or why not
    pub fn say(&self, a: &Ask) -> Result<Vec<f32>, String> {
        let text = CString::new(a.text).map_err(|e| e.to_string())?;
        let lang = a.lang.map(|l| CString::new(l).unwrap());
        let instruct = CString::new(a.instruct).map_err(|e| e.to_string())?;
        let mut p: QtTtsParams = unsafe { std::mem::zeroed() };
        unsafe { qt_tts_default_params(&mut p) };
        p.abi_version = QT_ABI_VERSION;
        p.text = text.as_ptr();
        p.lang = lang.as_ref().map_or(std::ptr::null(), |l| l.as_ptr());
        p.instruct = instruct.as_ptr();
        p.seed = a.seed;
        p.max_new_tokens = a.max_frames;
        // (the made-ahead lines' sampling: phase5w.py, temperature 0.7 on both stacks)
        p.temperature = 0.7;
        p.subtalker_temperature = 0.7;
        p.ref_spk_emb = a.fingerprint.as_ptr();
        p.ref_spk_dim = a.fingerprint.len() as c_int;
        let stop: &(dyn Fn() -> bool + Sync) = a.stop;
        p.cancel = Some(poll_stop);
        p.cancel_user_data = &stop as *const &(dyn Fn() -> bool + Sync) as *mut c_void;
        let mut out = QtAudio { samples: std::ptr::null_mut(), n_samples: 0, sample_rate: 0, channels: 0 };
        let rc = unsafe { qt_synthesize(self.q, &p, &mut out) };
        if rc != 0 {
            unsafe { qt_audio_free(&mut out) };
            return Err(if rc == -5 { "stopped".into() } else { last_error() });
        }
        let v = if out.samples.is_null() || out.n_samples <= 0 { Vec::new() } else { unsafe { std::slice::from_raw_parts(out.samples, out.n_samples as usize).to_vec() } };
        let rate = out.sample_rate;
        unsafe { qt_audio_free(&mut out) };
        if rate != 24000 {
            return Err(format!("the codec made {rate} Hz, not 24000"));
        }
        Ok(v)
    }
}

impl Drop for Model {
    fn drop(&mut self) {
        unsafe { qt_free(self.q) };
    }
}
