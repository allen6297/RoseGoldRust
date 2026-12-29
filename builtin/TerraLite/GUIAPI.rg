/// Mod screens drawn by TerraLite. See `docs/guiapi.md`.
/// Throws: none
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
/// Example: `GUIAPI.createScreen("notes", GUIAPI.vec(320.0, 240.0), GUIAPI.vec(40.0, 48.0))`
from ui import Color;

/// 2D point used by GUIAPI screens.
/// Throws: none
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
class Vec2 {
    /// X coordinate.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var x: Float = 0.0;
    /// Y coordinate.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var y: Float = 0.0;
}

/// Abstract screen row: `name`, `size`, `position`.
/// Throws: none
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
abstract class Element {
    /// Element name.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var name: String = "";
    /// Element size.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var size: Vec2 = Vec2 { x: 0.0, y: 0.0 };
    /// Element position.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var position: Vec2 = Vec2 { x: 0.0, y: 0.0 };
}

/// Label / button / heading / icon / field row.
/// Throws: none
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
class TextElement extends Element {
    /// Element name.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var name: String = "";
    /// Element size.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var size: Vec2 = Vec2 { x: 200.0, y: 32.0 };
    /// Element position.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var position: Vec2 = Vec2 { x: 16.0, y: 48.0 };
    /// Displayed text.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var text: String = "";
    /// Fill color.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var color: Color = Color.White;
    /// Font face: `""`, `bitmap`, `capital`, `button`, `heading`, `icon`, or `field`.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var font: String = "";
    /// Font size.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var fontSize: Int = 16;
    /// Font color.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var fontColor: Color = Color.White;
}

/// Slider row.
/// Throws: none
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
class SliderElement extends Element {
    /// Element name.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var name: String = "";
    /// Element size.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var size: Vec2 = Vec2 { x: 200.0, y: 32.0 };
    /// Element position.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var position: Vec2 = Vec2 { x: 16.0, y: 48.0 };
    /// Minimum value.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var min: Float = 0.0;
    /// Maximum value.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var max: Float = 100.0;
    /// Current value.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var value: Float = 0.0;
}

/// Button row.
/// Throws: none
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
class ButtonElement extends Element {
    /// Element name.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var name: String = "";
    /// Element size.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var size: Vec2 = Vec2 { x: 200.0, y: 32.0 };
    /// Element position.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var position: Vec2 = Vec2 { x: 16.0, y: 48.0 };
    /// Button label.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var text: String = "";
}

/// Nine-slice texture row.
/// Throws: none
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
class NineSliceElement extends Element {
    /// Element name.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var name: String = "";
    /// Element size.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var size: Vec2 = Vec2 { x: 200.0, y: 32.0 };
    /// Element position.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var position: Vec2 = Vec2 { x: 16.0, y: 48.0 };
    /// Texture path.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var texture: String = "";
    /// Texture size.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var textureSize: Vec2 = Vec2 { x: 200.0, y: 32.0 };
    /// Texture position.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var texturePosition: Vec2 = Vec2 { x: 16.0, y: 48.0 };
}

/// Checkbox row.
/// Throws: none
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
class CheckboxElement extends Element {
    /// Element name.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var name: String = "";
    /// Element size.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var size: Vec2 = Vec2 { x: 200.0, y: 32.0 };
    /// Element position.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var position: Vec2 = Vec2 { x: 16.0, y: 48.0 };
    /// Label.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var text: String = "";
    /// Checked state.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var checked: Bool = false;
}

/// Dropdown row.
/// Throws: none
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
class DropdownElement extends Element {
    /// Element name.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var name: String = "";
    /// Element size.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var size: Vec2 = Vec2 { x: 200.0, y: 32.0 };
    /// Element position.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var position: Vec2 = Vec2 { x: 16.0, y: 48.0 };
    /// Current label.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var text: String = "";
    /// Choices.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var options: Array[String] = [];
}

/// Mod screen.
/// Throws: none
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
class Screen {
    /// Screen name.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var name: String = "";
    /// Screen size.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var size: Vec2 = Vec2 { x: 0.0, y: 0.0 };
    /// Screen position.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var position: Vec2 = Vec2 { x: 0.0, y: 0.0 };
    /// Text rows on the screen.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var elements: Array[TextElement] = [];
}

/// Build a Vec2.
/// Parameters:
/// - `x`: x.
/// - `y`: y.
/// Returns: Vec2
/// Throws: none
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
fn vec(x: Float, y: Float): Vec2 {
    return Vec2 { x: x, y: y };
}

/// Packed `0xRRGGBB`. `Argb` drops alpha.
/// Parameters:
/// - `c`: Color from `ui`.
/// Returns: Int
/// Throws: none
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
fn color_bits(c: Color): Int {
    match c {
        Black {
            return 0;
        }
        Red {
            return 255 * 65536;
        }
        Green {
            return 255 * 256;
        }
        Yellow {
            return 255 * 65536 + 255 * 256;
        }
        Blue {
            return 255;
        }
        Magenta {
            return 255 * 65536 + 255;
        }
        Cyan {
            return 255 * 256 + 255;
        }
        White {
            return 255 * 65536 + 255 * 256 + 255;
        }
        Rgb(r, g, b) {
            return r * 65536 + g * 256 + b;
        }
        Argb(a, r, g, b) {
            return r * 65536 + g * 256 + b;
        }
    }
}

