//! Host for `__audio`. Native builds call the C engine in `native/host_audio.c`.
//! The browser build decodes WAV and tones in Rust and plays them through Web Audio.

use super::{Halt, Interp};
use crate::value::Value;

#[cfg(not(target_arch = "wasm32"))]
mod native {
    use std::ffi::{c_char, CStr};
    use std::os::raw::c_int;

    #[link(name = "rg_audio", kind = "static")]
    extern "C" {
        fn rg_audio_backend() -> *const c_char;
        fn rg_audio_load_bytes(
            bytes: *const u8,
            n: usize,
            err: *mut c_char,
            errn: usize,
        ) -> i64;
        fn rg_audio_unload(sound: i64);
        fn rg_audio_play(sound: i64, err: *mut c_char, errn: usize) -> i64;
        fn rg_audio_stop(voice: i64);
        fn rg_audio_stop_all();
        fn rg_audio_set_volume(volume: f64);
        fn rg_audio_volume() -> f64;
        fn rg_audio_wait(voice: i64);
        fn rg_audio_playing(voice: i64) -> i32;
        fn rg_audio_tone(
            freq: f64,
            duration_ms: i32,
            wave: *const c_char,
            err: *mut c_char,
            errn: usize,
        ) -> i64;
        fn rg_audio_duration_ms(sound: i64) -> i32;
        fn rg_audio_sample_rate(sound: i64) -> i32;
        fn rg_audio_channels(sound: i64) -> i32;
    }

    fn take_err(buf: &[c_char]) -> String {
        unsafe { CStr::from_ptr(buf.as_ptr()) }
            .to_string_lossy()
            .into_owned()
    }

    pub fn backend() -> String {
        unsafe {
            let ptr = rg_audio_backend();
            if ptr.is_null() {
                "none".to_string()
            } else {
                CStr::from_ptr(ptr).to_string_lossy().into_owned()
            }
        }
    }

    pub fn load_bytes(bytes: &[u8]) -> Result<i64, String> {
        let mut err = [0 as c_char; 128];
        let id = unsafe { rg_audio_load_bytes(bytes.as_ptr(), bytes.len(), err.as_mut_ptr(), err.len()) };
        if id == 0 {
            Err(take_err(&err))
        } else {
            Ok(id)
        }
    }

    pub fn unload(sound: i64) {
        unsafe { rg_audio_unload(sound) }
    }

    pub fn play(sound: i64) -> Result<i64, String> {
        let mut err = [0 as c_char; 128];
        let id = unsafe { rg_audio_play(sound, err.as_mut_ptr(), err.len()) };
        if id == 0 {
            Err(take_err(&err))
        } else {
            Ok(id)
        }
    }

    pub fn stop(voice: i64) {
        unsafe { rg_audio_stop(voice) }
    }

    pub fn stop_all() {
        unsafe { rg_audio_stop_all() }
    }

    pub fn set_volume(volume: f64) {
        unsafe { rg_audio_set_volume(volume) }
    }

    pub fn volume() -> f64 {
        unsafe { rg_audio_volume() }
    }

    pub fn wait(voice: i64) {
        unsafe { rg_audio_wait(voice) }
    }

    pub fn playing(voice: i64) -> bool {
        unsafe { rg_audio_playing(voice) != 0 }
    }

    pub fn tone(freq: f64, duration_ms: i32, wave: &str) -> Result<i64, String> {
        let wave = std::ffi::CString::new(wave).unwrap_or_else(|_| std::ffi::CString::new("sine").unwrap());
        let mut err = [0 as c_char; 128];
        let id = unsafe {
            rg_audio_tone(
                freq,
                duration_ms,
                wave.as_ptr(),
                err.as_mut_ptr(),
                err.len(),
            )
        };
        if id == 0 {
            Err(take_err(&err))
        } else {
            Ok(id)
        }
    }

    pub fn duration_ms(sound: i64) -> i32 {
        unsafe { rg_audio_duration_ms(sound) }
    }

    pub fn sample_rate(sound: i64) -> i32 {
        unsafe { rg_audio_sample_rate(sound) }
    }

