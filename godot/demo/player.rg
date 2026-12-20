class Player extends Node2D {
    export var speed: Float = 200.0;

    fn _ready(self) {
        print("RoseGold player ready");
    }

    fn _process(self, delta: Float) {
        position.x = position.x + speed * delta;
    }
}
