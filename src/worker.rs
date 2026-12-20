//! Cooperative cancellation primitive and bounded worker pool.
//!
//! Explicitly separates:
//! - Stale-result discard (`SeqGuard` in `resolve.rs`, which makes late answers
//!   from uninterruptible in-shell native completion harmless), from
//! - True computation cancellation (`CancelToken`, which aborts Engine-owned
//!   filesystem enumeration cooperatively and drops superseded queued jobs).

use std::collections::VecDeque;
use std::io;
#[cfg(unix)]
use std::os::fd::{AsRawFd, OwnedFd, RawFd};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::{self, JoinHandle};

pub const DEFAULT_WORKER_THREADS: usize = 4;
pub const DEFAULT_MAX_QUEUED_JOBS: usize = 64;

/// Non-blocking self-pipe used by background worker threads to wake the
/// `poll(2)` daemon event loop immediately upon job completion.
#[cfg(unix)]
pub struct WakePipe {
    read_fd: OwnedFd,
    write_fd: Arc<OwnedFd>,
}

#[cfg(unix)]
impl WakePipe {
    pub fn new() -> io::Result<Self> {
        use std::os::fd::FromRawFd;
        let mut fds = [0 as libc::c_int; 2];
        // SAFETY: valid 2-element fd array passed to pipe(2).
        if unsafe { libc::pipe(fds.as_mut_ptr()) } < 0 {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: pipe(2) returned two fresh owned file descriptors.
        let read_fd = unsafe { OwnedFd::from_raw_fd(fds[0]) };
        let write_fd = unsafe { OwnedFd::from_raw_fd(fds[1]) };
        for fd in [read_fd.as_raw_fd(), write_fd.as_raw_fd()] {
            let flags = unsafe { libc::fcntl(fd, libc::F_GETFL) };
            if flags < 0 || unsafe { libc::fcntl(fd, libc::F_SETFL, flags | libc::O_NONBLOCK) } < 0
            {
                return Err(io::Error::last_os_error());
            }
            let fd_flags = unsafe { libc::fcntl(fd, libc::F_GETFD) };
            if fd_flags < 0
                || unsafe { libc::fcntl(fd, libc::F_SETFD, fd_flags | libc::FD_CLOEXEC) } < 0
            {
                return Err(io::Error::last_os_error());
            }
        }
        Ok(Self {
            read_fd,
            write_fd: Arc::new(write_fd),
        })
    }

    pub fn read_raw_fd(&self) -> RawFd {
        self.read_fd.as_raw_fd()
    }

    pub fn notifier(&self) -> WakeNotifier {
        WakeNotifier {
            write_fd: Arc::clone(&self.write_fd),
        }
    }

    pub fn drain(&self) {
        let mut buf = [0u8; 64];
        loop {
            // SAFETY: non-blocking read into stack buffer from owned fd.
            let n =
                unsafe { libc::read(self.read_fd.as_raw_fd(), buf.as_mut_ptr().cast(), buf.len()) };
            if n <= 0 {
                break;
            }
        }
    }
}

/// Cloneable wake handle sent to worker tasks. Holds a shared `OwnedFd` so
/// notifying can never write to a closed or reused file descriptor.
#[cfg(unix)]
#[derive(Clone)]
pub struct WakeNotifier {
    write_fd: Arc<OwnedFd>,
}

#[cfg(unix)]
impl WakeNotifier {
    pub fn notify(&self) {
        let byte = [1u8];
        // SAFETY: non-blocking 1-byte write to owned pipe write end;
        // EAGAIN/EPIPE are harmless.
        unsafe {
            libc::write(self.write_fd.as_raw_fd(), byte.as_ptr().cast(), 1);
        }
    }
}

/// Shared cooperative cancellation handle owned by a `PendingGather` or
/// background worker job.
#[derive(Debug, Default)]
pub struct CancelToken {
    cancelled: AtomicBool,
}

impl CancelToken {
    pub fn new() -> Arc<Self> {
        Arc::new(Self::default())
    }

    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::Acquire)
    }

    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::Release);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubmitError {
    QueueFull,
    ShuttingDown,
}

struct QueuedJob {
    session_id: String,
    token: Arc<CancelToken>,
    task: Box<dyn FnOnce(&CancelToken) + Send + 'static>,
}

struct PoolQueue {
    /// Round-robin session queue so one busy session cannot starve others.
    session_order: VecDeque<String>,
    per_session: std::collections::HashMap<String, VecDeque<QueuedJob>>,
    total_queued: usize,
    max_queued: usize,
    max_per_session: usize,
    shutting_down: bool,
}

