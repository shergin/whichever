//! A method that takes `self: Rc<Self>` or `self: Arc<Self>` is forwarded
//! to a variant or a field marked `#[dispatch(deref, clone)]`: the value is
//! matched through its pointer, and the payload is handed a clone of its
//! own pointer. The callee counts two owners, the clone and the holder's.

use std::rc::Rc;
use std::sync::Arc;

#[whichever::dispatchable]
pub trait Service {
    fn name(&self) -> &'static str;
    fn spawn(self: Arc<Self>) -> (&'static str, usize);
    fn spawn_with(self: Arc<Self>, times: u32, label: &str) -> String;
}

pub struct Worker;
pub struct Sleeper;

impl Service for Worker {
    fn name(&self) -> &'static str {
        "worker"
    }
    fn spawn(self: Arc<Self>) -> (&'static str, usize) {
        ("worker", Arc::strong_count(&self))
    }
    fn spawn_with(self: Arc<Self>, times: u32, label: &str) -> String {
        format!(
            "{label} worker x{times}, {} owners",
            Arc::strong_count(&self)
        )
    }
}

impl Service for Sleeper {
    fn name(&self) -> &'static str {
        "sleeper"
    }
    fn spawn(self: Arc<Self>) -> (&'static str, usize) {
        ("sleeper", Arc::strong_count(&self))
    }
    fn spawn_with(self: Arc<Self>, times: u32, label: &str) -> String {
        format!(
            "{label} sleeper x{times}, {} owners",
            Arc::strong_count(&self)
        )
    }
}

#[whichever::dispatch(Service)]
pub struct Wrapper {
    #[dispatch(deref, clone)]
    inner: Arc<Worker>,
    pub label: &'static str,
}

#[test]
fn a_struct_hands_its_field_a_clone_of_the_arc() {
    let wrapper = Arc::new(Wrapper {
        inner: Arc::new(Worker),
        label: "kept",
    });
    assert_eq!(wrapper.name(), "worker");
    assert_eq!(Arc::clone(&wrapper).spawn(), ("worker", 2));
    assert_eq!(
        Arc::clone(&wrapper).spawn_with(3, "first"),
        "first worker x3, 2 owners"
    );
    // The clone is dropped with the call, and the subject's pointer is
    // left as it was.
    assert_eq!(Arc::strong_count(&wrapper.inner), 1);
    assert_eq!(Arc::strong_count(&wrapper), 1);
    assert_eq!(wrapper.label, "kept");
}

#[whichever::dispatch(Service)]
pub enum Pool {
    #[dispatch(deref, clone)]
    Worker(Arc<Worker>),
    #[dispatch(deref, clone)]
    Sleeper(Arc<Sleeper>),
    #[cfg(any())]
    #[dispatch(deref, clone)]
    Gone(Arc<Worker>),
}

#[test]
fn an_enum_hands_each_variant_a_clone_of_its_arc() {
    let worker = Arc::new(Pool::Worker(Arc::new(Worker)));
    let sleeper = Arc::new(Pool::from(Arc::new(Sleeper)));
    assert_eq!(Arc::clone(&worker).spawn(), ("worker", 2));
    assert_eq!(Arc::clone(&sleeper).spawn(), ("sleeper", 2));
    assert_eq!(sleeper.spawn_with(1, "last"), "last sleeper x1, 2 owners");
    assert_eq!(worker.name(), "worker");
}

#[test]
fn the_callee_counts_every_other_owner_of_the_payload() {
    let shared = Arc::new(Worker);
    let pool = Arc::new(Pool::Worker(Arc::clone(&shared)));
    assert_eq!(
        Arc::clone(&pool).spawn(),
        ("worker", 3),
        "the test's own, the variant's and the clone"
    );
    assert_eq!(Arc::strong_count(&shared), 2);
}

/// A trait object behind the pointer: `self: Arc<Self>` is a receiver a
/// trait object is called through, and the clone is handed to it.
#[whichever::dispatch(Service)]
pub struct Erased {
    #[dispatch(deref, clone)]
    inner: Arc<dyn Service + Send + Sync>,
}

