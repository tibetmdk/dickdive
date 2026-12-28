//! Watches a screen through GNOME's own screen sharing, which also puts
//! its sharing sign into the top bar for as long as this lasts.

use std::collections::{HashMap, VecDeque};
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use anyhow::{Context, Result};
use futures_util::StreamExt;
use tokio::io::AsyncReadExt;
use tokio::process::{Child, ChildStdout, Command};
use tokio::sync::watch;
use tokio::time::{Instant, timeout};
use zbus::{OwnedObjectPath, Variant};

use super::Settling;
use super::still::{Frame, Stills};
use crate::browser::Rect;
use crate::paths;
use crate::shell::{Hand, WorkScreen};

/// Wide enough to read small print, and no wider: larger pictures only take longer.
const WIDTH: u32 = 1366;
/// Asked for from the desktop, which otherwise copies every frame of its own. It
/// keeps to whole frames of the monitor, so these make about eleven.
const PICTURES_PER_SECOND: u32 = 12;
const FIRST_PICTURE: Duration = Duration::from_secs(5);
const POINTER_IN_PICTURE: u32 = 1;
const ORB_COVER: &[u8] = include_bytes!("orb-cover.png");
const END_OF_JPEG: [u8; 2] = [0xff, 0xd9];

/// This much of the past tells what moves by itself.
const PAST: Duration = Duration::from_millis(1200);

pub type Picture = Arc<Vec<u8>>;

/// The latest pictures, and when they were taken.
type Past = Arc<Mutex<VecDeque<(Instant, Picture)>>>;

/// What can be seen on a screen while it is watched.
#[derive(Clone)]
pub struct View {
    pictures: watch::Receiver<Picture>,
    past: Past,
}

/// A running view of the screen. Watching ends when this is dropped.
pub struct Screen {
    view: View,
    /// Nothing while it is only remembered what was seen last.
    running: Option<(Session, Child, Stills)>,
}

impl Screen {
    pub async fn watch(screen: &WorkScreen, hand: &Hand) -> Result<Self> {
        let size = size_of(screen);
        let cover = cover(screen)?;
        let connection = zbus::Connection::session().await?;
        let (session, node) = Session::start(&connection, &screen.name)
            .await
            .context("ekran görüntüsü alınamıyor")?;
        let mut encoder = encode(node, size.1, &cover)?;
        let output = encoder.stdout.take().context("ekran okunamıyor")?;
        let (sender, mut pictures) = watch::channel(Picture::default());
        let past = Past::default();
        let has_begun = Arc::new(AtomicBool::new(false));
        let frame = Frame {
            area: screen.area,
            size,
        };
        let stills = Stills::take(hand.clone(), frame, sender.clone(), has_begun.clone());
        tokio::spawn(read_pictures(output, sender, past.clone(), has_begun));
        timeout(FIRST_PICTURE, pictures.changed())
            .await
            .context("ekran görüntüsü gelmedi")?
            .context("ekran görüntüsü kesildi")?;
        Ok(Self {
            view: View { pictures, past },
            running: Some((session, encoder, stills)),
        })
    }

    /// The sharing sign goes as well.
    pub fn rest(&mut self) {
        self.running = None;
    }

    pub fn latest(&self) -> Picture {
        self.view.pictures.borrow().clone()
    }

    pub fn view(&self) -> View {
        self.view.clone()
    }
}

impl View {
    /// To wait for what comes of an action.
    pub fn settling(&self) -> Settling {
        let past = self.past.lock().unwrap();
        let recent = past.iter().filter(|(at, _)| at.elapsed() < PAST);
        // Every other one is enough to see what moves.
        let earlier = recent.map(|(_, picture)| picture.clone()).step_by(2);
        Settling::new(self.pictures.clone(), earlier.collect())
    }
}

/// How large the pictures of a screen are.
pub fn size_of(screen: &WorkScreen) -> (u32, u32) {
    let Rect { width, height, .. } = screen.area;
    // Encoders want even sizes.
    let picture_height = (f64::from(WIDTH) * height / width / 2.0).round() as u32 * 2;
    (WIDTH, picture_height)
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
    // The desktop drops what comes too soon after the last picture, and only makes
    // up for it when something moves again. Where the orb is, something always does.
    let rate = match cover.is_empty() {
        true => String::new(),
        false => format!("! video/x-raw,max-framerate={PICTURES_PER_SECOND}/1"),
    };
    let pipeline = format!(
        "pipewiresrc path={node} always-copy=true do-timestamp=true \
         {rate} \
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

async fn read_pictures(
    mut output: ChildStdout,
    pictures: watch::Sender<Picture>,
    past: Past,
    has_begun: Arc<AtomicBool>,
) {
    let mut bytes = Vec::new();
    let mut searched = 0;
    while output.read_buf(&mut bytes).await.is_ok_and(|read| read > 0) {
        while let Some(at) = find(&bytes[searched..], END_OF_JPEG) {
            let rest = bytes.split_off(searched + at + END_OF_JPEG.len());
            let picture = std::mem::replace(&mut bytes, rest);
            has_begun.store(true, Ordering::SeqCst);
            // The same bytes mean that nothing has changed.
            if **pictures.borrow() != picture {
                let picture = Arc::new(picture);
                remember(&past, picture.clone());
                pictures.send_replace(picture);
            }
            searched = 0;
        }
        // The mark may be cut in half.
        searched = bytes.len().saturating_sub(1);
    }
}

fn remember(past: &Past, picture: Picture) {
    let mut past = past.lock().unwrap();
    past.push_back((Instant::now(), picture));
    while past.front().is_some_and(|(at, _)| at.elapsed() > PAST) {
        past.pop_front();
    }
}

fn find(bytes: &[u8], mark: [u8; 2]) -> Option<usize> {
    bytes.windows(2).position(|pair| pair == mark)
}