impl PoolQueue {
    fn new(max_queued: usize, max_per_session: usize) -> Self {
        Self {
            session_order: VecDeque::new(),
            per_session: std::collections::HashMap::new(),
            total_queued: 0,
            max_queued: max_queued.max(1),
            max_per_session: max_per_session.max(1),
            shutting_down: false,
        }
    }

    fn push(&mut self, job: QueuedJob) -> Result<(), SubmitError> {
        if self.shutting_down {
            return Err(SubmitError::ShuttingDown);
        }
        // Per-session superseding: if this session already hit its queue cap,
        // cancel and drop its oldest queued job instead of starving other
        // sessions or consuming global capacity.
        if let Some(q) = self.per_session.get_mut(&job.session_id) {
            while q.len() >= self.max_per_session {
                if let Some(old) = q.pop_front() {
                    old.token.cancel();
                    self.total_queued = self.total_queued.saturating_sub(1);
                }
            }
        }
        if self.total_queued >= self.max_queued {
            self.prune_cancelled();
            if self.total_queued >= self.max_queued {
                return Err(SubmitError::QueueFull);
            }
        }
        let sid = job.session_id.clone();
        let entry = self.per_session.entry(sid.clone()).or_default();
        if entry.is_empty() {
            self.session_order.push_back(sid);
        }
        entry.push_back(job);
        self.total_queued += 1;
        Ok(())
    }

    fn prune_cancelled(&mut self) {
        let mut retained_sessions = VecDeque::with_capacity(self.session_order.len());
        while let Some(sid) = self.session_order.pop_front() {
            if let Some(q) = self.per_session.get_mut(&sid) {
                let before = q.len();
                q.retain(|j| !j.token.is_cancelled());
                self.total_queued = self.total_queued.saturating_sub(before - q.len());
                if q.is_empty() {
                    self.per_session.remove(&sid);
                } else {
                    retained_sessions.push_back(sid);
                }
            }
        }
        self.session_order = retained_sessions;
    }

    fn pop_fair(&mut self) -> Option<QueuedJob> {
        while let Some(sid) = self.session_order.pop_front() {
            let Some(q) = self.per_session.get_mut(&sid) else {
                continue;
            };
            while let Some(job) = q.pop_front() {
                self.total_queued = self.total_queued.saturating_sub(1);
                if job.token.is_cancelled() {
                    continue;
                }
                if q.is_empty() {
                    self.per_session.remove(&sid);
                } else {
                    // Round-robin: move this session to the back so another
                    // session gets the next worker slot.
                    self.session_order.push_back(sid);
                }
                return Some(job);
            }
            self.per_session.remove(&sid);
        }
        None
    }
}

/// Bounded worker pool with round-robin per-session fairness, backpressure,
/// and cooperative job cancellation.
pub struct WorkerPool {
    state: Arc<(Mutex<PoolQueue>, Condvar)>,
    threads: Vec<JoinHandle<()>>,
}

impl WorkerPool {
    pub fn try_new(
        num_threads: usize,
        max_queued: usize,
        max_per_session: usize,
    ) -> io::Result<Self> {
        let num_threads = num_threads.max(1);
        let state = Arc::new((
            Mutex::new(PoolQueue::new(max_queued, max_per_session)),
            Condvar::new(),
        ));
        let mut threads = Vec::with_capacity(num_threads);
        let mut last_err = None;
        for idx in 0..num_threads {
            let shared = Arc::clone(&state);
            match thread::Builder::new()
                .name(format!("zacrs-worker-{idx}"))
                .spawn(move || worker_loop(shared))
            {
                Ok(handle) => threads.push(handle),
                Err(err) => last_err = Some(err),
            }
        }
        if threads.is_empty() {
            return Err(last_err.unwrap_or_else(|| io::Error::other("no worker threads started")));
        }
        Ok(Self { state, threads })
    }

    pub fn try_default_pool() -> io::Result<Self> {
        Self::try_new(DEFAULT_WORKER_THREADS, DEFAULT_MAX_QUEUED_JOBS, 2)
    }

    pub fn submit<F>(
        &self,
        session_id: impl Into<String>,
        token: Arc<CancelToken>,
        task: F,
    ) -> Result<(), SubmitError>
    where
        F: FnOnce(&CancelToken) + Send + 'static,
    {
        let (lock, cv) = &*self.state;
        let mut queue = lock.lock().map_err(|_| SubmitError::ShuttingDown)?;
        queue.push(QueuedJob {
            session_id: session_id.into(),
            token,
            task: Box::new(task),
        })?;
        cv.notify_one();
        Ok(())
    }

