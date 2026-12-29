//! Clock and audio imported from the browser host.

#[link(wasm_import_module = "env")]
extern "C" {
    fn rg_now_ms() -> f64;
    fn rg_audio_webaudio() -> i32;
    fn rg_audio_web_play(ptr: *const i16, frames: i32, volume_milli: i32) -> i32;
    fn rg_audio_web_stop(voice: i32);
    fn rg_audio_web_set_volume(volume_milli: i32);
}

pub fn now_ms() -> i64 {
    unsafe { rg_now_ms() as i64 }
}

pub fn webaudio() -> i32 {
    unsafe { rg_audio_webaudio() }
}

pub fn web_play(ptr: *const i16, frames: i32, volume_milli: i32) -> i32 {
    unsafe { rg_audio_web_play(ptr, frames, volume_milli) }
}

pub fn web_stop(voice: i32) {
    unsafe { rg_audio_web_stop(voice) }
}

pub fn web_set_volume(volume_milli: i32) {
    unsafe { rg_audio_web_set_volume(volume_milli) }
}
