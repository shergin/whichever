use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;
use std::sync::Arc;
use std::task::{Context, Poll};
pub trait Source {
    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<u32>;
    fn peek(self: Pin<&Self>) -> u32;
    fn finish(self: Box<Self>) -> u32;
}
#[doc(hidden)]
#[allow(unused_imports)]
pub use __whichever_Source_1d7c413cbf631993_7_1 as Source;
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
pub enum AnySource {
    Boxed(Box<Ready>),
}
#[automatically_derived]
impl ::core::convert::From<Box<Ready>> for AnySource {
    #[inline]
    fn from(__value: Box<Ready>) -> Self {
        Self::Boxed(__value)
    }
}
#[doc(hidden)]
#[allow(unused_imports)]
pub(crate) use __whichever_dispatch_AnySource_3645bd574627a686_28_1 as AnySource;
#[automatically_derived]
impl Source for AnySource {
    #[inline]
    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<u32> {
        match ::core::pin::Pin::get_mut(self) {
            AnySource::Boxed(__inner) => {
                <<Box<
                    Ready,
                > as ::core::ops::Deref>::Target as Source>::poll_next(
                    ::core::pin::Pin::new(&mut **__inner),
                    cx,
                )
            }
        }
    }
    #[inline]
    fn peek(self: Pin<&Self>) -> u32 {
        match ::core::pin::Pin::get_ref(self) {
            AnySource::Boxed(__inner) => {
                <<Box<
                    Ready,
                > as ::core::ops::Deref>::Target as Source>::peek(
                    ::core::pin::Pin::new(&**__inner),
                )
            }
        }
    }
    #[inline]
    fn finish(self: Box<Self>) -> u32 {
        match *self {
            AnySource::Boxed(__inner) => {
                <<Box<Ready> as ::core::ops::Deref>::Target as Source>::finish(__inner)
            }
        }
    }
}
pub trait Spawn {
    fn spawn(self: Arc<Self>, delay: u32) -> u32;
    fn start<'async_trait>(
        self: Arc<Self>,
        delay: u32,
    ) -> Pin<Box<dyn Future<Output = u32> + Send + 'async_trait>>
    where
        Self: 'async_trait;
}
#[doc(hidden)]
#[allow(unused_imports)]
pub use __whichever_Spawn_1d2c8338ef1722cc_34_1 as Spawn;
pub trait Run {
    fn run(self: Rc<Self>) -> u32;
}
#[doc(hidden)]
#[allow(unused_imports)]
pub use __whichever_Run_947edcd9605c7b8a_46_1 as Run;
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
pub enum Pool {
    Ready(Arc<Ready>),
    Later(Arc<Later>),
}
#[automatically_derived]
impl ::core::convert::From<Arc<Ready>> for Pool {
    #[inline]
    fn from(__value: Arc<Ready>) -> Self {
        Self::Ready(__value)
    }
}
#[automatically_derived]
impl ::core::convert::From<Arc<Later>> for Pool {
    #[inline]
    fn from(__value: Arc<Later>) -> Self {
        Self::Later(__value)
    }
}
#[doc(hidden)]
#[allow(unused_imports)]
pub(crate) use __whichever_dispatch_Pool_7ab2b8d9b3763904_89_1 as Pool;
#[automatically_derived]
impl Spawn for Pool {
    #[inline]
    fn spawn(self: Arc<Self>, delay: u32) -> u32 {
        match &*self {
            Pool::Ready(__inner) => {
                <<Arc<
                    Ready,
                > as ::core::ops::Deref>::Target as Spawn>::spawn(
                    ::core::clone::Clone::clone(__inner),
                    delay,
                )
            }
            Pool::Later(__inner) => {
                <<Arc<
                    Later,
                > as ::core::ops::Deref>::Target as Spawn>::spawn(
                    ::core::clone::Clone::clone(__inner),
                    delay,
                )
            }
        }
    }
    #[inline]
    fn start<'async_trait>(
        self: Arc<Self>,
        delay: u32,
    ) -> Pin<Box<dyn Future<Output = u32> + Send + 'async_trait>>
    where
        Self: 'async_trait,
    {
        Box::pin(async move {
            match &*self {
                Pool::Ready(__inner) => {
                    <<Arc<
                        Ready,
                    > as ::core::ops::Deref>::Target as Spawn>::start(
                            ::core::clone::Clone::clone(__inner),
                            delay,
                        )
                        .await
                }
                Pool::Later(__inner) => {
                    <<Arc<
                        Later,
                    > as ::core::ops::Deref>::Target as Spawn>::start(
                            ::core::clone::Clone::clone(__inner),
                            delay,
                        )
                        .await
                }
            }
        })
    }
}
pub struct Local {
    inner: Rc<Ready>,
}
#[doc(hidden)]
#[allow(unused_imports)]
pub(crate) use __whichever_dispatch_Local_f29495e39996166c_97_1 as Local;
#[automatically_derived]
impl Run for Local {
    #[inline]
    fn run(self: Rc<Self>) -> u32 {
        match &*self {
            Local { inner: __inner } => {
                <<Rc<
                    Ready,
                > as ::core::ops::Deref>::Target as Run>::run(
                    ::core::clone::Clone::clone(__inner),
                )
            }
        }
    }
}
fn main() {}
