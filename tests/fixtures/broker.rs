//! The bridge broker: the one owner, per user and machine, of every bridge that agents' sessions ask for (practice 48: a
//! limit has an owner and an end). A session's front does not start a bridge; it asks the broker, which starts one
//! per (project, server) and shares it with every session that asks for the same, under ONE machine-wide memory budget:
//! to start a bridge that does not fit, the one idle longest is ended first (a bridge in use is never ended), and when
//! nothing idle is left to end the asker is told, in words, that the budget is used. A bridge ends after it has been
//! idle; the broker itself ends when it has no bridge and nobody has asked for a while. What it holds is measured at
//! each start, each stop and each tick, written to the log (the data of limit bridge-memory) and to a status file the
//! patrol reads.
//!
//! One lock, the pool's, decides who holds what; it is never held while a bridge starts or answers (it is held for the short
//! work of choosing, ending by pid and reading /proc). A bridge
//! being started is already in the pool (counted at its declared estimate), so two starts cannot both fit on the
//! strength of an empty pool, and it is taken in use under the same lock that finds it, so an eviction cannot end a
//! bridge a request has just been routed to.
use crate::front::{Installed, Key};
use crate::languages::Table;
use crate::mcp::{Client, Failure};
use crate::proc;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant, SystemTime};

/// What the broker is told when it starts (its invocation surface, in broker_main.rs).
pub struct Settings {
    pub budget_mib: u64,
    pub idle: Duration,
    pub linger: Duration,
    pub log: PathBuf,
    pub status_file: PathBuf,
    /// Where the bridges' cargo build folders go (one per project, kept by the broker, not by any session's run).
    pub build_home: PathBuf,
}

/// A request to the broker, one JSON line: a tool call for a bridge, the status, or the end of the broker.
#[derive(Serialize, Deserialize, Debug)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum Request {
    Call {
        key: Key,
        name: String,
        arguments: Value,
    },
    Status,
    Shutdown,
}

/// The broker could not be reached, or closed the line without an answer: asking again after `ensure` is safe, because
/// nothing of the request was done.
#[derive(Debug)]
pub struct Unreachable(pub String);

impl std::fmt::Display for Unreachable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::error::Error for Unreachable {}

/// A lock that a panic elsewhere has not made useless: what it guards is only counts and times.
fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// One bridge in the pool. Its client is taken by one request at a time, and by the first one to start it; its process
/// is ended by its pid, never through the client, so that nothing waits behind a request to stop a bridge.
struct Slot {
    client: Mutex<Option<Client>>,
    pid: AtomicU32,
    started: Instant,
    last_used: Mutex<Instant>,
    in_use: AtomicUsize,
    measured: AtomicBool,
    ended: AtomicBool,
}

impl Slot {
    fn new() -> Slot {
        Slot {
            client: Mutex::new(None),
            pid: AtomicU32::new(0),
            started: Instant::now(),
            last_used: Mutex::new(Instant::now()),
            in_use: AtomicUsize::new(0),
            measured: AtomicBool::new(false),
            ended: AtomicBool::new(false),
        }
    }

    fn pid(&self) -> Option<u32> {
        Some(self.pid.load(Ordering::SeqCst)).filter(|p| *p != 0)
    }

    /// Routed to a request: in use from now, and not idle.
    fn take(&self) {
        self.in_use.fetch_add(1, Ordering::SeqCst);
        *lock(&self.last_used) = Instant::now();
    }

    fn release(&self) {
        *lock(&self.last_used) = Instant::now();
        self.in_use.fetch_sub(1, Ordering::SeqCst);
    }

    fn is_in_use(&self) -> bool {
        self.in_use.load(Ordering::SeqCst) > 0
    }
}

/// A request's hold on a slot, let go when it ends however it ends.
struct InUse<'a>(&'a Slot);

impl Drop for InUse<'_> {
    fn drop(&mut self) {
        self.0.release();
    }
}

/// One bridge as the eviction plan sees it.
#[derive(Debug, Clone)]
pub struct Held {
    pub key: Key,
    pub idle_for: Duration,
    pub in_use: bool,
    pub pss_mib: u64,
}

