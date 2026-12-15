use std::fmt;
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};

/// A spawned task.
///
/// Created by [`spawn`](crate::runtime::spawn). Awaiting a `Task` returns the
/// output of the spawned future.
///
/// Dropping a `Task` cancels it. Use [`Task::detach`] to let it keep running
/// in the background instead.
#[must_use = "tasks are cancelled when dropped, use `.detach()` to run them in the background"]
pub struct Task<T> {
    inner: async_task::Task<T>,
}

impl<T> Task<T> {
    pub(crate) fn from_inner(inner: async_task::Task<T>) -> Self {
        Self { inner }
    }

    /// Detaches the task to let it keep running in the background.
    pub fn detach(self) {
        self.inner.detach();
    }

    /// Cancels the task and waits for it to stop running.
    ///
    /// Returns the task's output if it was completed just before it got
    /// canceled, or [`None`] if it didn't complete.
    ///
    /// Once this returns, the spawned future has been dropped.
    pub async fn cancel(self) -> Option<T> {
        self.inner.cancel().await
    }
}

impl<T> Future for Task<T> {
    type Output = T;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<T> {
        Pin::new(&mut self.inner).poll(cx)
    }
}

impl<T> fmt::Debug for Task<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Task").finish_non_exhaustive()
    }
}
