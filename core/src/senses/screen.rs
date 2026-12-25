//! Watches a screen through GNOME's own screen sharing, which also puts
//! its sharing sign into the top bar for as long as this lasts.

use std::collections::HashMap;
use std::process::Stdio;
use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context, Result};
use futures_util::StreamExt;
use tokio::io::AsyncReadExt;
use tokio::process::{Child, ChildStdout, Command};
use tokio::sync::watch;
use tokio::time::{Instant, sleep_until, timeout};
use zbus::{OwnedObjectPath, Variant};

use crate::browser::Rect;
use crate::paths;
use crate::shell::WorkScreen;

/// Wide enough to read small print, and no wider: larger pictures only take longer.
const WIDTH: u32 = 1366;
const PICTURES_PER_SECOND: u32 = 10;
const FIRST_PICTURE: Duration = Duration::from_secs(5);
const POINTER_IN_PICTURE: u32 = 1;
const ORB_COVER: &[u8] = include_bytes!("orb-cover.png");
const END_OF_JPEG: [u8; 2] = [0xff, 0xd9];

/// An action shows its effect after this long, if it has one.
pub const EFFECT_STARTS: Duration = Duration::from_millis(180);
/// The screen has settled when nothing changed for this long.
const QUIET: Duration = Duration::from_millis(150);
/// Videos never settle.
const EFFECT_ENDS: Duration = Duration::from_millis(1200);

pub type Picture = Arc<Vec<u8>>;

/// A running view of the screen. Watching ends when this is dropped.
pub struct Screen {
    pictures: watch::Receiver<Picture>,
    _session: Session,
    _encoder: Child,
}

impl Screen {
    pub async fn watch(screen: &WorkScreen) -> Result<Self> {
        let Rect { width, height, .. } = screen.area;
        let cover = cover(screen)?;
        let connection = zbus::Connection::session().await?;
        let (session, node) = Session::start(&connection, &screen.name)
            .await
            .context("ekran görüntüsü alınamıyor")?;
        // Encoders want even sizes.
        let picture_height = (f64::from(WIDTH) * height / width / 2.0).round() as u32 * 2;
        let mut encoder = encode(node, picture_height, &cover)?;
        let output = encoder.stdout.take().context("ekran okunamıyor")?;
        let (sender, mut pictures) = watch::channel(Picture::default());
        tokio::spawn(read_pictures(output, sender));
        timeout(FIRST_PICTURE, pictures.changed())
            .await
            .context("ekran görüntüsü gelmedi")?
            .context("ekran görüntüsü kesildi")?;
        Ok(Self {
            pictures,
            _session: session,
            _encoder: encoder,
        })
    }

    pub fn latest(&self) -> Picture {
        self.pictures.borrow().clone()
    }

    /// A view of its own to wait on, for whoever acts on the screen.
    pub fn settling(&self) -> Settling {
        Settling(self.pictures.clone())
    }
}

pub struct Settling(watch::Receiver<Picture>);

impl Settling {
    pub fn latest(&self) -> Picture {
        self.0.borrow().clone()
    }

    /// Waits until the effect of an action can be seen, and returns the picture of it.
    pub async fn wait(mut self, effect_starts: Duration) -> Picture {
        let started = Instant::now();
        let mut quiet_at = started + effect_starts;
        self.0.mark_unchanged();
        loop {
            tokio::select! {
                changed = self.0.changed() => {
                    if changed.is_err() {
                        return self.latest();
                    }
                    quiet_at = quiet_at.max(Instant::now() + QUIET);
                }
                () = sleep_until(quiet_at.min(started + EFFECT_ENDS)) => return self.latest(),
            }
        }
    }
}

