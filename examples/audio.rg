import audio;

fn main(): Int {
    print(audio.backend());
    audio.set_volume(0.2);
    var voice = try audio.tone(440.0, 80);
    audio.wait(voice);
    return 0;
}