    pub fn channels(sound: i64) -> i32 {
        unsafe { rg_audio_channels(sound) }
    }

    #[allow(dead_code)]
    fn _keep_c_int(_: c_int) {}
}

#[cfg(target_arch = "wasm32")]
mod native {
    use std::cell::RefCell;
    use std::collections::HashMap;

    const RATE: i32 = 44100;

    struct Sound {
        pcm: Vec<i16>,
        frames: i32,
        sample_rate: i32,
        channels: i32,
        duration_ms: i32,
    }

    struct Voice {
        done: bool,
        started_ms: i64,
        duration_ms: i32,
        web: i32,
    }

    struct Engine {
        sounds: HashMap<i64, Sound>,
        voices: HashMap<i64, Voice>,
        next_sound: i64,
        next_voice: i64,
        volume: f64,
    }

    thread_local! {
        static ENGINE: RefCell<Engine> = RefCell::new(Engine {
            sounds: HashMap::new(),
            voices: HashMap::new(),
            next_sound: 1,
            next_voice: 1,
            volume: 1.0,
        });
    }

    fn now_ms() -> i64 {
        crate::wasm_host::now_ms()
    }

    fn u16le(b: &[u8], i: usize) -> u16 {
        u16::from_le_bytes([b[i], b[i + 1]])
    }

