import audio;
import io;
import str;

fn u16le(n: Int): Array[Int] {
    var out: Array[Int] = [];
    out.push(n % 256);
    out.push(n / 256 % 256);
    return out;
}

fn u32le(n: Int): Array[Int] {
    var out: Array[Int] = [];
    out.push(n % 256);
    out.push(n / 256 % 256);
    out.push(n / 65536 % 256);
    out.push(n / 16777216 % 256);
    return out;
}

fn ascii(s: String): Array[Int] {
    return str.bytes(s);
}

fn append(dst: Array[Int], src: Array[Int]) {
    for b in src {
        dst.push(b);
    }
}

fn tiny_wav(): Array[Int] {
    var pcm: Array[Int] = [];
    var i = 0;
    while (i < 16) {
        pcm.push(0);
        pcm.push(0);
        i = i + 1;
    }
    var bytes: Array[Int] = [];
    append(bytes, ascii("RIFF"));
    append(bytes, u32le(36 + len(pcm)));
    append(bytes, ascii("WAVE"));
    append(bytes, ascii("fmt "));
    append(bytes, u32le(16));
    append(bytes, u16le(1));
    append(bytes, u16le(1));
    append(bytes, u32le(8000));
    append(bytes, u32le(16000));
    append(bytes, u16le(2));
    append(bytes, u16le(16));
    append(bytes, ascii("data"));
    append(bytes, u32le(len(pcm)));
    append(bytes, pcm);
    return bytes;
}

fn main(): Int {
    var b = audio.backend();
    checks.that(b == "alsa" || b == "wasapi" || b == "coreaudio" || b == "webaudio" || b == "none");
    audio.set_volume(0.0);
    checks.that(audio.volume() == 0.0);
    audio.set_volume(1.5);
    checks.that(audio.volume() == 1.0);
    audio.set_volume(0.0);
    var wav = tiny_wav();
    var sound = try audio.load_bytes(wav);
    checks.eq(audio.sample_rate(sound), 8000);
    checks.eq(audio.channels(sound), 1);
    checks.that(audio.duration_ms(sound) >= 1);
    const path = "._rg_audio_scratch.wav";
    io.remove(path);
    try io.write_bytes(path, wav);
    var loaded = try audio.load(path);
    checks.eq(audio.sample_rate(loaded), 8000);
    var voice = try audio.play(loaded);
    audio.wait(voice);
    checks.that(!audio.playing(voice));
    var tone = try audio.tone(440.0, 20);
    audio.wait(tone);
    var square = try audio.tone_wave(330.0, 15, "square");
    audio.stop(square);
    audio.wait(square);
    audio.stop_all();
    audio.unload(sound);
    audio.unload(loaded);
    checks.that(io.remove(path));
    do {
        try audio.load_bytes([1, 2, 3, 4]);
        checks.eq(1, 0);
    } catch e {
        checks.that(len(e) > 0);
    }
    do {
        try audio.load("._rg_audio_missing.wav");
        checks.eq(1, 0);
    } catch e {
        checks.that(len(e) > 0);
    }
    return 0;
}