#[test]
fn a_trait_object_behind_the_arc_is_handed_the_clone() {
    let erased = Arc::new(Erased {
        inner: Arc::new(Sleeper),
    });
    assert_eq!(erased.name(), "sleeper");
    assert_eq!(Arc::clone(&erased).spawn(), ("sleeper", 2));
    assert_eq!(
        erased.spawn_with(2, "erased"),
        "erased sleeper x2, 2 owners"
    );
}

#[whichever::dispatchable]
pub trait Local {
    fn run(self: Rc<Self>) -> usize;
}

pub struct Task;

impl Local for Task {
    fn run(self: Rc<Self>) -> usize {
        Rc::strong_count(&self)
    }
}

#[whichever::dispatch(Local)]
pub struct Scheduled(#[dispatch(deref, clone)] Rc<Task>);

#[test]
fn a_struct_hands_its_field_a_clone_of_the_rc() {
    let scheduled = Rc::new(Scheduled(Rc::new(Task)));
    assert_eq!(Rc::clone(&scheduled).run(), 2);
    assert_eq!(Rc::strong_count(&scheduled.0), 1);
}

/// A partial impl block forwards the method its `forward(..)` lists and
/// writes the rest.
pub mod listed_in_a_block {
    use std::sync::Arc;

    use super::{Service, Worker};

    #[whichever::dispatch]
    pub struct Logged {
        #[dispatch(deref, clone)]
        inner: Arc<Worker>,
    }

    #[whichever::dispatch(forward(spawn, spawn_with))]
    impl Service for Logged {
        fn name(&self) -> &'static str {
            "logged"
        }
    }

    #[test]
    fn the_listed_methods_are_handed_the_clone() {
        let logged = Arc::new(Logged {
            inner: Arc::new(Worker),
        });
        assert_eq!(logged.name(), "logged");
        assert_eq!(Arc::clone(&logged).spawn(), ("worker", 2));
        assert_eq!(logged.spawn_with(4, "listed"), "listed worker x4, 2 owners");
    }
}

/// An inherent method under `#[dispatch(*)]` is handed the clone too.
pub mod inherent {
    use std::rc::Rc;
    use std::sync::Arc;

    pub struct Counter(pub u32);
    pub struct Gauge(pub u32);

    impl Counter {
        pub fn report(self: Arc<Self>, scale: u32) -> (u32, usize) {
            (self.0 * scale, Arc::strong_count(&self))
        }
        pub fn local(self: Rc<Self>) -> usize {
            Rc::strong_count(&self)
        }
    }

    impl Gauge {
        pub fn report(self: Arc<Self>, scale: u32) -> (u32, usize) {
            (self.0 + scale, Arc::strong_count(&self))
        }
    }

    #[whichever::dispatch]
    pub enum Metric {
        #[dispatch(deref, clone)]
        Counter(Arc<Counter>),
        #[dispatch(deref, clone)]
        Gauge(Arc<Gauge>),
    }

    #[whichever::dispatch]
    impl Metric {
        #[dispatch(*)]
        pub fn report(self: Arc<Self>, scale: u32) -> (u32, usize);
    }

    #[test]
    fn every_variant_is_handed_the_clone() {
        let counter = Arc::new(Metric::Counter(Arc::new(Counter(2))));
        let gauge = Arc::new(Metric::Gauge(Arc::new(Gauge(2))));
        assert_eq!(counter.report(10), (20, 2));
        assert_eq!(gauge.report(10), (12, 2));
    }

    #[whichever::dispatch]
    pub struct Local {
        #[dispatch(deref, clone)]
        counter: Rc<Counter>,
    }

    #[whichever::dispatch]
    impl Local {
        #[dispatch(*)]
        pub fn local(self: Rc<Self>) -> usize;
    }

    #[test]
    fn a_structs_field_is_handed_the_clone() {
        let local = Rc::new(Local {
            counter: Rc::new(Counter(1)),
        });
        assert_eq!(local.local(), 2);
    }