/// A sharing session of the desktop.
struct Session(zbus::Proxy<'static>);

impl Session {
    /// Returns the session and the stream to read the pictures from.
    async fn start(connection: &zbus::Connection, screen: &str) -> Result<(Self, u32)> {
        const SERVICE: &str = "org.gnome.Mutter.ScreenCast";
        let no_options = HashMap::<&str, Variant>::new();
        let service =
            zbus::Proxy::new(connection, SERVICE, "/org/gnome/Mutter/ScreenCast", SERVICE).await?;
        let path: OwnedObjectPath = service.call("CreateSession", &(no_options,)).await?;
        let session = Self(
            zbus::Proxy::new(
                connection,
                SERVICE,
                path,
                "org.gnome.Mutter.ScreenCast.Session",
            )
            .await?,
        );
        let options = HashMap::from([("cursor-mode", Variant::from(POINTER_IN_PICTURE))]);
        let path: OwnedObjectPath = session.0.call("RecordMonitor", &(screen, options)).await?;
        let stream = zbus::Proxy::new(
            connection,
            SERVICE,
            path,
            "org.gnome.Mutter.ScreenCast.Stream",
        )
        .await?;
        let mut added = stream.receive_signal("PipeWireStreamAdded").await?;
        session.0.call_method("Start", &()).await?;
        let node = timeout(FIRST_PICTURE, added.next())
            .await?
            .context("yayın başlamadı")?
            .body()
            .deserialize()?;
        Ok((session, node))
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        let session = self.0.clone();
        tokio::spawn(async move { session.call_method("Stop", &()).await });
    }
}

/// The orb never stands still. Covered, it neither looks like a change of the
/// screen nor costs a picture a second.
fn cover(screen: &WorkScreen) -> Result<String> {
    let WorkScreen { area, orb, .. } = screen;
    let (left, top) = (orb.x - area.x, orb.y - area.y);
    let is_here = (0.0..=area.width - orb.width).contains(&left)
        && (0.0..=area.height - orb.height).contains(&top);
    if !is_here {
        return Ok(String::new());
    }
    let image = paths::orb_cover()?;
    std::fs::write(&image, ORB_COVER)?;
    let scale = f64::from(WIDTH) / area.width;
    Ok(format!(
        "! gdkpixbufoverlay location={} offset-x={} offset-y={} overlay-width={} overlay-height={}",
        image.display(),
        (left * scale).floor(),
        (top * scale).floor(),
        (orb.width * scale).ceil() + 1.0,
        (orb.height * scale).ceil() + 1.0,
    ))
}

/// Turns the stream into small pictures.
fn encode(node: u32, height: u32, cover: &str) -> Result<Child> {
    let pipeline = format!(
        "pipewiresrc path={node} always-copy=true do-timestamp=true \
         ! videorate drop-only=true max-rate={PICTURES_PER_SECOND} \
         ! videoconvertscale ! video/x-raw,format=I420,width={WIDTH},height={height} {cover} \
         ! jpegenc quality=80 ! fdsink fd=1 sync=false"
    );
    Command::new("gst-launch-1.0")
        .arg("-q")
        .args(pipeline.split_whitespace())
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()
        .context("gst-launch-1.0 çalıştırılamadı")
}

async fn read_pictures(mut output: ChildStdout, pictures: watch::Sender<Picture>) {
    let mut bytes = Vec::new();
    let mut searched = 0;
    while output.read_buf(&mut bytes).await.is_ok_and(|read| read > 0) {
        while let Some(at) = find(&bytes[searched..], END_OF_JPEG) {
            let rest = bytes.split_off(searched + at + END_OF_JPEG.len());
            let picture = std::mem::replace(&mut bytes, rest);
            // The same bytes mean that nothing has changed.
            pictures.send_if_modified(|latest| {
                let is_new = **latest != picture;
                if is_new {
                    *latest = Arc::new(picture);
                }
                is_new
            });
            searched = 0;
        }
        // The mark may be cut in half.
        searched = bytes.len().saturating_sub(1);
    }
}

fn find(bytes: &[u8], mark: [u8; 2]) -> Option<usize> {
    bytes.windows(2).position(|pair| pair == mark)
}
