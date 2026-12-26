//! Cooperative cancellation token and bounded round-robin worker pool.

use std::collections::{HashMap, VecDeque};
use std::io;
#[cfg(unix)]
use std::os::fd::{AsRawFd, RawFd};
#[cfg(unix)]
use std::os::unix::net::UnixStream;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::thread::{self, JoinHandle};
use tracing::warn;

pub const DEFAULT_WORKER_THREADS: usize = 4;
pub const DEFAULT_MAX_QUEUED_JOBS: usize = 64;

/// Upper bound on 64-byte chunks drained per `WakePipe::drain()` call so
/// continuous worker notifications cannot starve the `poll(2)` event loop.
#[cfg(unix)]
const MAX_DRAIN_CHUNKS: usize = 1024;

/// Non-blocking self-pipe backed by a `UnixStream::pair()` used by background
/// worker threads to wake the `poll(2)` daemon event loop upon job completion.
///
/// Using `UnixStream::pair()` avoids raw `pipe(2)`/`fcntl(2)` `unsafe` code
/// and inherits the standard library's atomic `SOCK_CLOEXEC`/`FD_CLOEXEC` setup.
#[cfg(unix)]
pub struct WakePipe {
    reader: UnixStream,
    writer: Arc<UnixStream>,
}

#[cfg(unix)]
impl WakePipe {
    pub fn new() -> io::Result<Self> {
        let (reader, writer) = UnixStream::pair()?;
        reader.set_nonblocking(true)?;
        writer.set_nonblocking(true)?;
        Ok(Self {
            reader,
            writer: Arc::new(writer),
        })
    }

    pub fn read_raw_fd(&self) -> RawFd {
        self.reader.as_raw_fd()
    }

    pub fn notifier(&self) -> WakeNotifier {
        WakeNotifier {
            writer: Arc::clone(&self.writer),
        }
    }

    pub fn drain(&self) {
        let mut buf = [0u8; 64];
        for _ in 0..MAX_DRAIN_CHUNKS {
            match rustix::io::retry_on_intr(|| rustix::io::read(&self.reader, &mut buf)) {
                Ok(1..) => continue,
                Ok(0) | Err(_) => break,
            }
        }
    }
}

/// Cloneable wake handle sent to worker tasks. Holds a shared `UnixStream` so
/// notifying can never write to a closed or reused file descriptor.
#[cfg(unix)]
#[derive(Clone)]
pub struct WakeNotifier {
    writer: Arc<UnixStream>,
}

#[cfg(unix)]
impl WakeNotifier {
    pub fn notify(&self) {
        let _ = rustix::io::retry_on_intr(|| rustix::io::write(&*self.writer, &[1u8]));
    }
}

/// Shared cooperative cancellation handle owned by an in-flight background
/// worker job or dialogue request.
#[derive(Debug)]
pub struct CancelToken {
    cancelled: AtomicBool,
}

impl CancelToken {
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            cancelled: AtomicBool::new(false),
        })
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
    session_id: Arc<str>,
    token: Arc<CancelToken>,
    task: Box<dyn FnOnce(&CancelToken) + Send + 'static>,
}

struct PoolQueue {
    session_order: VecDeque<Arc<str>>,
    per_session: HashMap<Arc<str>, VecDeque<QueuedJob>>,
    active: HashMap<u64, Arc<CancelToken>>,
    next_active_id: u64,
    total_queued: usize,
    max_queued: usize,
    max_per_session: usize,
    shutting_down: bool,
}

impl PoolQueue {
    fn new(max_queued: usize, max_per_session: usize) -> Self {
        let max_queued = max_queued.max(1);
        Self {
            session_order: VecDeque::new(),
            per_session: HashMap::new(),
            active: HashMap::new(),
            next_active_id: 0,
            total_queued: 0,
            max_queued,
            max_per_session: max_per_session.clamp(1, max_queued),
            shutting_down: false,
        }
    }