    fn u32le(b: &[u8], i: usize) -> u32 {
        u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]])
    }

    fn parse_wav(bytes: &[u8]) -> Result<(Vec<i16>, i32, i32, i32), String> {
        if bytes.len() < 44 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
            return Err("invalid WAV".into());
        }
        let mut off = 12usize;
        let mut fmt = 0u16;
        let mut ch = 0u16;
        let mut rate = 0u32;
        let mut bits = 0u16;
        let mut data: Option<&[u8]> = None;
        while off + 8 <= bytes.len() {
            let sz = u32le(bytes, off + 4) as usize;
            if off + 8 + sz > bytes.len() {
                break;
            }
            let chunk = &bytes[off + 8..off + 8 + sz];
            if &bytes[off..off + 4] == b"fmt " && sz >= 16 {
                fmt = u16le(chunk, 0);
                ch = u16le(chunk, 2);
                rate = u32le(chunk, 4);
                bits = u16le(chunk, 14);
            } else if &bytes[off..off + 4] == b"data" {
                data = Some(chunk);
            }
            off += 8 + sz + (sz & 1);
        }
        let Some(data) = data else {
            return Err("invalid WAV".into());
        };
        if fmt != 1 || (ch != 1 && ch != 2) || rate < 8000 || rate > 192000 || (bits != 8 && bits != 16)
        {
            return Err("invalid WAV".into());
        }
        let frame_bytes = (ch as usize) * (bits as usize / 8);
        if frame_bytes == 0 {
            return Err("invalid WAV".into());
        }
        let frames = data.len() / frame_bytes;
        if frames == 0 {
            return Err("invalid WAV".into());
        }
        let mut pcm = Vec::with_capacity(frames * 2);
        for i in 0..frames {
            let (left, right) = if bits == 8 {
                let l = ((data[i * ch as usize] as i16) - 128) << 8;
                let r = if ch == 2 {
                    ((data[i * ch as usize + 1] as i16) - 128) << 8
                } else {
                    l
                };
                (l, r)
            } else {
                let s = i * ch as usize * 2;
                let l = i16::from_le_bytes([data[s], data[s + 1]]);
                let r = if ch == 2 {
                    i16::from_le_bytes([data[s + 2], data[s + 3]])
                } else {
                    l
                };
                (l, r)
            };
            pcm.push(left);
            pcm.push(right);
        }
        let mut out_frames = frames as i32;
        if rate as i32 != RATE {
            let n = ((frames as i64) * (RATE as i64) / (rate as i64)).max(1) as usize;
            let mut resampled = vec![0i16; n * 2];
            for f in 0..n {
                let src = f as f64 * rate as f64 / RATE as f64;
                let i0 = (src as usize).min(frames - 1);
                let i1 = (i0 + 1).min(frames - 1);
                let t = src - i0 as f64;
                resampled[f * 2] = (pcm[i0 * 2] as f64 + (pcm[i1 * 2] - pcm[i0 * 2]) as f64 * t) as i16;
                resampled[f * 2 + 1] =
                    (pcm[i0 * 2 + 1] as f64 + (pcm[i1 * 2 + 1] - pcm[i0 * 2 + 1]) as f64 * t) as i16;
            }
            pcm = resampled;
            out_frames = n as i32;
        }
        Ok((pcm, out_frames, rate as i32, ch as i32))
    }

    fn store(pcm: Vec<i16>, frames: i32, rate: i32, ch: i32) -> i64 {
        ENGINE.with(|slot| {
            let mut eng = slot.borrow_mut();
            let id = eng.next_sound;
            eng.next_sound += 1;
            let duration_ms = frames * 1000 / RATE;
            eng.sounds.insert(
                id,
                Sound {
                    pcm,
                    frames,
                    sample_rate: rate,
                    channels: ch,
                    duration_ms,
                },
            );
            id
        })
    }

    pub fn backend() -> String {
        if crate::wasm_host::webaudio() != 0 {
            "webaudio".into()
        } else {
            "none".into()
        }
    }

    pub fn load_bytes(bytes: &[u8]) -> Result<i64, String> {
        let (pcm, frames, rate, ch) = parse_wav(bytes)?;
        Ok(store(pcm, frames, rate, ch))
    }

    pub fn unload(sound: i64) {
        ENGINE.with(|slot| {
            slot.borrow_mut().sounds.remove(&sound);
        });
    }

    pub fn play(sound: i64) -> Result<i64, String> {
        ENGINE.with(|slot| {
            let mut eng = slot.borrow_mut();
            let Some(src) = eng.sounds.get(&sound) else {
                return Err("unknown sound".into());
            };
            let pcm = src.pcm.clone();
            let frames = src.frames;
            let duration_ms = src.duration_ms;
            let volume = eng.volume;
            let id = eng.next_voice;
            eng.next_voice += 1;
            let web = crate::wasm_host::web_play(pcm.as_ptr(), frames, (volume * 1000.0) as i32);
            eng.voices.insert(
                id,
                Voice {
                    done: false,
                    started_ms: now_ms(),
                    duration_ms,
                    web,
                },
            );
            let _ = frames;
            Ok(id)
        })
    }

    fn refresh(voice: &mut Voice) {
        if voice.done {
            return;
        }
        if now_ms() - voice.started_ms >= voice.duration_ms as i64 {
            voice.done = true;
        }
    }

    pub fn stop(voice: i64) {
        let web = ENGINE.with(|slot| {
            if let Some(v) = slot.borrow_mut().voices.get_mut(&voice) {
                v.done = true;
                v.web
            } else {
                0
            }
        });
        if web != 0 {
            crate::wasm_host::web_stop(web);
        }
    }

    pub fn stop_all() {
        ENGINE.with(|slot| {
            let mut eng = slot.borrow_mut();
            let ids: Vec<i64> = eng.voices.keys().copied().collect();
            for id in ids {
                if let Some(v) = eng.voices.get_mut(&id) {
                    v.done = true;
                    if v.web != 0 {
                        crate::wasm_host::web_stop(v.web);
                    }
                }
            }
        });
    }

    pub fn set_volume(volume: f64) {
        let volume = volume.clamp(0.0, 1.0);
        ENGINE.with(|slot| slot.borrow_mut().volume = volume);
        crate::wasm_host::web_set_volume((volume * 1000.0) as i32)
    }

    pub fn volume() -> f64 {
        ENGINE.with(|slot| slot.borrow().volume)
    }

    pub fn wait(voice: i64) {
        loop {
            let done = ENGINE.with(|slot| {
                let mut eng = slot.borrow_mut();
                match eng.voices.get_mut(&voice) {
                    Some(v) => {
                        refresh(v);
                        v.done
                    }
                    None => true,
                }
            });
            if done {
                return;
            }
        }
    }

    pub fn playing(voice: i64) -> bool {
        ENGINE.with(|slot| {
            let mut eng = slot.borrow_mut();
            match eng.voices.get_mut(&voice) {
                Some(v) => {
                    refresh(v);
                    !v.done
                }
                None => false,
            }
        })
    }

    pub fn tone(freq: f64, duration_ms: i32, wave: &str) -> Result<i64, String> {
        if freq <= 0.0 || freq > 20000.0 {
            return Err("invalid frequency".into());
        }
        if duration_ms <= 0 || duration_ms > 60000 {
            return Err("invalid duration".into());
        }
        let kind = if wave.is_empty() { "sine" } else { wave };
        if !matches!(kind, "sine" | "square" | "triangle" | "saw") {
            return Err("unknown waveform".into());
        }
        let frames = ((duration_ms as i64) * (RATE as i64) / 1000).max(1) as i32;
        let mut pcm = Vec::with_capacity(frames as usize * 2);
        for i in 0..frames {
            let t = i as f64 / RATE as f64;
            let phase = (freq * t).fract();
            let s = match kind {
                "square" => {
                    if phase < 0.5 {
                        1.0
                    } else {
                        -1.0
                    }
                }
                "triangle" => {
                    if phase < 0.5 {
                        phase * 4.0 - 1.0
                    } else {
                        3.0 - phase * 4.0
                    }
                }
                "saw" => phase * 2.0 - 1.0,
                _ => (2.0 * std::f64::consts::PI * freq * t).sin(),
            };
            let sample = (s * 16000.0) as i16;
            pcm.push(sample);
            pcm.push(sample);
        }
        let sound = store(pcm, frames, RATE, 1);
        play(sound)
    }

    pub fn duration_ms(sound: i64) -> i32 {
        ENGINE.with(|slot| slot.borrow().sounds.get(&sound).map(|s| s.duration_ms).unwrap_or(0))
    }

    pub fn sample_rate(sound: i64) -> i32 {
        ENGINE.with(|slot| {
            slot.borrow()
                .sounds
                .get(&sound)
                .map(|s| s.sample_rate)
                .unwrap_or(0)
        })
    }

    pub fn channels(sound: i64) -> i32 {
        ENGINE.with(|slot| slot.borrow().sounds.get(&sound).map(|s| s.channels).unwrap_or(0))
    }
}