/// Which bridges to end so that `need_mib` more fits in `budget_mib`: the idle ones, longest idle first, only as many as
/// needed; None when even all the idle ones are not enough (the bridges in use hold the budget, or the need is more
/// than the whole budget).
pub fn plan_eviction(held: &[Held], need_mib: u64, budget_mib: u64) -> Option<Vec<Key>> {
    let mut used: u64 = held.iter().map(|h| h.pss_mib).sum();
    let mut idle: Vec<&Held> = held.iter().filter(|h| !h.in_use).collect();
    idle.sort_by_key(|h| std::cmp::Reverse(h.idle_for));
    let mut end = Vec::new();
    for h in idle {
        if used + need_mib <= budget_mib {
            break;
        }
        used -= h.pss_mib;
        end.push(h.key.clone());
    }
    (used + need_mib <= budget_mib).then_some(end)
}

pub struct Broker {
    table: Table,
    installed: Installed,
    settings: Settings,
    pool: Mutex<HashMap<Key, Arc<Slot>>>,
    last_asked: Mutex<Instant>,
    connections: AtomicUsize,
}

impl Broker {
    pub fn new(installed: Installed, settings: Settings) -> Broker {
        Broker {
            table: Table::declared(),
            installed,
            settings,
            pool: Mutex::new(HashMap::new()),
            last_asked: Mutex::new(Instant::now()),
            connections: AtomicUsize::new(0),
        }
    }

    /// A tool call for the bridge of a (project, server): started if none runs, shared if one does.
    pub fn call(&self, key: &Key, name: &str, arguments: &Value) -> Result<Value, Failure> {
        *lock(&self.last_asked) = Instant::now();
        let slot = self
            .route(key)
            .map_err(|e| Failure::Broken(anyhow::anyhow!(e)))?;
        let answer = {
            let _in_use = InUse(&slot);
            self.run_on(&slot, key, name, arguments)
        };
        if matches!(answer, Err(Failure::Broken(_))) {
            self.end(key, &slot, "broken");
        }
        answer
    }

    /// The first request on a new slot starts its bridge; the others wait behind it, outside the pool's lock.
    fn run_on(
        &self,
        slot: &Slot,
        key: &Key,
        name: &str,
        arguments: &Value,
    ) -> Result<Value, Failure> {
        let mut client = lock(&slot.client);
        if slot.ended.load(Ordering::SeqCst) {
            return Err(Failure::Broken(anyhow::anyhow!(
                "the bridge was ended while this request waited for it: ask again"
            )));
        }
        if client.is_none() {
            let started = self.start(key, slot).map_err(Failure::Broken)?;
            if slot.ended.load(Ordering::SeqCst) {
                proc::kill_group(started.child.id());
                return Err(Failure::Broken(anyhow::anyhow!(
                    "the broker ended while the bridge started"
                )));
            }
            *client = Some(started);
        }
        client.as_mut().expect("started above").request(
            "tools/call",
            json!({"name": name, "arguments": arguments}),
            Duration::from_secs(300),
        )
    }

    /// The slot of a key, taken for one request: the running one, or a new one that fits the budget (one whose bridge
    /// died is replaced). The one place that decides who holds what.
    fn route(&self, key: &Key) -> Result<Arc<Slot>, String> {
        let mut pool = lock(&self.pool);
        if let Some(slot) = pool.get(key).cloned() {
            if slot.pid().is_none_or(proc::alive) {
                slot.take();
                return Ok(slot);
            }
            pool.remove(key);
            self.stop_slot(key, &slot, "found dead");
        }
        let need = self
            .table
            .servers
            .get(&key.server)
            .map(|s| s.memory_mib)
            .ok_or_else(|| format!("the table has no server '{}'", key.server))?;
        if !self.installed.servers.contains_key(&key.server) {
            return Err(format!("the server {} is not installed", key.server));
        }
        if need > self.settings.budget_mib {
            return Err(format!(
                "The {} server needs about {need} MiB, more than the machine's whole budget for bridges ({} MiB): raise RUST_IDE_BROKER_MEMORY_MIB.",
                key.server, self.settings.budget_mib
            ));
        }
        let held = self.held(&pool);
        let Some(evict) = plan_eviction(&held, need, self.settings.budget_mib) else {
            let used: u64 = held.iter().map(|h| h.pss_mib).sum();
            return Err(format!(
                "The machine's budget for bridges ({} MiB) is used by bridges in use ({used} MiB): the {} server for {} needs about {need} MiB. Try again when one is idle.",
                self.settings.budget_mib,
                key.server,
                key.root.display()
            ));
        };
        for k in evict {
            if let Some(slot) = pool.remove(&k) {
                self.stop_slot(&k, &slot, "ended for the budget");
            }
        }
        let slot = Arc::new(Slot::new());
        slot.take();
        pool.insert(key.clone(), slot.clone());
        Ok(slot)
    }