    /// Enqueue `job` under per-session and global bounds.
    ///
    /// Returns any evicted/pruned jobs so the caller can drop them *after*
    /// releasing the queue mutex (preventing re-entrant deadlocks or mutex
    /// poisoning from task destructors).
    fn push(&mut self, job: QueuedJob) -> Result<Vec<QueuedJob>, SubmitError> {
        if self.shutting_down {
            return Err(SubmitError::ShuttingDown);
        }
        let mut discarded = Vec::new();
        if let Some(q) = self.per_session.get_mut(&job.session_id)
            && q.len() == self.max_per_session
        {
            // Prefer reclaiming an already-cancelled job in this session's
            // queue before evicting live work.
            if extract_cancelled(q, &mut self.total_queued, &mut discarded) {
                q.push_back(job);
                self.total_queued += 1;
            } else {
                if let Some(old) = q.pop_front() {
                    old.token.cancel();
                    discarded.push(old);
                }
                q.push_back(job);
            }
            return Ok(discarded);
        }
        if self.total_queued == self.max_queued {
            self.prune_cancelled(&mut discarded);
            if self.total_queued == self.max_queued {
                return Err(SubmitError::QueueFull);
            }
        }
        let sid = Arc::clone(&job.session_id);
        if let Some(q) = self.per_session.get_mut(&sid) {
            q.push_back(job);
        } else {
            let mut q = VecDeque::new();
            q.push_back(job);
            self.per_session.insert(Arc::clone(&sid), q);
            self.session_order.push_back(sid);
        }
        self.total_queued += 1;
        Ok(discarded)
    }

    fn prune_cancelled(&mut self, discarded: &mut Vec<QueuedJob>) {
        let per_session = &mut self.per_session;
        let total_queued = &mut self.total_queued;
        self.session_order.retain(|sid| {
            let Some(q) = per_session.get_mut(sid) else {
                return false;
            };
            extract_cancelled(q, total_queued, discarded);
            if q.is_empty() {
                per_session.remove(sid);
                false
            } else {
                true
            }
        });
    }

    fn pop_fair(&mut self) -> (Option<(u64, QueuedJob)>, Vec<QueuedJob>) {
        let mut discarded = Vec::new();
        while let Some(sid) = self.session_order.pop_front() {
            let Some(mut q) = self.per_session.remove(&sid) else {
                continue;
            };
            while let Some(job) = q.pop_front() {
                self.total_queued -= 1;
                if job.token.is_cancelled() {
                    discarded.push(job);
                    continue;
                }
                if !q.is_empty() {
                    self.per_session.insert(Arc::clone(&sid), q);
                    self.session_order.push_back(sid);
                }
                let active_id = self.next_active_id;
                self.next_active_id = self.next_active_id.wrapping_add(1);
                self.active.insert(active_id, Arc::clone(&job.token));
                return (Some((active_id, job)), discarded);
            }
        }
        (None, discarded)
    }
}

/// Bounded worker pool with round-robin per-session fairness, backpressure,
/// and cooperative cancellation of both queued and in-flight jobs.
pub struct WorkerPool {
    state: Arc<(Mutex<PoolQueue>, Condvar)>,
    threads: Vec<JoinHandle<()>>,
}