    /// A method with arms of its own under `*` keeps its `match`, which
    /// looks at the value through the pointer as the forwarding does.
    #[whichever::dispatch]
    impl Metric {
        #[dispatch(*)]
        pub fn scaled(self: Arc<Self>, scale: u32) -> u32 {
            match self {
                Self::Gauge(gauge) => gauge.0 * scale,
            }
        }
    }

    impl Counter {
        pub fn scaled(self: Arc<Self>, scale: u32) -> u32 {
            self.0 + scale
        }
    }

    #[test]
    fn an_arm_of_the_methods_own_stands_beside_the_forwarded_one() {
        let counter = Arc::new(Metric::Counter(Arc::new(Counter(2))));
        let gauge = Arc::new(Metric::Gauge(Arc::new(Gauge(2))));
        assert_eq!(counter.scaled(10), 12);
        assert_eq!(gauge.scaled(10), 20);
    }
}

/// A flag a `Drop` guard raises, and a future that is pending once, so
/// that a call can be watched while it runs.
pub mod watched {
    use std::future::Future;
    use std::pin::Pin;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;
    use std::task::{Context, Poll};

    /// Raises its flag when it is dropped.
    pub struct Guard(pub Arc<AtomicBool>);

    impl Drop for Guard {
        fn drop(&mut self) {
            self.0.store(true, Ordering::SeqCst);
        }
    }

    /// Returns whether `flag` is raised.
    pub fn raised(flag: &AtomicBool) -> bool {
        flag.load(Ordering::SeqCst)
    }

    /// A future that is pending once and then ready.
    pub struct YieldOnce(pub bool);

    impl Future for YieldOnce {
        type Output = ();
        fn poll(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<()> {
            if self.0 {
                return Poll::Ready(());
            }
            self.0 = true;
            context.waker().wake_by_ref();
            Poll::Pending
        }
    }
}

/// `#[async_trait]` above `#[dispatchable]`: the payload's boxed future is
/// forwarded inside a future of its own, which holds the subject's pointer
/// until the forwarded call completes, as an `async fn` written by hand
/// under `#[async_trait]` does.
pub mod under_async_trait {
    use std::sync::atomic::AtomicBool;
    use std::sync::Arc;

    use async_trait::async_trait;

    use super::watched::{raised, Guard, YieldOnce};

    #[async_trait]
    #[whichever::dispatchable]
    pub trait Job {
        async fn start(self: Arc<Self>, delay: u32) -> (u32, usize);
    }

    pub struct Quick;

    #[async_trait]
    impl Job for Quick {
        async fn start(self: Arc<Self>, delay: u32) -> (u32, usize) {
            (delay, Arc::strong_count(&self))
        }
    }

    #[whichever::dispatch(Job)]
    pub enum Queued {
        #[dispatch(deref, clone)]
        Quick(Arc<Quick>),
    }

    #[test]
    fn the_future_holds_the_subject_until_the_call_completes() {
        let queued = Arc::new(Queued::Quick(Arc::new(Quick)));
        assert_eq!(pollster::block_on(Arc::clone(&queued).start(5)), (5, 2));
        // The last owner of the enum moves into the future, and keeps the
        // payload's own pointer beside the clone while the call runs.
        let future = queued.start(7);
        assert_eq!(pollster::block_on(future), (7, 2));
    }

    /// A payload that reports, before and after a pending poll, whether
    /// the guard beside it has been dropped.
    pub struct Watcher {
        pub dropped: Arc<AtomicBool>,
    }

    #[async_trait]
    #[whichever::dispatchable]
    pub trait Watch {
        async fn watch(self: Arc<Self>) -> [bool; 2];
    }

    #[async_trait]
    impl Watch for Watcher {
        async fn watch(self: Arc<Self>) -> [bool; 2] {
            let before = raised(&self.dropped);
            YieldOnce(false).await;
            [before, raised(&self.dropped)]
        }
    }

    #[whichever::dispatch(Watch)]
    pub struct Guarded {
        #[dispatch(deref, clone)]
        inner: Arc<Watcher>,
        guard: Guard,
    }