    /// Each bridge with what it counts for now.
    fn held(&self, pool: &HashMap<Key, Arc<Slot>>) -> Vec<Held> {
        pool.iter()
            .map(|(key, slot)| Held {
                key: key.clone(),
                idle_for: lock(&slot.last_used).elapsed(),
                in_use: slot.is_in_use(),
                pss_mib: self.counted(key, slot, self.pss_mib(slot)),
            })
            .collect()
    }

    fn pss_mib(&self, slot: &Slot) -> u64 {
        slot.pid()
            .map_or(0, |pid| proc::family_memory(pid).1 / 1024)
    }

    /// What a bridge counts for against the budget: what it holds now, but at least its declared estimate while it is
    /// still starting or loading (a young rust-analyzer holds a fraction of what it will), so that two cannot both be
    /// let in on the strength of how little each holds in its first seconds.
    fn counted(&self, key: &Key, slot: &Slot, now_mib: u64) -> u64 {
        if slot.pid().is_none() || slot.started.elapsed() < Duration::from_secs(120) {
            now_mib.max(
                self.table
                    .servers
                    .get(&key.server)
                    .map_or(0, |s| s.memory_mib),
            )
        } else {
            now_mib
        }
    }

    fn start(&self, key: &Key, slot: &Slot) -> anyhow::Result<Client> {
        let wrapper = self
            .installed
            .servers
            .get(&key.server)
            .ok_or_else(|| anyhow::anyhow!("the server {} is not installed", key.server))?;
        let mut command = Command::new(&self.installed.mcp_language_server);
        command
            .arg("--workspace")
            .arg(&key.root)
            .arg("--lsp")
            .arg(wrapper)
            .current_dir(&key.root)
            .env(
                "CARGO_TARGET_DIR",
                crate::front::target_dir(&self.settings.build_home, "bridge", &key.root),
            );
        Client::start(command, Duration::from_secs(120), |pid| {
            slot.pid.store(pid, Ordering::SeqCst)
        })
    }

    /// Ends a bridge by its process group, once: the answer waiting on it gets the end of its output.
    fn stop_slot(&self, key: &Key, slot: &Slot, why: &str) {
        if slot.ended.swap(true, Ordering::SeqCst) {
            return;
        }
        if let Some(pid) = slot.pid() {
            record(&self.settings.log, key, pid, why);
            proc::kill_group(pid);
        }
    }

    /// Ends the bridge a request found broken, unless the pool already holds another in its place.
    fn end(&self, key: &Key, slot: &Arc<Slot>, why: &str) {
        let mut pool = lock(&self.pool);
        if pool.get(key).is_some_and(|s| Arc::ptr_eq(s, slot)) {
            pool.remove(key);
        }
        drop(pool);
        self.stop_slot(key, slot, why);
    }

    /// Housekeeping: record a young bridge's memory once, end the idle ones, write the status file.
    pub fn tick(&self) {
        let (ended, kept): (Vec<_>, Vec<_>) = {
            let mut pool = lock(&self.pool);
            let idle: Vec<Key> = pool
                .iter()
                .filter(|(_, s)| {
                    !s.is_in_use() && lock(&s.last_used).elapsed() > self.settings.idle
                })
                .map(|(k, _)| k.clone())
                .collect();
            let ended = idle
                .into_iter()
                .filter_map(|k| pool.remove(&k).map(|s| (k, s)))
                .collect();
            let kept = pool.iter().map(|(k, s)| (k.clone(), s.clone())).collect();
            (ended, kept)
        };
        for (key, slot) in &ended {
            self.stop_slot(key, slot, "stopped idle");
        }
        for (key, slot) in &kept {
            if let Some(pid) = slot.pid() {
                if slot.started.elapsed() > Duration::from_secs(20)
                    && !slot.measured.swap(true, Ordering::SeqCst)
                {
                    record(&self.settings.log, key, pid, "after start");
                }
            }
        }
        self.write_status(&kept);
    }

