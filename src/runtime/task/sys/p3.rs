use std::fmt;
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};

use wasip3::wit_bindgen::JoinHandle;

/// A spawned task.
///
/// Created by [`spawn`](crate::runtime::spawn). Awaiting a `Task` returns the
/// output of the spawned future.
///
/// Dropping a `Task` cancels it. Use [`Task::detach`] to let it keep running
/// in the background instead.
///
/// # Execution context
///
/// A spawned future is always polled (and dropped) within the component model
/// task it was spawned from: either the async export call that was running,
/// or the enclosing [`block_on`](crate::runtime::block_on). That component
/// model task does not exit until all of the futures spawned onto it have
/// completed or been cancelled.
#[must_use = "tasks are cancelled when dropped, use `.detach()` to run them in the background"]
pub struct Task<T> {
    inner: JoinHandle<T>,
    detached: bool,
}

impl<T> Task<T> {
    pub(crate) fn from_inner(inner: JoinHandle<T>) -> Self {
        Self {
            inner,
            detached: false,
        }
    }

    /// Detaches the task to let it keep running in the background.
    pub fn detach(mut self) {
        self.detached = true;
    }

    /// Cancels the task and waits for it to stop running.
    ///
    /// Returns the task's output if it was completed just before it got
    /// canceled, or [`None`] if it didn't complete.
    ///
    /// Once this returns, the spawned future has been dropped.
    pub async fn cancel(mut self) -> Option<T> {
        self.inner.cancel();
        (&mut self.inner).await
    }
}

impl<T> Future for Task<T> {
    type Output = T;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<T> {
        Pin::new(&mut self.inner).poll(cx).map(|output| {
            output.expect(
                "task was terminated before completing, \
                 likely because the component model task running it exited",
            )
        })
    }
}

impl<T> Drop for Task<T> {
    fn drop(&mut self) {
        if !self.detached {
            self.inner.cancel();
        }
    }
}

impl<T> fmt::Debug for Task<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Task").finish_non_exhaustive()
    }
}
