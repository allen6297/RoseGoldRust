fn backend(): String {
    return __audio.backend();
}

fn load(path: String) throws: Int {
    return try __audio.load(path);
}

fn load_bytes(bytes: Array[Int]) throws: Int {
    return try __audio.load_bytes(bytes);
}

fn play(sound: Int) throws: Int {
    return try __audio.play(sound);
}

fn play_file(path: String) throws: Int {
    var sound = try load(path);
    return try play(sound);
}

fn stop(voice: Int) {
    __audio.stop(voice);
}

fn stop_all() {
    __audio.stop_all();
}

fn set_volume(volume: Float) {
    __audio.set_volume(volume);
}

fn volume(): Float {
    return __audio.volume();
}

fn wait(voice: Int) {
    __audio.wait(voice);
}

fn playing(voice: Int): Bool {
    return __audio.playing(voice);
}

fn tone(freq: Float, duration_ms: Int) throws: Int {
    return try __audio.tone(freq, duration_ms, "sine");
}

fn tone_wave(freq: Float, duration_ms: Int, wave: String) throws: Int {
    return try __audio.tone(freq, duration_ms, wave);
}

fn unload(sound: Int) {
    __audio.unload(sound);
}

fn duration_ms(sound: Int): Int {
    return __audio.duration_ms(sound);
}

fn sample_rate(sound: Int): Int {
    return __audio.sample_rate(sound);
}

fn channels(sound: Int): Int {
    return __audio.channels(sound);
}