    /// The status file, replaced whole (a reader never sees half of it).
    fn write_status(&self, kept: &[(Key, Arc<Slot>)]) {
        let text = serde_json::to_string_pretty(&self.status_of(kept)).unwrap_or_default();
        let temporary = self
            .settings
            .status_file
            .with_extension(format!("json.{}.tmp", std::process::id()));
        if std::fs::write(&temporary, text)
            .and_then(|()| std::fs::rename(&temporary, &self.settings.status_file))
            .is_err()
        {
            eprintln!(
                "rust-ide-broker: the status file {} could not be written",
                self.settings.status_file.display()
            );
        }
    }

    fn snapshot(&self) -> Vec<(Key, Arc<Slot>)> {
        lock(&self.pool)
            .iter()
            .map(|(k, s)| (k.clone(), s.clone()))
            .collect()
    }

    /// What the broker holds now: the budget, what is used, and each bridge (the patrol's measure).
    pub fn status(&self) -> Value {
        self.status_of(&self.snapshot())
    }

    fn status_of(&self, bridges: &[(Key, Arc<Slot>)]) -> Value {
        let mut used = 0;
        let list: Vec<Value> = bridges
            .iter()
            .map(|(key, slot)| {
                let (peak, pss, processes) = slot.pid().map_or((0, 0, 0), |pid| {
                    let (peak, pss, processes, _) = proc::family_memory(pid);
                    (peak, pss, processes)
                });
                used += self.counted(key, slot, pss / 1024);
                json!({"root": key.root, "server": key.server, "pid": slot.pid(), "in_use": slot.is_in_use(),
                       "idle_seconds": lock(&slot.last_used).elapsed().as_secs(), "age_seconds": slot.started.elapsed().as_secs(),
                       "peak_resident_mib": peak / 1024, "proportional_mib": pss / 1024, "processes": processes})
            })
            .collect();
        json!({"running": true, "broker_pid": std::process::id(), "budget_mib": self.settings.budget_mib, "used_mib": used, "bridges": list})
    }

    /// Ends every bridge (with the memory of each recorded) and says in the status file that none is held.
    pub fn shutdown(&self) {
        let all: Vec<(Key, Arc<Slot>)> = lock(&self.pool).drain().collect();
        for (key, slot) in &all {
            self.stop_slot(key, slot, "broker ended");
        }
        self.write_status(&[]);
    }

    /// Whether the broker has had no bridge, no connection and no asker for as long as it lingers.
    pub fn has_lingered(&self) -> bool {
        lock(&self.pool).is_empty()
            && self.connections.load(Ordering::SeqCst) == 0
            && lock(&self.last_asked).elapsed() > self.settings.linger
    }

    /// A connection was accepted: the broker is asked, and does not end while it is open.
    fn opened(&self) {
        *lock(&self.last_asked) = Instant::now();
        self.connections.fetch_add(1, Ordering::SeqCst);
    }

    fn closed(&self) {
        *lock(&self.last_asked) = Instant::now();
        self.connections.fetch_sub(1, Ordering::SeqCst);
    }

    /// One request, answered.
    pub fn handle(&self, request: Request) -> Value {
        match request {
            Request::Call {
                key,
                name,
                arguments,
            } => match self.call(&key, &name, &arguments) {
                Ok(result) => json!({"ok": result}),
                Err(e) => json!({"error": e.to_string()}),
            },
            Request::Status => json!({"ok": self.status()}),
            Request::Shutdown => {
                self.shutdown();
                json!({"ok": "ended"})
            }
        }
    }
}

/// What one server held, a line of the memory log (the data of limit bridge-memory).
pub fn memory_line(
    key: &Key,
    peak_kb: u64,
    pss_kb: u64,
    processes: usize,
    why: &str,
    day: &str,
) -> String {
    json!({"day": day, "root": key.root, "server": key.server, "why": why, "peak_resident_mib": peak_kb / 1024, "proportional_mib": pss_kb / 1024, "processes": processes}).to_string()
}

