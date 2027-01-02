//! Debounced WAL checkpoints.
//!
//! A write is durable as soon as it commits: `synchronous = FULL` syncs the WAL.
//! Copying the WAL into the `.db` file only matters to tools that read that file
//! alone, so it runs in the background once the writes pause, and again when the
//! process exits. If the process is killed, SQLite recovers the WAL on the next open.
//!
//! SQLite before 3.51.3 can corrupt a WAL database when a checkpoint overlaps a
//! write from another connection (the "WAL-reset" bug). [`enter`] keeps both from
//! overlapping inside this process.
use rusqlite::{Connection, OpenFlags};
use std::{
    cell::Cell,
    path::{Path, PathBuf},
    sync::{
        Condvar, Mutex, MutexGuard, Once,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

/// Pause after the last write before copying.
const QUIET: Duration = Duration::from_millis(50);
/// Longest a continuous stream of writes can postpone the copy.
const MAX_DELAY: Duration = Duration::from_secs(1);
/// Same as SQLite's busy timeout.
const GATE_TIMEOUT: Duration = Duration::from_secs(5);

/// A database with committed writes not yet copied.
struct Pending {
    path: PathBuf,
    first: Instant,
    last: Instant,
}

impl Pending {
    fn due(&self) -> Instant {
        (self.last + QUIET).min(self.first + MAX_DELAY)
    }
}

static PENDING: Mutex<Vec<Pending>> = Mutex::new(Vec::new());
static SCHEDULED: Condvar = Condvar::new();
static BUSY: Mutex<bool> = Mutex::new(false);
static FREE: Condvar = Condvar::new();

thread_local! {
    // `const` and without destructor, so it is still usable while the process exits.
    static HELD: Cell<bool> = const { Cell::new(false) };
}

/// A panic elsewhere must not stop checkpoints; the data behind these locks stays valid.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Exclusive right to write or checkpoint, released on drop.
pub(crate) struct Gate(bool);

/// Waits for the right to write.
///
/// It never blocks forever: a nested call on the same thread, or a wait longer than
/// SQLite's own timeout, continues without it and lets SQLite report `database is locked`.
pub(crate) fn enter() -> Gate {
    if HELD.get() {
        return Gate(false);
    }
    let (mut busy, _) = FREE
        .wait_timeout_while(lock(&BUSY), GATE_TIMEOUT, |busy| *busy)
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if *busy {
        return Gate(false);
    }
    *busy = true;
    HELD.set(true);
    Gate(true)
}

impl Drop for Gate {
    fn drop(&mut self) {
        if self.0 {
            HELD.set(false);
            *lock(&BUSY) = false;
            FREE.notify_one();
        }
    }
}

/// Asks for the WAL of `path` to be copied once writes pause.
pub(crate) fn schedule(path: &Path) {
    if path.as_os_str() == ":memory:" {
        return;
    }
    static START: Once = Once::new();
    static RUNNING: AtomicBool = AtomicBool::new(false);
    START.call_once(|| {
        let spawned = thread::Builder::new()
            .name("fastdata-checkpoint".into())
            .spawn(worker)
            .is_ok();
        RUNNING.store(spawned, Ordering::Release);
        // SAFETY: `at_exit` is a plain function that lives as long as the program.
        unsafe { atexit(at_exit) };
    });
    // Without a background thread, copy right away.
    if !RUNNING.load(Ordering::Acquire) {
        // Skipped without the gate: the data is already durable in the WAL.
        let gate = enter();
        if gate.0 {
            checkpoint(path);
        }
        return;
    }
    let now = Instant::now();
    let mut pending = lock(&PENDING);
    match pending.iter_mut().find(|p| p.path == path) {
        // The worker recomputes the deadline when it wakes, no need to signal.
        Some(entry) => entry.last = now,
        None => {
            pending.push(Pending {
                path: path.to_path_buf(),
                first: now,
                last: now,
            });
            SCHEDULED.notify_one();
        }
    }
}

/// Sleeps until some database is due, then copies it.
fn worker() {
    loop {
        let mut pending = lock(&PENDING);
        loop {
            let now = Instant::now();
            match pending.iter().map(Pending::due).min() {
                Some(due) if due <= now => break,
                Some(due) => {
                    pending = SCHEDULED
                        .wait_timeout(pending, due - now)
                        .unwrap_or_else(|poisoned| poisoned.into_inner())
                        .0;
                }
                None => {
                    pending = SCHEDULED
                        .wait(pending)
                        .unwrap_or_else(|poisoned| poisoned.into_inner());
                }
            }
        }
        // Writers take the gate before `PENDING`, so release it first.
        drop(pending);
        flush(false);
    }
}

/// Copies the due databases, or every pending one.
///
/// Entries are removed while the gate is held, so the exit handler cannot run
/// between removing one and copying it.
fn flush(all: bool) {
    let gate = enter();
    // Never copy while someone else may be writing. The entries stay pending and
    // the worker tries again; at exit, the next open copies them.
    if !gate.0 {
        return;
    }
    let now = Instant::now();
    let mut ready = Vec::new();
    lock(&PENDING).retain(|entry| {
        let take = all || entry.due() <= now;
        if take {
            ready.push(entry.path.clone());
        }
        !take
    });
    for path in ready {
        checkpoint(&path);
    }
}

/// Best effort: the data is already durable. A deleted database is not recreated.
fn checkpoint(path: &Path) {
    let flags = OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX;
    if let Ok(conn) = Connection::open_with_flags(path, flags) {
        // A new connection only opens the WAL once it reads; without this the
        // checkpoint silently does nothing.
        let _ = conn.query_row("PRAGMA schema_version", [], |_| Ok(()));
        let _ = conn.query_row("PRAGMA wal_checkpoint(PASSIVE)", [], |_| Ok(()));
    }
}

unsafe extern "C" {
    /// C standard library: runs `callback` when `main` returns or on `exit`.
    fn atexit(callback: extern "C" fn()) -> std::ffi::c_int;
}

extern "C" fn at_exit() {
    flush(true);
}
