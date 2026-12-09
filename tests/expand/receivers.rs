use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;
use std::sync::Arc;
use std::task::{Context, Poll};

#[whichever::dispatchable]
pub trait Source {
    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<u32>;
    fn peek(self: Pin<&Self>) -> u32;
    fn finish(self: Box<Self>) -> u32;
}

pub struct Ready(pub u32);

impl Source for Ready {
    fn poll_next(self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<u32> {
        Poll::Ready(self.0)
    }
    fn peek(self: Pin<&Self>) -> u32 {
        self.0
    }
    fn finish(self: Box<Self>) -> u32 {
        self.0
    }
}

#[whichever::dispatch(Source)]
pub enum AnySource {
    #[dispatch(deref)]
    Boxed(Box<Ready>),
}

#[whichever::dispatchable]
pub trait Spawn {
    fn spawn(self: Arc<Self>, delay: u32) -> u32;
    // An `async fn` as `#[async_trait]` writes it.
    fn start<'async_trait>(
        self: Arc<Self>,
        delay: u32,
    ) -> Pin<Box<dyn Future<Output = u32> + Send + 'async_trait>>
    where
        Self: 'async_trait;
}

#[whichever::dispatchable]
pub trait Run {
    fn run(self: Rc<Self>) -> u32;
}

pub struct Later(pub u32);

impl Spawn for Ready {
    fn spawn(self: Arc<Self>, delay: u32) -> u32 {
        self.0 + delay
    }
    fn start<'async_trait>(
        self: Arc<Self>,
        delay: u32,
    ) -> Pin<Box<dyn Future<Output = u32> + Send + 'async_trait>>
    where
        Self: 'async_trait,
    {
        Box::pin(async move { self.0 + delay })
    }
}

impl Spawn for Later {
    fn spawn(self: Arc<Self>, delay: u32) -> u32 {
        self.0 * delay
    }
    fn start<'async_trait>(
        self: Arc<Self>,
        delay: u32,
    ) -> Pin<Box<dyn Future<Output = u32> + Send + 'async_trait>>
    where
        Self: 'async_trait,
    {
        Box::pin(async move { self.0 * delay })
    }
}

impl Run for Ready {
    fn run(self: Rc<Self>) -> u32 {
        self.0
    }
}

#[whichever::dispatch(Spawn)]
pub enum Pool {
    #[dispatch(deref, clone)]
    Ready(Arc<Ready>),
    #[dispatch(deref, clone)]
    Later(Arc<Later>),
}

#[whichever::dispatch(Run)]
pub struct Local {
    #[dispatch(deref, clone)]
    inner: Rc<Ready>,
}

fn main() {}