    #[test]
    fn the_wrapper_is_dropped_after_the_forwarded_call_and_not_before() {
        let dropped = Arc::new(AtomicBool::new(false));
        let guarded = Arc::new(Guarded {
            inner: Arc::new(Watcher {
                dropped: Arc::clone(&dropped),
            }),
            guard: Guard(Arc::clone(&dropped)),
        });
        let future = guarded.watch();
        assert!(!raised(&dropped), "not dropped before the first poll");
        assert_eq!(
            pollster::block_on(future),
            [false, false],
            "not dropped while the forwarded call runs"
        );
        assert!(raised(&dropped), "dropped once the call has completed");
    }
}

/// The `Rc` twin, under `#[async_trait(?Send)]`.
pub mod under_async_trait_without_send {
    use std::rc::Rc;
    use std::sync::atomic::AtomicBool;
    use std::sync::Arc;

    use async_trait::async_trait;

    use super::watched::{raised, Guard, YieldOnce};

    pub struct Watcher {
        pub dropped: Arc<AtomicBool>,
    }

    #[async_trait(?Send)]
    #[whichever::dispatchable]
    pub trait Watch {
        async fn watch(self: Rc<Self>) -> ([bool; 2], usize);
    }

    #[async_trait(?Send)]
    impl Watch for Watcher {
        async fn watch(self: Rc<Self>) -> ([bool; 2], usize) {
            let before = raised(&self.dropped);
            YieldOnce(false).await;
            ([before, raised(&self.dropped)], Rc::strong_count(&self))
        }
    }

    #[whichever::dispatch(Watch)]
    pub enum Guarded {
        Watched {
            #[dispatch(deref, clone)]
            inner: Rc<Watcher>,
            guard: Guard,
        },
    }

    #[test]
    fn the_wrapper_is_dropped_after_the_forwarded_call_and_not_before() {
        let dropped = Arc::new(AtomicBool::new(false));
        let guarded = Rc::new(Guarded::Watched {
            inner: Rc::new(Watcher {
                dropped: Arc::clone(&dropped),
            }),
            guard: Guard(Arc::clone(&dropped)),
        });
        let future = guarded.watch();
        assert!(!raised(&dropped), "not dropped before the first poll");
        assert_eq!(
            pollster::block_on(future),
            ([false, false], 2),
            "not dropped while the forwarded call runs, and two owners"
        );
        assert!(raised(&dropped), "dropped once the call has completed");
    }
}

/// A native `async fn` in a trait: the `match` sits inside the method's own
/// future, which holds the subject's pointer until the call completes.
pub mod native_async_fn {
    use std::sync::atomic::AtomicBool;
    use std::sync::Arc;

    use super::watched::{raised, Guard, YieldOnce};

    pub struct Watcher {
        pub dropped: Arc<AtomicBool>,
    }

    #[whichever::dispatchable]
    pub trait Watch {
        async fn watch(self: Arc<Self>, scale: u32) -> ([bool; 2], usize, u32);
    }

    impl Watch for Watcher {
        async fn watch(self: Arc<Self>, scale: u32) -> ([bool; 2], usize, u32) {
            let before = raised(&self.dropped);
            YieldOnce(false).await;
            (
                [before, raised(&self.dropped)],
                Arc::strong_count(&self),
                scale * 2,
            )
        }
    }

    #[whichever::dispatch(Watch)]
    pub struct Guarded {
        #[dispatch(deref, clone)]
        inner: Arc<Watcher>,
        guard: Guard,
    }

    #[test]
    fn the_wrapper_is_dropped_after_the_forwarded_call_and_not_before() {
        let dropped = Arc::new(AtomicBool::new(false));
        let guarded = Arc::new(Guarded {
            inner: Arc::new(Watcher {
                dropped: Arc::clone(&dropped),
            }),
            guard: Guard(Arc::clone(&dropped)),
        });
        let future = guarded.watch(3);
        assert!(!raised(&dropped), "not dropped before the first poll");
        assert_eq!(pollster::block_on(future), ([false, false], 2, 6));
        assert!(raised(&dropped), "dropped once the call has completed");
    }
}