/// The civil day (UTC) of a count of days since 1970-01-01 (Howard Hinnant's algorithm), as `YYYY-MM-DD`.
pub fn civil_day(days: i64) -> String {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}")
}

fn today() -> String {
    let seconds = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    civil_day(i64::try_from(seconds / 86_400).unwrap_or(0))
}

/// A line of the log: written whole in one write, so lines never merge. Three lines at most per bridge's life; the log is
/// small and nothing rotates it.
fn record(log: &Path, key: &Key, pid: u32, why: &str) {
    let (peak, pss, processes, _) = proc::family_memory(pid);
    if processes == 0 {
        return;
    }
    if let Some(parent) = log.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(log)
    {
        let line = format!(
            "{}\n",
            memory_line(key, peak, pss, processes, why, &today())
        );
        let _ = file.write_all(line.as_bytes());
    }
}

/// The folder of a socket, made for the user alone (nobody else may connect and have the user's files edited).
fn private_folder(socket: &Path) -> anyhow::Result<()> {
    if let Some(parent) = socket.parent() {
        std::fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(parent)?;
    }
    Ok(())
}

/// Serves the socket until the broker has lingered with nothing to hold or is told to end. The socket's owner is the one
/// that holds the lock beside it: a second broker finds the lock held and ends at once, and only the owner removes the
/// socket.
pub fn serve(broker: Arc<Broker>, socket: &Path) -> anyhow::Result<()> {
    private_folder(socket)?;
    let owner = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(socket.with_extension("lock"))?;
    if owner.try_lock().is_err() {
        return Ok(());
    }
    let _ = std::fs::remove_file(socket);
    let listener = UnixListener::bind(socket)?;
    std::fs::set_permissions(socket, std::fs::Permissions::from_mode(0o600))?;
    let done = Arc::new(AtomicBool::new(false));
    {
        let (broker, done) = (broker.clone(), done.clone());
        std::thread::spawn(move || loop {
            std::thread::sleep(Duration::from_secs(5));
            broker.tick();
            if done.load(Ordering::SeqCst) || broker.has_lingered() {
                done.store(true, Ordering::SeqCst);
                return;
            }
        });
    }
    listener.set_nonblocking(true)?;
    while !done.load(Ordering::SeqCst) {
        match listener.accept() {
            Ok((stream, _)) => {
                broker.opened();
                let (broker, done) = (broker.clone(), done.clone());
                std::thread::spawn(move || {
                    let _open = Open(&broker);
                    if serve_one(&broker, stream) {
                        done.store(true, Ordering::SeqCst);
                    }
                });
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(50))
            }
            Err(e) => return Err(e.into()),
        }
    }
    broker.shutdown();
    // the answers on their way out are written before the process ends
    let waited = Instant::now();
    while broker.connections.load(Ordering::SeqCst) > 0 && waited.elapsed() < Duration::from_secs(5)
    {
        std::thread::sleep(Duration::from_millis(50));
    }
    let _ = std::fs::remove_file(socket);
    Ok(())
}

/// A connection's hold on the broker, let go when its thread ends however it ends.
struct Open<'a>(&'a Broker);

impl Drop for Open<'_> {
    fn drop(&mut self) {
        self.0.closed();
    }
}

/// The longest request line a connection may send.
const LINE_LIMIT: u64 = 1 << 20;

/// One connection: one request line, one answer line. True when the request was the broker's end.
fn serve_one(broker: &Broker, stream: UnixStream) -> bool {
    let _ = stream.set_nonblocking(false);
    let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(10)));
    let Ok(read) = stream.try_clone() else {
        return false;
    };
    let mut line = String::new();
    if BufReader::new(read.take(LINE_LIMIT))
        .read_line(&mut line)
        .is_err()
    {
        return false;
    }
    let (answer, ending) = match serde_json::from_str::<Request>(&line) {
        Ok(request) => {
            let ending = matches!(request, Request::Shutdown);
            (broker.handle(request), ending)
        }
        Err(e) => (json!({"error": format!("not a request: {e}")}), false),
    };
    let mut stream = stream;
    let _ = writeln!(stream, "{answer}");
    ending
}

