//! Keeps what happened on this computer, so that it can be found out later why
//! something went wrong: whatever is logged, and the pictures the model saw.
//!
//! A thread of its own does the writing, so nobody ever waits for the disk.

use std::fs::{DirBuilder, File, OpenOptions};
use std::io::{self, Write};
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, SystemTime};

use chrono::Local;
use tracing::Level;
use tracing_subscriber::filter::Targets;
use tracing_subscriber::fmt::time::ChronoLocal;
use tracing_subscriber::{Layer, Registry, fmt};

const KEPT_FOR: Duration = Duration::from_secs(7 * 24 * 60 * 60);
/// Pictures take up nearly all of it. What is written is kept all the same.
const MOST_BYTES: u64 = 500_000_000;
const LOG: &str = "log.txt";
/// Old things are thrown away at the start, and again after this many pictures.
const PICTURES_BETWEEN_CLEANING: u32 = 200;

static JOURNAL: OnceLock<Sender<Entry>> = OnceLock::new();

enum Entry {
    Line(Vec<u8>),
    Picture { name: String, jpeg: Vec<u8> },
}

/// Starts to keep a journal in a folder, with one folder in it for each day.
pub fn open(folder: PathBuf) -> impl Layer<Registry> {
    let (sender, entries) = channel();
    std::thread::spawn(move || write(&folder, &entries));
    let _ = JOURNAL.set(sender.clone());
    fmt::layer()
        .with_ansi(false)
        .with_timer(ChronoLocal::new("%H:%M:%S%.3f".to_owned()))
        .with_writer(move || Pen(sender.clone()))
        .with_filter(Targets::new().with_target(env!("CARGO_CRATE_NAME"), Level::DEBUG))
}

/// Keeps a picture and returns the name to mention it by.
pub fn keep(jpeg: &[u8]) -> String {
    let name = Local::now().format("%H-%M-%S%.3f.jpg").to_string();
    if let Some(journal) = JOURNAL.get() {
        let (name, jpeg) = (name.clone(), jpeg.to_vec());
        let _ = journal.send(Entry::Picture { name, jpeg });
    }
    name
}

struct Pen(Sender<Entry>);

impl Write for Pen {
    fn write(&mut self, line: &[u8]) -> io::Result<usize> {
        let _ = self.0.send(Entry::Line(line.to_vec()));
        Ok(line.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn write(folder: &Path, entries: &Receiver<Entry>) {
    clean(folder, KEPT_FOR, MOST_BYTES);
    let mut pictures = 0;
    for entry in entries {
        // Doing without a journal is better than doing without the assistant.
        let _ = write_down(folder, &entry);
        if let Entry::Picture { .. } = entry {
            pictures += 1;
            if pictures % PICTURES_BETWEEN_CLEANING == 0 {
                clean(folder, KEPT_FOR, MOST_BYTES);
            }
        }
    }
}

fn write_down(folder: &Path, entry: &Entry) -> io::Result<()> {
    let today = folder.join(Local::now().format("%Y-%m-%d").to_string());
    // Others who use this computer have no business in here.
    DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&today)?;
    match entry {
        Entry::Line(line) => OpenOptions::new()
            .create(true)
            .append(true)
            .open(today.join(LOG))?
            .write_all(line),
        Entry::Picture { name, jpeg } => File::create(today.join(name))?.write_all(jpeg),
    }
}

/// Throws away what is old, and then the oldest pictures until the rest is small
/// enough.
fn clean(folder: &Path, kept_for: Duration, most_bytes: u64) {
    let days = entries_of(folder);
    let mut files: Vec<(SystemTime, u64, PathBuf)> = days
        .iter()
        .flat_map(|day| entries_of(day))
        .filter_map(|file| {
            let about = file.metadata().ok()?;
            Some((about.modified().ok()?, about.len(), file))
        })
        .collect();
    files.sort();
    let mut bytes: u64 = files.iter().map(|(_, size, _)| size).sum();
    for (written, size, file) in files {
        let is_old = written.elapsed().is_ok_and(|age| age > kept_for);
        if !is_old && (bytes <= most_bytes || file.ends_with(LOG)) {
            continue;
        }
        let _ = std::fs::remove_file(file);
        bytes -= size;
    }
    for day in days {
        // Fails when there is still something in it, as it should.
        let _ = std::fs::remove_dir(day);
    }
}

fn entries_of(folder: &Path) -> Vec<PathBuf> {
    let entries = std::fs::read_dir(folder).into_iter().flatten().flatten();
    entries.map(|entry| entry.path()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn throws_away_the_oldest_first() {
        let folder = std::env::temp_dir().join(format!("dickdive-journal-{}", std::process::id()));
        let now = SystemTime::now();
        for (day, name, age) in [
            ("1", "a", 300),
            ("2", "b", 200),
            ("2", "c", 100),
            ("2", LOG, 90),
            ("3", "d", 0),
        ] {
            std::fs::create_dir_all(folder.join(day)).unwrap();
            let mut file = File::create(folder.join(day).join(name)).unwrap();
            file.write_all(&[0; 10]).unwrap();
            file.set_modified(now - Duration::from_secs(age)).unwrap();
        }
        let left = || {
            let mut names: Vec<String> = entries_of(&folder)
                .iter()
                .flat_map(|day| entries_of(day))
                .map(|file| file.file_name().unwrap().to_string_lossy().into_owned())
                .collect();
            names.sort();
            names.concat()
        };
        clean(&folder, Duration::from_secs(250), 1000);
        assert_eq!(left(), "bcdlog.txt");
        assert!(!folder.join("1").exists());
        clean(&folder, Duration::from_secs(250), 20);
        assert_eq!(left(), "dlog.txt");
        std::fs::remove_dir_all(folder).unwrap();
    }
}
