//! The one lock of a cell's program half: one call at a time, taken by whoever asks first.
//!
//! The room needs nothing more than a mutex that can be waited for with `await`, and it needs no
//! runtime for that: a waiter leaves its waker, and the holder wakes every waiter when it lets go.
//! The value is moved into the guard and moved back, so the lock holds no unsafe code.

use core::{
    future::Future,
    ops::{Deref, DerefMut},
    pin::Pin,
    task::{Context, Poll, Waker},
};
use std::sync::Mutex;

struct Inner<T> {
    /// The value, when no guard holds it.
    value: Option<T>,
    waiters: Vec<Waker>,
}

/// A value taken by one holder at a time.
pub(crate) struct Lock<T> {
    inner: Mutex<Inner<T>>,
}

/// The holder of the value. It is given back when the guard is dropped, and the waiters are woken.
pub(crate) struct Guard<'a, T> {
    lock: &'a Lock<T>,
    value: Option<T>,
}

/// The wait for the value.
struct Acquire<'a, T> {
    lock: &'a Lock<T>,
}

impl<T> Lock<T> {
    pub(crate) fn new(value: T) -> Self {
        Self {
            inner: Mutex::new(Inner {
                value: Some(value),
                waiters: Vec::new(),
            }),
        }
    }

    /// Waits for the value and takes it.
    pub(crate) async fn lock(&self) -> Guard<'_, T> {
        Acquire { lock: self }.await
    }

    fn inner(&self) -> std::sync::MutexGuard<'_, Inner<T>> {
        // A holder that panicked left no half-made state: the value is moved, never edited here.
        self.inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

impl<'a, T> Future for Acquire<'a, T> {
    type Output = Guard<'a, T>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let mut inner = self.lock.inner();
        match inner.value.take() {
            Some(value) => Poll::Ready(Guard {
                lock: self.lock,
                value: Some(value),
            }),
            None => {
                inner.waiters.push(cx.waker().clone());
                Poll::Pending
            }
        }
    }
}

impl<T> Deref for Guard<'_, T> {
    type Target = T;

    fn deref(&self) -> &T {
        self.value.as_ref().expect("held until dropped")
    }
}

impl<T> DerefMut for Guard<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        self.value.as_mut().expect("held until dropped")
    }
}

impl<T> Drop for Guard<'_, T> {
    fn drop(&mut self) {
        let mut inner = self.lock.inner();
        inner.value = self.value.take();
        // A waiter that was dropped leaves a waker that wakes nothing, so every waiter is woken
        // and asks again.
        for waker in inner.waiters.drain(..) {
            waker.wake();
        }
    }
}