/// Asks the broker one thing; its `ok`, or the text of its `error`. A broker that cannot be reached, or closes the line
/// with no answer, is an `Unreachable` error only when it could not be connected to: nothing was sent then.
pub fn ask(socket: &Path, request: &Request, wait: Duration) -> anyhow::Result<Value> {
    let unreachable = |what: &str, e: std::io::Error| {
        anyhow::Error::new(Unreachable(format!(
            "the bridge broker at {}: {what}: {e}",
            socket.display()
        )))
    };
    let mut stream = UnixStream::connect(socket).map_err(|e| unreachable("cannot connect", e))?;
    stream.set_read_timeout(Some(wait))?;
    writeln!(stream, "{}", serde_json::to_string(request)?).map_err(|e| {
        anyhow::anyhow!(
            "the bridge broker at {} could not be written to: {e}",
            socket.display()
        )
    })?;
    let mut line = String::new();
    BufReader::new(stream).read_line(&mut line)?;
    if line.is_empty() {
        return Err(anyhow::anyhow!(
            "the bridge broker at {} closed the line without an answer: whether the call was done is not known, so it is not repeated",
            socket.display()
        ));
    }
    let answer: Value = serde_json::from_str(&line)?;
    match answer.get("ok") {
        Some(ok) => Ok(ok.clone()),
        None => Err(anyhow::anyhow!(
            "{}",
            answer["error"]
                .as_str()
                .unwrap_or("the broker gave no answer")
        )),
    }
}

/// Asks, and once more after `ensure` when the broker was gone between the two.
pub fn ask_ensured(
    socket: &Path,
    broker: &Path,
    request: &Request,
    wait: Duration,
) -> anyhow::Result<Value> {
    ensure(socket, broker)?;
    match ask(socket, request, wait) {
        Err(e) if e.downcast_ref::<Unreachable>().is_some() => {
            ensure(socket, broker)?;
            ask(socket, request, wait)
        }
        other => other,
    }
}

