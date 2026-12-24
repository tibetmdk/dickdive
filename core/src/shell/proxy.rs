//! The D-Bus interface of the GNOME Shell extension.

#[zbus::proxy(
    interface = "io.github.tibetmdk.Dickdive.Overlay",
    default_service = "org.gnome.Shell",
    default_path = "/io/github/tibetmdk/Dickdive/Overlay"
)]
pub trait Overlay {
    fn show_bubble(&self, text: &str) -> zbus::Result<()>;
    fn move_cursor(&self, x: f64, y: f64) -> zbus::Result<()>;
    fn highlight(&self, x: f64, y: f64, width: f64, height: f64, note: &str) -> zbus::Result<()>;

    /// The content area of the most recently used window of an application.
    fn find_window(&self, wm_class: &str) -> zbus::Result<(f64, f64, f64, f64)>;

    /// The person typed a command into the bubble.
    #[zbus(signal)]
    fn submitted(&self, text: &str) -> zbus::Result<()>;
}
