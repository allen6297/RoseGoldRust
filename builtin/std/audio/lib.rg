/// Load a WAV file, play it, stop it, set volume, and play a generated tone.
/// WAV support is PCM format 1, 8-bit unsigned or 16-bit signed, mono or stereo. Other formats throw `invalid WAV`.
/// When no audio device is available, load, tone, play, stop, volume, and wait still succeed. Playback is silent and voices finish on the same clock.
/// Throws: none
/// Platform: ALSA on Linux, WASAPI on Windows, Core Audio on macOS, and Web Audio in the browser. Headless or `RG_AUDIO_HEADLESS=1` uses backend `none` and silent playback
/// Example: `audio.set_volume(0.0); var voice = try audio.tone(440.0, 20); audio.wait(voice);`

/// Audio backend name.
/// Returns: `alsa`, `wasapi`, `coreaudio`, `webaudio`, or `none`.
/// Throws: none
/// Platform: ALSA on Linux, WASAPI on Windows, Core Audio on macOS, and Web Audio in the browser. Headless or `RG_AUDIO_HEADLESS=1` uses backend `none` and silent playback
fn backend(): String {
    return __audio.backend();
}

/// Load a PCM WAV from a sandboxed path.
/// Parameters:
/// - `path`: sandboxed path. Same rules as `io`.
/// Returns: sound handle.
/// Throws: `invalid WAV`, `path outside sandbox`, or other I/O errors
/// Platform: ALSA on Linux, WASAPI on Windows, Core Audio on macOS, and Web Audio in the browser. Headless or `RG_AUDIO_HEADLESS=1` uses backend `none` and silent playback
fn load(path: String) throws: Int {
    return try __audio.load(path);
}

/// Load a PCM WAV from `Array[Int]` bytes.
/// Parameters:
/// - `bytes`: WAV bytes, such as `io.read_bytes`.
/// Returns: sound handle.
/// Throws: `invalid WAV`
/// Platform: ALSA on Linux, WASAPI on Windows, Core Audio on macOS, and Web Audio in the browser. Headless or `RG_AUDIO_HEADLESS=1` uses backend `none` and silent playback
fn load_bytes(bytes: Array[Int]) throws: Int {
    return try __audio.load_bytes(bytes);
}

/// Start playback and return a voice handle. Does not block.
/// Parameters:
/// - `sound`: handle from `load` or `load_bytes`.
/// Returns: voice handle.
/// Throws: when the sound handle is unknown
/// Platform: ALSA on Linux, WASAPI on Windows, Core Audio on macOS, and Web Audio in the browser. Headless or `RG_AUDIO_HEADLESS=1` uses backend `none` and silent playback
fn play(sound: Int) throws: Int {
    return try __audio.play(sound);
}

/// `load` then `play`.
/// Parameters:
/// - `path`: sandboxed WAV path.
/// Returns: voice handle.
/// Throws: same as `load` and `play`
/// Platform: ALSA on Linux, WASAPI on Windows, Core Audio on macOS, and Web Audio in the browser. Headless or `RG_AUDIO_HEADLESS=1` uses backend `none` and silent playback
fn play_file(path: String) throws: Int {
    var sound = try load(path);
    return try play(sound);
}

/// Stop one voice.
/// Parameters:
/// - `voice`: handle from `play` or `tone`.
/// Returns: nothing
/// Throws: none
/// Platform: ALSA on Linux, WASAPI on Windows, Core Audio on macOS, and Web Audio in the browser. Headless or `RG_AUDIO_HEADLESS=1` uses backend `none` and silent playback
fn stop(voice: Int) {
    __audio.stop(voice);
}

/// Stop every voice.
/// Returns: nothing
/// Throws: none
/// Platform: ALSA on Linux, WASAPI on Windows, Core Audio on macOS, and Web Audio in the browser. Headless or `RG_AUDIO_HEADLESS=1` uses backend `none` and silent playback
fn stop_all() {
    __audio.stop_all();
}

/// Set master volume, clamped to `0.0` .. `1.0`.
/// Parameters:
/// - `volume`: requested volume.
/// Returns: nothing
/// Throws: none
/// Platform: ALSA on Linux, WASAPI on Windows, Core Audio on macOS, and Web Audio in the browser. Headless or `RG_AUDIO_HEADLESS=1` uses backend `none` and silent playback
fn set_volume(volume: Float) {
    __audio.set_volume(volume);
}