/// Connects to the broker, starting it (detached, in no session's group) when none answers. Its own words go to a log
/// beside the socket, which a failure to come up names.
pub fn ensure(socket: &Path, broker: &Path) -> anyhow::Result<()> {
    if UnixStream::connect(socket).is_ok() {
        return Ok(());
    }
    use std::os::unix::process::CommandExt;
    use std::process::Stdio;
    private_folder(socket)?;
    let log_path = socket.with_extension("log");
    let log = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&log_path)?;
    let mut child = Command::new(broker)
        .process_group(0)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(log)
        .spawn()?;
    let began = Instant::now();
    while began.elapsed() < Duration::from_secs(10) {
        if UnixStream::connect(socket).is_ok() {
            // the broker is a child of this process until it ends: collect it then, not as a zombie
            std::thread::spawn(move || {
                let _ = child.wait();
            });
            return Ok(());
        }
        if let Ok(Some(status)) = child.try_wait() {
            if status.success() {
                // it found another broker owning the socket, which is about to answer
                std::thread::sleep(Duration::from_millis(100));
                continue;
            }
            anyhow::bail!(
                "the bridge broker ended with {status} before it answered; its words are in {}",
                log_path.display()
            );
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    anyhow::bail!(
        "the bridge broker did not come up at {}; its words are in {}",
        socket.display(),
        log_path.display()
    )
}

/// Where the broker listens: the given path, else the user's runtime directory (which only the user can write); a front
/// and the broker ask the same function. No other place is guessed: a shared folder is not safe for this socket.
pub fn default_socket(given: Option<&str>, runtime: Option<&str>) -> anyhow::Result<PathBuf> {
    if let Some(path) = given.filter(|p| !p.is_empty()) {
        return Ok(PathBuf::from(path));
    }
    let runtime = runtime.filter(|d| !d.is_empty()).ok_or_else(|| {
        anyhow::anyhow!(
            "no place for the broker's socket: XDG_RUNTIME_DIR is not set; set RUST_IDE_BROKER_SOCKET"
        )
    })?;
    Ok(PathBuf::from(runtime).join("rust-ide-one/broker.sock"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn held(root: &str, idle_s: u64, in_use: bool, pss: u64) -> Held {
        Held {
            key: Key {
                root: PathBuf::from(root),
                server: "rust-analyzer".into(),
            },
            idle_for: Duration::from_secs(idle_s),
            in_use,
            pss_mib: pss,
        }
    }

    #[test]
    fn what_fits_ends_nothing() {
        let h = [held("/a", 100, false, 1500)];
        assert_eq!(plan_eviction(&h, 2000, 8000), Some(vec![]));
    }

    #[test]
    fn the_bridge_idle_longest_goes_first_and_only_as_many_as_needed() {
        let h = [
            held("/a", 100, false, 2000),
            held("/b", 900, false, 2000),
            held("/c", 500, false, 2000),
            held("/d", 5, false, 2000),
        ];
        let end = plan_eviction(&h, 2000, 8000).expect("makes room");
        assert_eq!(
            end.iter()
                .map(|k| k.root.display().to_string())
                .collect::<Vec<_>>(),
            ["/b"]
        );
        let two = plan_eviction(&h, 4000, 8000).expect("makes room");
        assert_eq!(
            two.iter()
                .map(|k| k.root.display().to_string())
                .collect::<Vec<_>>(),
            ["/b", "/c"]
        );
    }

    #[test]
    fn a_bridge_in_use_is_never_ended_and_the_budget_can_be_full_of_them() {
        let h = [held("/a", 900, true, 4000), held("/b", 800, true, 4000)];
        assert_eq!(plan_eviction(&h, 2000, 8000), None, "nothing idle to end");
        let mixed = [held("/a", 900, true, 4000), held("/b", 800, false, 4000)];
        let end = plan_eviction(&mixed, 2000, 8000).expect("the idle one goes");
        assert_eq!(end.len(), 1);
        assert_eq!(end[0].root, PathBuf::from("/b"));
    }

    #[test]
    fn a_request_is_a_line_of_json_that_reads_back() {
        let r = Request::Call {
            key: Key {
                root: PathBuf::from("/w"),
                server: "nil".into(),
            },
            name: "hover".into(),
            arguments: json!({"filePath": "/w/x.nix"}),
        };
        let line = serde_json::to_string(&r).expect("json");
        assert!(line.contains(r#""op":"call""#), "{line}");
        assert!(matches!(
            serde_json::from_str::<Request>(&line),
            Ok(Request::Call { .. })
        ));
        assert!(matches!(
            serde_json::from_str::<Request>(r#"{"op":"status"}"#),
            Ok(Request::Status)
        ));
        assert!(serde_json::from_str::<Request>(r#"{"op":"nothing"}"#).is_err());
    }

    #[test]
    fn a_memory_line_says_what_was_held_by_which_server_and_when() {
        let line = memory_line(
            &Key {
                root: PathBuf::from("/w"),
                server: "tombi".into(),
            },
            2048 * 1024,
            1024 * 1024,
            4,
            "after start",
            "2026-12-03",
        );
        let v: Value = serde_json::from_str(&line).expect("JSON");
        assert_eq!(
            (
                v["peak_resident_mib"].clone(),
                v["proportional_mib"].clone(),
                v["processes"].clone()
            ),
            (json!(2048), json!(1024), json!(4))
        );
        assert_eq!(
            (v["day"].as_str(), v["server"].as_str()),
            (Some("2026-12-03"), Some("tombi"))
        );
    }

    #[test]
    fn a_need_over_the_whole_budget_is_refused_even_with_nothing_held() {
        assert_eq!(plan_eviction(&[], 9000, 8000), None);
    }

    #[test]
    fn the_day_is_the_civil_day_of_the_days_counted() {
        assert_eq!(civil_day(0), "1970-01-01");
        assert_eq!(civil_day(20_790), "2026-12-03");
        assert_eq!(civil_day(19_782), "2024-02-29");
    }

    #[test]
    fn the_socket_is_the_given_one_or_in_the_runtime_directory_and_nowhere_else() {
        assert_eq!(
            default_socket(Some("/s/b.sock"), Some("/run/user/1")).expect("given"),
            PathBuf::from("/s/b.sock")
        );
        assert_eq!(
            default_socket(None, Some("/run/user/1")).expect("runtime"),
            PathBuf::from("/run/user/1/rust-ide-one/broker.sock")
        );
        assert!(default_socket(None, None).is_err());
        assert!(default_socket(Some(""), Some("")).is_err());
    }
}