/// Label row.
/// Parameters:
/// - `name`: element name.
/// - `label`: text.
/// Returns: TextElement
/// Throws: none
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
fn text(name: String, label: String): TextElement {
    return TextElement { name: name, text: label, color: Color.Rgb(23, 26, 33) };
}

/// Button row.
/// Parameters:
/// - `name`: element name.
/// - `label`: text.
/// Returns: TextElement
/// Throws: none
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
fn button(name: String, label: String): TextElement {
    return TextElement { name: name, text: label, size: vec(120.0, 32.0), color: Color.Rgb(196, 148, 58), font: "button", fontColor: Color.Rgb(32, 22, 8) };
}

/// Heading row.
/// Parameters:
/// - `name`: element name.
/// - `label`: text.
/// Returns: TextElement
/// Throws: none
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
fn heading(name: String, label: String): TextElement {
    return TextElement { name: name, text: label, size: vec(288.0, 20.0), color: Color.Rgb(23, 26, 33), font: "heading", fontColor: Color.Rgb(232, 196, 96) };
}

/// Block-face icon row.
/// Parameters:
/// - `name`: element name.
/// - `block`: block id.
/// Returns: TextElement
/// Throws: none
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
fn icon(name: String, block: String): TextElement {
    return TextElement { name: name, text: block, size: vec(32.0, 32.0), color: Color.Rgb(23, 26, 33), font: "icon" };
}

/// Typed field row.
/// Parameters:
/// - `name`: element name.
/// - `label`: initial text.
/// Returns: TextElement
/// Throws: none
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
fn field(name: String, label: String): TextElement {
    return TextElement { name: name, text: label, size: vec(288.0, 32.0), color: Color.Rgb(16, 18, 24), font: "field", fontColor: Color.Rgb(236, 232, 214) };
}

/// Typed field text.
/// Parameters:
/// - `screen`: screen.
/// - `name`: field name.
/// Returns: String
/// Throws: none
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
fn read(screen: Screen, name: String): String {
    return gui.read(screen.name, name);
}

/// Set element position.
/// Parameters:
/// - `element`: row.
/// - `at`: position.
/// Returns: the same element.
/// Throws: none
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
fn place(element: TextElement, at: Vec2): TextElement {
    element.position = at;
    return element;
}

/// Create a screen and record it with the host.
/// Parameters:
/// - `name`: screen name.
/// - `size`: size.
/// - `position`: position.
/// Returns: Screen
/// Throws: none
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
fn createScreen(name: String, size: Vec2, position: Vec2): Screen {
    gui.screen(name, size.x, size.y, position.x, position.y);
    return Screen { name: name, size: size, position: position, elements: [] };
}

/// True at the default `(16, 48)` stack origin.
/// Parameters:
/// - `element`: row.
/// Returns: Bool
/// Throws: none
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
fn at_rest(element: TextElement): Bool {
    return element.position.x == 16.0 && element.position.y == 48.0;
}

/// Add a row. Elements still at rest stack downward.
/// Parameters:
/// - `screen`: screen.
/// - `element`: row.
/// Returns: nothing
/// Throws: none
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
fn addElement(screen: Screen, element: TextElement) {
    if (at_rest(element)) {
        var y = 48.0;
        var seen = false;
        for item in screen.elements {
            var below = item.position.y + item.size.y + 8.0;
            if (!seen || below > y) {
                y = below;
                seen = true;
            }
        }
        if (seen) {
            element.position = vec(16.0, y);
        }
    }
    screen.elements.push(element);
    gui.element(screen.name, element.name, element.text, element.position.x, element.position.y, element.size.x, element.size.y, color_bits(element.color), element.font, element.fontSize, color_bits(element.fontColor));
}

/// Remove a row by name.
/// Parameters:
/// - `screen`: screen.
/// - `element`: row.
/// Returns: nothing
/// Throws: none
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
fn removeElement(screen: Screen, element: TextElement) {
    var kept: Array[TextElement] = [];
    for item in screen.elements {
        if (item.name != element.name) {
            kept.push(item);
        }
    }
    screen.elements = kept;
    gui.remove(screen.name, element.name);
}

/// Call `pressed` on Enter or click.
/// Parameters:
/// - `screen`: screen.
/// - `key`: key.
/// - `pressed`: callback.
/// Returns: nothing
/// Throws: none
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
fn on_press(screen: Screen, key: String, pressed: fn(String): Void) {
    gui.press(screen.name, key, pressed);
}

/// Open this screen from a hook.
/// Parameters:
/// - `screen`: screen.
/// Returns: False when unknown.
/// Throws: outside a hook
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
fn open(screen: Screen): Bool {
    return gui.open(screen.name);
}

/// Open a registered GUIAPI screen by name from a hook.
/// Parameters:
/// - `name`: screen name.
/// Returns: False when unknown.
/// Throws: outside a hook
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
fn openNamed(name: String): Bool {
    return gui.open(name);
}

/// Chat line. Hook only.
/// Parameters:
/// - `line`: text.
/// Returns: Bool
/// Throws: outside a hook
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
fn say(line: String): Bool {
    return chat.say(line);
}