impl WorkerPool {
    /// Start up to `num_threads` background workers (at least 1). If some
    /// thread spawns fail due to OS resource limits, the pool degrades to the
    /// threads that succeeded and returns `Err` only if none could start.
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
                Err(err) => {
                    warn!(worker = idx, %err, "failed to spawn worker thread");
                    last_err = Some(err);
                }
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
        session_id: impl Into<Arc<str>>,
        token: Arc<CancelToken>,
        task: F,
    ) -> Result<(), SubmitError>
    where
        F: FnOnce(&CancelToken) + Send + 'static,
    {
        let job = QueuedJob {
            session_id: session_id.into(),
            token,
            task: Box::new(task),
        };
        let (lock, cv) = &*self.state;
        let discarded = {
            let mut queue = lock.lock().map_err(|_| SubmitError::ShuttingDown)?;
            queue.push(job)?
        };
        cv.notify_one();
        // Drop evicted/pruned tasks outside the mutex to prevent re-entrant
        // deadlocks or mutex poisoning from captured destructors.
        drop_jobs_safely(discarded);
        Ok(())
    }

    pub fn shutdown(&mut self) {
        let discarded = {
            let (lock, cv) = &*self.state;
            let mut queue = lock.lock().unwrap_or_else(PoisonError::into_inner);
            queue.shutting_down = true;
            for token in queue.active.values() {
                token.cancel();
            }
            let mut discarded = Vec::with_capacity(queue.total_queued);
            for (_, mut q) in queue.per_session.drain() {
                for job in q.drain(..) {
                    job.token.cancel();
                    discarded.push(job);
                }
            }
            queue.session_order.clear();
            queue.total_queued = 0;
            drop(queue);
            cv.notify_all();
            discarded
        };
        drop_jobs_safely(discarded);
        let current = thread::current().id();
        for handle in self.threads.drain(..) {
            if handle.thread().id() != current {
                let _ = handle.join();
            }
        }
    }
}

fn extract_cancelled(
    q: &mut VecDeque<QueuedJob>,
    total_queued: &mut usize,
    discarded: &mut Vec<QueuedJob>,
) -> bool {
    let mut removed = false;
    for _ in 0..q.len() {
        if let Some(job) = q.pop_front() {
            if job.token.is_cancelled() {
                discarded.push(job);
                *total_queued -= 1;
                removed = true;
            } else {
                q.push_back(job);
            }
        }
    }
    removed
}

fn drop_jobs_safely(jobs: Vec<QueuedJob>) {
    for job in jobs {
        if let Err(payload) = catch_unwind(AssertUnwindSafe(move || drop(job))) {
            warn!("discarded worker job panicked during drop");
            let _ = catch_unwind(AssertUnwindSafe(move || drop(payload)));
        }
    }
}

impl Drop for WorkerPool {
    fn drop(&mut self) {
        self.shutdown();
    }
}

struct ActiveJobGuard {
    state: Arc<(Mutex<PoolQueue>, Condvar)>,
    active_id: u64,
}

impl Drop for ActiveJobGuard {
    fn drop(&mut self) {
        let mut queue = self.state.0.lock().unwrap_or_else(PoisonError::into_inner);
        queue.active.remove(&self.active_id);
    }
}