impl Interp {
    pub(super) fn call_audio(
        &mut self,
        name: &str,
        args: &[Value],
        line: u32,
        col: u32,
    ) -> Result<Value, Halt> {
        match name {
            "backend" => {
                self.audio_arity(name, args, 0, line, col)?;
                if crate::host_is_mobile() {
                    return Ok(Value::String("none".to_string()));
                }
                Ok(Value::String(native::backend()))
            }
            "load" => {
                self.audio_arity(name, args, 1, line, col)?;
                let path = self.audio_str(name, args, 0, line, col)?;
                let resolved = self.sandbox_path(&path, line, col)?;
                let bytes = if rosegold_check::vfs_active() {
                    rosegold_check::vfs_read_bytes(&resolved)
                } else {
                    std::fs::read(&resolved)
                };
                let bytes = match bytes {
                    Ok(bytes) => bytes,
                    Err(_) => {
                        return Err(self.io_throw(
                            &format!(
                                "cannot read '{}'",
                                resolved.to_string_lossy().replace('\\', "/")
                            ),
                            line,
                            col,
                        ))
                    }
                };
                match native::load_bytes(&bytes) {
                    Ok(id) => Ok(Value::Int(id)),
                    Err(msg) => Err(self.io_throw(&msg, line, col)),
                }
            }
            "load_bytes" => {
                self.audio_arity(name, args, 1, line, col)?;
                let bytes = super::bytes_from_array(self, &args[0], "__audio.load_bytes", line, col)?;
                match native::load_bytes(&bytes) {
                    Ok(id) => Ok(Value::Int(id)),
                    Err(msg) => Err(self.io_throw(&msg, line, col)),
                }
            }
            "play" => {
                self.audio_arity(name, args, 1, line, col)?;
                if crate::host_is_mobile() {
                    return Err(self.io_throw(
                        &format!("std.audio is not available on {}", crate::host_platform()),
                        line,
                        col,
                    ));
                }
                let sound = self.audio_int(name, args, 0, line, col)?;
                match native::play(sound) {
                    Ok(id) => Ok(Value::Int(id)),
                    Err(msg) => Err(self.io_throw(&msg, line, col)),
                }
            }
            "stop" => {
                self.audio_arity(name, args, 1, line, col)?;
                native::stop(self.audio_int(name, args, 0, line, col)?);
                Ok(Value::Void)
            }
            "stop_all" => {
                self.audio_arity(name, args, 0, line, col)?;
                native::stop_all();
                Ok(Value::Void)
            }
            "set_volume" => {
                self.audio_arity(name, args, 1, line, col)?;
                if !args[0].is_numeric() {
                    return Err(self.runtime("__audio.set_volume expects Float", line, col));
                }
                native::set_volume(args[0].as_f64());
                Ok(Value::Void)
            }
            "volume" => {
                self.audio_arity(name, args, 0, line, col)?;
                Ok(Value::Float(native::volume()))
            }
            "wait" => {
                self.audio_arity(name, args, 1, line, col)?;
                native::wait(self.audio_int(name, args, 0, line, col)?);
                Ok(Value::Void)
            }
            "playing" => {
                self.audio_arity(name, args, 1, line, col)?;
                Ok(Value::Bool(native::playing(self.audio_int(name, args, 0, line, col)?)))
            }
            "tone" => {
                self.audio_arity(name, args, 3, line, col)?;
                if crate::host_is_mobile() {
                    return Err(self.io_throw(
                        &format!("std.audio is not available on {}", crate::host_platform()),
                        line,
                        col,
                    ));
                }
                if !args[0].is_numeric() {
                    return Err(self.runtime("__audio.tone expects Float", line, col));
                }
                let duration = self.audio_int(name, args, 1, line, col)? as i32;
                let wave = self.audio_str(name, args, 2, line, col)?;
                match native::tone(args[0].as_f64(), duration, &wave) {
                    Ok(id) => Ok(Value::Int(id)),
                    Err(msg) => Err(self.io_throw(&msg, line, col)),
                }
            }
            "unload" => {
                self.audio_arity(name, args, 1, line, col)?;
                native::unload(self.audio_int(name, args, 0, line, col)?);
                Ok(Value::Void)
            }
            "duration_ms" => {
                self.audio_arity(name, args, 1, line, col)?;
                Ok(Value::Int(native::duration_ms(self.audio_int(name, args, 0, line, col)?) as i64))
            }
            "sample_rate" => {
                self.audio_arity(name, args, 1, line, col)?;
                Ok(Value::Int(native::sample_rate(self.audio_int(name, args, 0, line, col)?) as i64))
            }
            "channels" => {
                self.audio_arity(name, args, 1, line, col)?;
                Ok(Value::Int(native::channels(self.audio_int(name, args, 0, line, col)?) as i64))
            }
            _ => Err(self.runtime(&format!("unknown function __audio.{name}"), line, col)),
        }
    }

    fn audio_arity(
        &self,
        name: &str,
        args: &[Value],
        n: usize,
        line: u32,
        col: u32,
    ) -> Result<(), Halt> {
        if args.len() != n {
            let plural = if n == 1 { "" } else { "s" };
            return Err(self.runtime(
                &format!("__audio.{name} takes {n} argument{plural}"),
                line,
                col,
            ));
        }
        Ok(())
    }

    fn audio_int(
        &self,
        name: &str,
        args: &[Value],
        i: usize,
        line: u32,
        col: u32,
    ) -> Result<i64, Halt> {
        match args.get(i) {
            Some(Value::Int(n)) => Ok(*n),
            _ => Err(self.runtime(&format!("__audio.{name} expects Int"), line, col)),
        }
    }

    fn audio_str(
        &self,
        name: &str,
        args: &[Value],
        i: usize,
        line: u32,
        col: u32,
    ) -> Result<String, Halt> {
        match args.get(i) {
            Some(Value::String(s)) => Ok(s.clone()),
            _ => Err(self.runtime(&format!("__audio.{name} expects String"), line, col)),
        }
    }
}