    pub fn shutdown(&mut self) {
        {
            let (lock, cv) = &*self.state;
            if let Ok(mut queue) = lock.lock() {
                queue.shutting_down = true;
                for q in queue.per_session.values_mut() {
                    for job in q.drain(..) {
                        job.token.cancel();
                    }
                }
                queue.per_session.clear();
                queue.session_order.clear();
                queue.total_queued = 0;
            }
            cv.notify_all();
        }
        for handle in self.threads.drain(..) {
            let _ = handle.join();
        }
    }
}

impl Drop for WorkerPool {
    fn drop(&mut self) {
        self.shutdown();
    }
}

fn worker_loop(state: Arc<(Mutex<PoolQueue>, Condvar)>) {
    let (lock, cv) = &*state;
    loop {
        let job = {
            let mut queue = match lock.lock() {
                Ok(q) => q,
                Err(_) => return,
            };
            loop {
                if let Some(job) = queue.pop_fair() {
                    break Some(job);
                }
                if queue.shutting_down {
                    break None;
                }
                queue = match cv.wait(queue) {
                    Ok(q) => q,
                    Err(_) => return,
                };
            }
        };
        let Some(job) = job else {
            return;
        };
        if !job.token.is_cancelled() {
            let _ = catch_unwind(AssertUnwindSafe(move || (job.task)(&job.token)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicUsize;
    use std::time::{Duration, Instant};

    #[test]
    fn worker_pool_enforces_backpressure_and_round_robin_session_fairness() {
        // 1 worker thread, max 4 queued total, max 2 per session.
        let mut pool = WorkerPool::try_new(1, 4, 2).unwrap();
        let gate = Arc::new((Mutex::new(false), Condvar::new()));
        let order = Arc::new(Mutex::new(Vec::<String>::new()));

        let g = Arc::clone(&gate);
        let o = Arc::clone(&order);
        pool.submit("blocker", CancelToken::new(), move |_| {
            let (m, cv) = &*g;
            let mut open = m.lock().unwrap();
            while !*open {
                open = cv.wait(open).unwrap();
            }
            o.lock().unwrap().push("blocker".into());
        })
        .unwrap();

        thread::sleep(Duration::from_millis(20));

        // Submit 3 jobs for session A (per-session cap 2 cancels A1) and 2 for session B.
        let tok_a1 = CancelToken::new();
        let tok_a2 = CancelToken::new();
        let tok_a3 = CancelToken::new();
        let executed = Arc::new(AtomicUsize::new(0));
        for (label, tok) in [("A1", &tok_a1), ("A2", &tok_a2), ("A3", &tok_a3)] {
            let o = Arc::clone(&order);
            let ex = Arc::clone(&executed);
            pool.submit("sessA", Arc::clone(tok), move |_| {
                ex.fetch_add(1, Ordering::SeqCst);
                o.lock().unwrap().push(label.into());
            })
            .unwrap();
        }
        assert!(
            tok_a1.is_cancelled(),
            "oldest queued job of flooded session must be cancelled"
        );

        for label in ["B1", "B2"] {
            let o = Arc::clone(&order);
            pool.submit("sessB", CancelToken::new(), move |_| {
                o.lock().unwrap().push(label.into());
            })
            .unwrap();
        }

        // Queue is now at global cap 4 (A2, A3, B1, B2): session C sees QueueFull.
        let err = pool.submit("sessC", CancelToken::new(), |_| {});
        assert_eq!(err, Err(SubmitError::QueueFull));

        {
            let (m, cv) = &*gate;
            *m.lock().unwrap() = true;
            cv.notify_all();
        }
        let deadline = Instant::now() + Duration::from_secs(2);
        while order.lock().unwrap().len() < 5 && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(5));
        }
        pool.shutdown();

        let seq = order.lock().unwrap().clone();
        assert_eq!(seq, vec!["blocker", "A2", "B1", "A3", "B2"]);
        assert_eq!(executed.load(Ordering::SeqCst), 2);
    }

    #[cfg(unix)]
    #[test]
    fn wake_notifier_remains_safe_even_after_wake_pipe_drops() {
        let pipe = WakePipe::new().unwrap();
        let notifier = pipe.notifier();
        drop(pipe);
        // Must not write to a closed/reused FD or abort; EPIPE is ignored safely.
        notifier.notify();
    }
}
