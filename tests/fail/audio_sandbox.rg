# expect: path outside sandbox
import audio;

fn main(): Int {
    try audio.load("../outside.wav");
    return 0;
}
