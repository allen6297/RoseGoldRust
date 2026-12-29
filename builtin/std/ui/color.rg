/// UI colors and the default theme.
/// `Color.value()` is a UFCS method, so `import ui` is required for `c.value()`.
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
/// Example: `Color.Red.value()` is `16711680`.

/// Named colors plus `Rgb` and `Argb` constructors.
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
enum Color {
    /// Black.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    Black,
    /// Red.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    Red,
    /// Green.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    Green,
    /// Yellow.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    Yellow,
    /// Blue.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    Blue,
    /// Magenta.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    Magenta,
    /// Cyan.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    Cyan,
    /// White.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    White,
    /// Opaque RGB color. Components are `0 .. 255`.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    Rgb(r: Int, g: Int, b: Int),
    /// ARGB color. `value()` keeps RGB and drops alpha.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    Argb(a: Int, r: Int, g: Int, b: Int)
}

/// Opaque RGB color.
/// Parameters:
/// - `r`: red.
/// - `g`: green.
/// - `b`: blue.
/// Returns: Color
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
fn rgb(r: Int, g: Int, b: Int): Color {
    return Color.Rgb(r, g, b);
}

/// ARGB color.
/// Parameters:
/// - `a`: alpha.
/// - `r`: red.
/// - `g`: green.
/// - `b`: blue.
/// Returns: Color
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
fn argb(a: Int, r: Int, g: Int, b: Int): Color {
    return Color.Argb(a, r, g, b);
}

/// Packed `0xRRGGBB`. `Argb` keeps RGB and drops alpha.
/// Parameters:
/// - `c`: color.
/// Returns: Int
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
@ufcs
fn value(c: Color): Int {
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
    return 0;
}

/// Window and control colors.
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
class Theme {
    /// Window background.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    var window_bg: Color = Color.Rgb(242, 242, 242);
    /// Button fill.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    var button_fill: Color = Color.Rgb(47, 111, 196);
    /// Button hover fill.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    var button_hover: Color = Color.Rgb(66, 133, 220);
    /// Button pressed fill.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    var button_pressed: Color = Color.Rgb(30, 80, 150);
    /// Button text color.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    var button_ink: Color = Color.White;
    /// Label text color.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    var label_ink: Color = Color.Rgb(32, 32, 32);
    /// Text field fill.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    var field_fill: Color = Color.White;
    /// Text field border.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    var field_border: Color = Color.Rgb(160, 160, 160);
    /// Focused field border.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    var field_focus: Color = Color.Rgb(47, 111, 196);
    /// Accent color.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    var accent: Color = Color.Rgb(47, 111, 196);
    /// Accent hover color.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    var accent_hover: Color = Color.Rgb(66, 133, 220);
    /// Muted text and tracks.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    var muted: Color = Color.Rgb(140, 140, 148);
    /// Slider and toggle track.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    var track: Color = Color.Rgb(180, 180, 180);
    /// Selection fill.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    var select_fill: Color = Color.Rgb(200, 220, 255);
}

/// Default Theme.
/// Returns: Theme
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
fn default_theme(): Theme {
    return Theme {};
}