fn worker_loop(state: Arc<(Mutex<PoolQueue>, Condvar)>) {
    let (lock, cv) = &*state;
    loop {
        let (next_job, discarded, exit) = {
            let mut queue = match lock.lock() {
                Ok(q) => q,
                Err(_) => return,
            };
            let (job, skipped) = queue.pop_fair();
            if job.is_some() {
                (job, skipped, false)
            } else if queue.shutting_down {
                (None, skipped, true)
            } else if !skipped.is_empty() {
                // Drop skipped cancelled jobs outside the lock before sleeping.
                (None, skipped, false)
            } else {
                if cv.wait(queue).is_err() {
                    return;
                }
                (None, Vec::new(), false)
            }
        };
        drop_jobs_safely(discarded);
        if exit {
            return;
        }
        let Some((active_id, job)) = next_job else {
            continue;
        };
        let _guard = ActiveJobGuard {
            state: Arc::clone(&state),
            active_id,
        };
        let panicked = catch_unwind(AssertUnwindSafe(move || {
            let QueuedJob { token, task, .. } = job;
            if !token.is_cancelled() {
                task(&token);
            } else {
                drop(task);
            }
        }));
        if let Err(payload) = panicked {
            warn!("worker task panicked");
            // Drop panic payload inside catch_unwind so a panicking payload
            // destructor cannot terminate the worker thread.
            let _ = catch_unwind(AssertUnwindSafe(move || drop(payload)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicUsize;
    use std::sync::mpsc;
    use std::time::{Duration, Instant};

    fn wait_release_or_cancel(rx: &mpsc::Receiver<()>, tok: &CancelToken) {
        let deadline = Instant::now() + Duration::from_secs(5);
        while !tok.is_cancelled() && Instant::now() < deadline {
            if rx.recv_timeout(Duration::from_millis(5)).is_ok() {
                break;
            }
        }
    }

    #[test]
    fn worker_pool_enforces_backpressure_and_round_robin_session_fairness() {
        let mut pool = WorkerPool::try_new(1, 4, 2).unwrap();
        let (started_tx, started_rx) = mpsc::channel();
        let (release_tx, release_rx) = mpsc::channel();
        let order = Arc::new(Mutex::new(Vec::<String>::new()));

        let o = Arc::clone(&order);
        pool.submit("blocker", CancelToken::new(), move |tok| {
            let _ = started_tx.send(());
            wait_release_or_cancel(&release_rx, tok);
            o.lock().unwrap().push("blocker".into());
        })
        .unwrap();

        started_rx
            .recv_timeout(Duration::from_secs(5))
            .expect("blocker started");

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
        assert!(tok_a1.is_cancelled());

        for label in ["B1", "B2"] {
            let o = Arc::clone(&order);
            pool.submit("sessB", CancelToken::new(), move |_| {
                o.lock().unwrap().push(label.into());
            })
            .unwrap();
        }

        let err = pool.submit("sessC", CancelToken::new(), |_| {});
        assert_eq!(err, Err(SubmitError::QueueFull));

        let _ = release_tx.send(());
        pool.shutdown();
        assert_eq!(
            pool.submit("after", CancelToken::new(), |_| {}),
            Err(SubmitError::ShuttingDown)
        );

        let seq = order.lock().unwrap().clone();
        assert_eq!(seq[0], "blocker");
    }

    #[test]
    fn worker_pool_round_robin_executes_sessions_fairly() {
        let mut pool = WorkerPool::try_new(1, 4, 2).unwrap();
        let (started_tx, started_rx) = mpsc::channel();
        let (release_tx, release_rx) = mpsc::channel();
        let (done_tx, done_rx) = mpsc::channel();
        let order = Arc::new(Mutex::new(Vec::<String>::new()));

        let o = Arc::clone(&order);
        pool.submit("blocker", CancelToken::new(), move |tok| {
            let _ = started_tx.send(());
            wait_release_or_cancel(&release_rx, tok);
            o.lock().unwrap().push("blocker".into());
        })
        .unwrap();
        started_rx
            .recv_timeout(Duration::from_secs(5))
            .expect("blocker started");

        for label in ["A1", "A2"] {
            let o = Arc::clone(&order);
            pool.submit("sessA", CancelToken::new(), move |_| {
                o.lock().unwrap().push(label.into());
            })
            .unwrap();
        }
        for (idx, label) in ["B1", "B2"].into_iter().enumerate() {
            let o = Arc::clone(&order);
            let done = done_tx.clone();
            pool.submit("sessB", CancelToken::new(), move |_| {
                o.lock().unwrap().push(label.into());
                if idx == 1 {
                    let _ = done.send(());
                }
            })
            .unwrap();
        }

        let _ = release_tx.send(());
        done_rx
            .recv_timeout(Duration::from_secs(5))
            .expect("all jobs completed");
        pool.shutdown();

        assert_eq!(
            *order.lock().unwrap(),
            vec!["blocker", "A1", "B1", "A2", "B2"]
        );
    }

    #[test]
    fn pool_queue_enforces_limits_prunes_cancelled_and_clamps_bounds() {
        let clamped = PoolQueue::new(0, 0);
        assert_eq!(clamped.max_queued, 1);
        assert_eq!(clamped.max_per_session, 1);
        let over_per_session = PoolQueue::new(2, 5);
        assert_eq!(over_per_session.max_queued, 2);
        assert_eq!(over_per_session.max_per_session, 2);

        let mut q = PoolQueue::new(2, 1);
        let t1 = CancelToken::new();
        let t2 = CancelToken::new();
        q.push(QueuedJob {
            session_id: Arc::from("s1"),
            token: Arc::clone(&t1),
            task: Box::new(|_| {}),
        })
        .unwrap();
        q.push(QueuedJob {
            session_id: Arc::from("s2"),
            token: Arc::clone(&t2),
            task: Box::new(|_| {}),
        })
        .unwrap();
        assert_eq!(q.total_queued, 2);
        // Full while both jobs are live.
        assert_eq!(
            q.push(QueuedJob {
                session_id: Arc::from("s3"),
                token: CancelToken::new(),
                task: Box::new(|_| {}),
            })
            .err(),
            Some(SubmitError::QueueFull)
        );
        // Cancelling t1 lets prune_cancelled reclaim the slot for s3 without dropping s2.
        t1.cancel();
        let pruned = q
            .push(QueuedJob {
                session_id: Arc::from("s3"),
                token: CancelToken::new(),
                task: Box::new(|_| {}),
            })
            .unwrap();
        assert_eq!(pruned.len(), 1);
        assert_eq!(q.total_queued, 2);
        let (j1, d1) = q.pop_fair();
        assert!(d1.is_empty());
        assert_eq!(j1.unwrap().1.session_id.as_ref(), "s2");
        let (j2, d2) = q.pop_fair();
        assert!(d2.is_empty());
        assert_eq!(j2.unwrap().1.session_id.as_ref(), "s3");
        assert_eq!(q.total_queued, 0);
        assert!(q.pop_fair().0.is_none());
    }

    #[test]
    fn pool_queue_per_session_replacement_prefers_cancelled_and_preserves_fairness() {
        // [live A, cancelled B] at capacity drops cancelled B rather than evicting live A.
        let mut q = PoolQueue::new(4, 2);
        let tok_a = CancelToken::new();
        let tok_b = CancelToken::new();
        let tok_c = CancelToken::new();
        q.push(QueuedJob {
            session_id: Arc::from("s1"),
            token: Arc::clone(&tok_a),
            task: Box::new(|_| {}),
        })
        .unwrap();
        q.push(QueuedJob {
            session_id: Arc::from("s1"),
            token: Arc::clone(&tok_b),
            task: Box::new(|_| {}),
        })
        .unwrap();
        tok_b.cancel();
        let discarded = q
            .push(QueuedJob {
                session_id: Arc::from("s1"),
                token: Arc::clone(&tok_c),
                task: Box::new(|_| {}),
            })
            .unwrap();
        assert_eq!(discarded.len(), 1);
        assert!(!tok_a.is_cancelled());
        assert_eq!(q.total_queued, 2);

        // With max_per_session == 1 on a full queue, replacing s1's slot keeps
        // s1 ahead of s2 without duplicating session_order.
        let mut q1 = PoolQueue::new(2, 1);
        let first_s1 = CancelToken::new();
        q1.push(QueuedJob {
            session_id: Arc::from("s1"),
            token: Arc::clone(&first_s1),
            task: Box::new(|_| {}),
        })
        .unwrap();
        q1.push(QueuedJob {
            session_id: Arc::from("s2"),
            token: CancelToken::new(),
            task: Box::new(|_| {}),
        })
        .unwrap();
        for _ in 0..4 {
            let evicted = q1
                .push(QueuedJob {
                    session_id: Arc::from("s1"),
                    token: CancelToken::new(),
                    task: Box::new(|_| {}),
                })
                .unwrap();
            assert_eq!(evicted.len(), 1);
        }
        assert!(first_s1.is_cancelled());
        assert_eq!(q1.session_order.len(), 2);
        assert_eq!(q1.total_queued, 2);
        assert_eq!(q1.pop_fair().0.unwrap().1.session_id.as_ref(), "s1");
        assert_eq!(q1.pop_fair().0.unwrap().1.session_id.as_ref(), "s2");
        assert!(q1.pop_fair().0.is_none());
    }

    #[test]
    fn shutdown_cancels_in_flight_and_queued_jobs_and_joins_worker_threads() {
        let pool = WorkerPool::try_new(1, 4, 2).unwrap();
        let state = Arc::clone(&pool.state);
        let (started_tx, started_rx) = mpsc::channel();
        let worker_exited = Arc::new(AtomicBool::new(false));
        let exited = Arc::clone(&worker_exited);
        let in_flight_token = CancelToken::new();

        pool.submit("running", Arc::clone(&in_flight_token), move |tok| {
            let _ = started_tx.send(());
            let deadline = Instant::now() + Duration::from_secs(5);
            while !tok.is_cancelled() && Instant::now() < deadline {
                thread::sleep(Duration::from_millis(5));
            }
            exited.store(true, Ordering::SeqCst);
        })
        .unwrap();
        started_rx
            .recv_timeout(Duration::from_secs(5))
            .expect("in-flight job started");

        // Enqueue a second job that must be cancelled without running when dropped.
        let queued_token = CancelToken::new();
        let queued_ran = Arc::new(AtomicBool::new(false));
        let qr = Arc::clone(&queued_ran);
        pool.submit("queued", Arc::clone(&queued_token), move |_| {
            qr.store(true, Ordering::SeqCst);
        })
        .unwrap();

        drop(pool);
        assert!(state.0.lock().unwrap().shutting_down);
        assert!(in_flight_token.is_cancelled());
        assert!(queued_token.is_cancelled());
        assert!(worker_exited.load(Ordering::SeqCst));
        assert!(!queued_ran.load(Ordering::SeqCst));
        assert_eq!(state.0.lock().unwrap().total_queued, 0);
        assert!(state.0.lock().unwrap().active.is_empty());
    }

    #[test]
    fn worker_pool_survives_panics_and_drops_evicted_jobs_outside_mutex() {
        // Re-entering submit() from an evicted job's Drop must not deadlock.
        struct ReentrantDrop {
            pool: Arc<WorkerPool>,
            dropped: Arc<AtomicUsize>,
        }
        impl Drop for ReentrantDrop {
            fn drop(&mut self) {
                self.dropped.fetch_add(1, Ordering::SeqCst);
                let _ = self.pool.submit("reentrant", CancelToken::new(), |_| {});
            }
        }

        let pool = Arc::new(WorkerPool::try_new(1, 4, 1).unwrap());
        let (started_tx, started_rx) = mpsc::channel();
        let (release_tx, release_rx) = mpsc::channel();
        pool.submit("blocker", CancelToken::new(), move |tok| {
            let _ = started_tx.send(());
            wait_release_or_cancel(&release_rx, tok);
        })
        .unwrap();
        started_rx
            .recv_timeout(Duration::from_secs(5))
            .expect("blocker started");

        let dropped = Arc::new(AtomicUsize::new(0));
        let guard = ReentrantDrop {
            pool: Arc::clone(&pool),
            dropped: Arc::clone(&dropped),
        };
        pool.submit("s1", CancelToken::new(), move |_| {
            let _ = &guard;
        })
        .unwrap();
        // Second submit for s1 evicts the first and triggers ReentrantDrop outside lock.
        pool.submit("s1", CancelToken::new(), |_| {}).unwrap();
        assert_eq!(dropped.load(Ordering::SeqCst), 1);

        // Cancelled job with a panicking Drop and a panicking task must not kill worker.
        struct PanicOnDrop;
        impl Drop for PanicOnDrop {
            fn drop(&mut self) {
                panic!("drop panic on cancelled job");
            }
        }
        let cancelled = CancelToken::new();
        cancelled.cancel();
        let ran_cancelled = Arc::new(AtomicUsize::new(0));
        let rc = Arc::clone(&ran_cancelled);
        let bomb = PanicOnDrop;
        pool.submit("s_cancel", cancelled, move |_| {
            let _ = &bomb;
            rc.fetch_add(1, Ordering::SeqCst);
        })
        .unwrap();

        pool.submit("s_panic", CancelToken::new(), |_| {
            panic!("simulated worker panic");
        })
        .unwrap();

        let (done_tx, done_rx) = mpsc::channel();
        pool.submit("s_ok", CancelToken::new(), move |_| {
            let _ = done_tx.send(());
        })
        .unwrap();

        let _ = release_tx.send(());
        done_rx
            .recv_timeout(Duration::from_secs(5))
            .expect("worker thread must survive panics and run subsequent jobs");
        assert_eq!(ran_cancelled.load(Ordering::SeqCst), 0);

        // A sole cancelled job popped by an idle worker is dropped immediately
        // before the worker returns to sleep (not held across Condvar::wait).
        struct NotifyOnDrop(mpsc::Sender<()>);
        impl Drop for NotifyOnDrop {
            fn drop(&mut self) {
                let _ = self.0.send(());
            }
        }
        let (drop_tx, drop_rx) = mpsc::channel();
        let sole_cancelled = CancelToken::new();
        sole_cancelled.cancel();
        let drop_guard = NotifyOnDrop(drop_tx);
        pool.submit("sole_cancelled", sole_cancelled, move |_| {
            let _ = &drop_guard;
        })
        .unwrap();
        drop_rx
            .recv_timeout(Duration::from_millis(500))
            .expect("cancelled job must be dropped before worker sleeps");
        drop(pool);
    }

    #[test]
    fn worker_pool_try_new_clamps_zero_threads_and_default_pool_starts() {
        let mut zero_threads = WorkerPool::try_new(0, 2, 1).unwrap();
        let (tx, rx) = mpsc::channel();
        zero_threads
            .submit("s", CancelToken::new(), move |_| {
                let _ = tx.send(());
            })
            .unwrap();
        rx.recv_timeout(Duration::from_secs(5))
            .expect("zero-thread request clamped to 1 worker");
        zero_threads.shutdown();

        let mut default_pool = WorkerPool::try_default_pool().unwrap();
        default_pool.shutdown();
    }

    #[cfg(unix)]
    #[test]
    fn wake_pipe_sets_cloexec_nonblock_and_drains_all_pending_bytes() {
        let pipe = WakePipe::new().unwrap();
        let read_fd = pipe.read_raw_fd();
        let write_fd = pipe.writer.as_raw_fd();

        // Verify FD_CLOEXEC and O_NONBLOCK on both ends.
        for fd in [read_fd, write_fd] {
            // SAFETY: valid owned socket descriptor queried with F_GETFD/F_GETFL.
            let fd_flags = unsafe { libc::fcntl(fd, libc::F_GETFD) };
            assert_ne!(fd_flags & libc::FD_CLOEXEC, 0);
            let status_flags = unsafe { libc::fcntl(fd, libc::F_GETFL) };
            assert_ne!(status_flags & libc::O_NONBLOCK, 0);
        }

        let is_readable = |raw_fd: RawFd| {
            let mut pfd = libc::pollfd {
                fd: raw_fd,
                events: libc::POLLIN,
                revents: 0,
            };
            // SAFETY: single valid pollfd struct with 0ms non-blocking poll.
            unsafe { libc::poll(&mut pfd, 1, 0) > 0 && (pfd.revents & libc::POLLIN) != 0 }
        };
        assert!(!is_readable(read_fd));
        let notifier = pipe.notifier();
        // Write >64 bytes so drain() must loop past a single 64-byte read buffer.
        for _ in 0..80 {
            notifier.notify();
        }
        assert!(is_readable(read_fd));
        pipe.drain();
        assert!(!is_readable(read_fd));
        drop(pipe);
        // Notifying after the reader end closes returns EPIPE and must not block.
        notifier.notify();
    }
}