/// Current master volume.
/// Returns: Float in `0.0` .. `1.0`.
/// Throws: none
/// Platform: ALSA on Linux, WASAPI on Windows, Core Audio on macOS, and Web Audio in the browser. Headless or `RG_AUDIO_HEADLESS=1` uses backend `none` and silent playback
fn volume(): Float {
    return __audio.volume();
}

/// Block until the voice finishes or is stopped.
/// Parameters:
/// - `voice`: voice handle.
/// Returns: nothing
/// Throws: none
/// Platform: ALSA on Linux, WASAPI on Windows, Core Audio on macOS, and Web Audio in the browser. Headless or `RG_AUDIO_HEADLESS=1` uses backend `none` and silent playback
fn wait(voice: Int) {
    __audio.wait(voice);
}

/// True while the voice is still playing.
/// Parameters:
/// - `voice`: voice handle.
/// Returns: Bool
/// Throws: none
/// Platform: ALSA on Linux, WASAPI on Windows, Core Audio on macOS, and Web Audio in the browser. Headless or `RG_AUDIO_HEADLESS=1` uses backend `none` and silent playback
fn playing(voice: Int): Bool {
    return __audio.playing(voice);
}

/// Play a sine tone.
/// Parameters:
/// - `freq`: frequency in Hz.
/// - `duration_ms`: duration in milliseconds.
/// Returns: voice handle.
/// Throws: when the tone cannot start
/// Platform: ALSA on Linux, WASAPI on Windows, Core Audio on macOS, and Web Audio in the browser. Headless or `RG_AUDIO_HEADLESS=1` uses backend `none` and silent playback
fn tone(freq: Float, duration_ms: Int) throws: Int {
    return try __audio.tone(freq, duration_ms, "sine");
}

/// Play a generated tone.
/// Parameters:
/// - `freq`: frequency in Hz.
/// - `duration_ms`: duration.
/// - `wave`: `sine`, `square`, `triangle`, or `saw`.
/// Returns: voice handle.
/// Throws: unknown wave or start failure
/// Platform: ALSA on Linux, WASAPI on Windows, Core Audio on macOS, and Web Audio in the browser. Headless or `RG_AUDIO_HEADLESS=1` uses backend `none` and silent playback
fn tone_wave(freq: Float, duration_ms: Int, wave: String) throws: Int {
    return try __audio.tone(freq, duration_ms, wave);
}

/// Drop a loaded sound.
/// Parameters:
/// - `sound`: sound handle.
/// Returns: nothing
/// Throws: none
/// Platform: ALSA on Linux, WASAPI on Windows, Core Audio on macOS, and Web Audio in the browser. Headless or `RG_AUDIO_HEADLESS=1` uses backend `none` and silent playback
fn unload(sound: Int) {
    __audio.unload(sound);
}

/// WAV duration in milliseconds. Unknown handles return `0`.
/// Parameters:
/// - `sound`: sound handle.
/// Returns: Int
/// Throws: none
/// Platform: ALSA on Linux, WASAPI on Windows, Core Audio on macOS, and Web Audio in the browser. Headless or `RG_AUDIO_HEADLESS=1` uses backend `none` and silent playback
fn duration_ms(sound: Int): Int {
    return __audio.duration_ms(sound);
}

/// WAV sample rate. Unknown handles return `0`.
/// Parameters:
/// - `sound`: sound handle.
/// Returns: Int
/// Throws: none
/// Platform: ALSA on Linux, WASAPI on Windows, Core Audio on macOS, and Web Audio in the browser. Headless or `RG_AUDIO_HEADLESS=1` uses backend `none` and silent playback
fn sample_rate(sound: Int): Int {
    return __audio.sample_rate(sound);
}

/// WAV channel count. Unknown handles return `0`.
/// Parameters:
/// - `sound`: sound handle.
/// Returns: Int
/// Throws: none
/// Platform: ALSA on Linux, WASAPI on Windows, Core Audio on macOS, and Web Audio in the browser. Headless or `RG_AUDIO_HEADLESS=1` uses backend `none` and silent playback
fn channels(sound: Int): Int {
    return __audio.channels(sound);
}
