//! The D-Bus interface of the GNOME Shell extension.

#[zbus::proxy(
    interface = "io.github.tibetmdk.Dickdive.Overlay",
    default_service = "org.gnome.Shell",
    default_path = "/io/github/tibetmdk/Dickdive/Overlay"
)]
pub trait Overlay {
    /// `asked` is what the person wants, `text` what the assistant says or does.
    fn show_bubble(&self, kind: &str, asked: &str, text: &str) -> zbus::Result<()>;

    /// How loud the person is, from 0 to 1.
    fn hear_voice(&self, loudness: f64) -> zbus::Result<()>;

    /// The part of the screen where the bubble never stands still.
    fn orb_area(&self) -> zbus::Result<(f64, f64, f64, f64)>;

    /// The parts of the bubble that can be read.
    fn bubble_areas(&self) -> zbus::Result<Vec<(f64, f64, f64, f64)>>;
    fn hide_bubble(&self) -> zbus::Result<()>;

    /// Types a text into the application in front.
    fn insert_text(&self, text: &str) -> zbus::Result<()>;

    /// While busy, Escape stops the assistant wherever the person presses it.
    fn set_busy(&self, busy: bool) -> zbus::Result<()>;

    /// Lets go of the mouse at once. Whatever it was doing fails.
    fn rest(&self) -> zbus::Result<()>;

    /// These use the real mouse and keyboard and end when it is done.
    fn click(&self, x: f64, y: f64, button: u32, times: u32) -> zbus::Result<()>;
    fn point(&self, x: f64, y: f64) -> zbus::Result<()>;
    fn drag(&self, from_x: f64, from_y: f64, to_x: f64, to_y: f64) -> zbus::Result<()>;
    /// Goes along each of the strokes with the button held down.
    fn trace(&self, strokes: &[Vec<(f64, f64)>]) -> zbus::Result<()>;
    fn scroll(&self, x: f64, y: f64, down: bool, steps: u32) -> zbus::Result<()>;
    /// What is at a place on the screen, as JSON.
    fn look_at(&self, x: f64, y: f64) -> zbus::Result<String>;

    /// A picture of a part of the screen, as PNG.
    fn closeup(&self, x: f64, y: f64, width: f64, height: f64) -> zbus::Result<Vec<u8>>;

    fn press_keys(&self, names: &[&str]) -> zbus::Result<()>;

    /// Opens an application or brings it to the front. Returns its full name.
    fn open_app(&self, name: &str) -> zbus::Result<String>;

    /// Takes the window of an application to a screen. Returns its full name.
    fn move_app(&self, name: &str, connector: &str) -> zbus::Result<String>;

    /// Closes all windows of an application or only the one used last, maybe only
    /// on one screen. Returns its full name.
    fn close_app(&self, name: &str, connector: &str, all: bool) -> zbus::Result<String>;

    /// Application, purpose, connector and standing of every window.
    fn windows(&self) -> zbus::Result<Vec<(String, String, String, String)>>;

    /// Names of the applications with a window.
    fn running_apps(&self) -> zbus::Result<Vec<String>>;

    /// Window class, and whether a password is asked for.
    fn front_window(&self) -> zbus::Result<(String, bool)>;

    /// Connector, name, place and size of the screen with the window in front.
    fn work_screen(&self) -> zbus::Result<(String, String, f64, f64, f64, f64)>;

    /// The same for every screen on the desk, the main one first.
    fn screens(&self) -> zbus::Result<Vec<(String, String, f64, f64, f64, f64)>>;

    /// Gives the keyboard to a window on a screen, unless one there has it. Returns
    /// whether there is one.
    fn focus_screen(&self, connector: &str) -> zbus::Result<bool>;
    fn highlight(&self, x: f64, y: f64, width: f64, height: f64, note: &str) -> zbus::Result<()>;

    fn clear_highlight(&self) -> zbus::Result<()>;

    /// The content area of the most recently used window of an application.
    fn find_window(&self, wm_class: &str) -> zbus::Result<(f64, f64, f64, f64)>;

    /// The bubble was opened, so a request is probably coming.
    #[zbus(signal)]
    fn opened(&self) -> zbus::Result<()>;

    #[zbus(signal)]
    fn stopped(&self) -> zbus::Result<()>;

    /// The person wants to speak: a "request" or a "dictation".
    #[zbus(signal)]
    fn spoken(&self, purpose: &str) -> zbus::Result<()>;

    /// The person typed a command into the bubble.
    #[zbus(signal)]
    fn submitted(&self, text: &str) -> zbus::Result<()>;
}
