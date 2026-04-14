//! Automatic pagination over list endpoints.
//!
//! The Go SDK exposes an `Iterator` with `Next()` / `Current()` methods.
//! In Rust we provide a simple stateful [`Paginator`] that fetches one
//! page at a time on demand via [`Paginator::next_item`], plus a
//! [`Paginator::collect_all`] convenience that drains the entire result
//! set into a `Vec`.
//!
//! This is simpler than a full [`futures_core::Stream`] adapter and does
//! not require pulling in `futures-util`. Callers that want a true stream
//! can wrap this paginator themselves in two lines using
//! `async_stream::try_stream!`.
//!
//! # Example
//!
//! ```no_run
//! use commerce::{Client, Paginator, models::LicenseListParams, types::ListParams};
//!
//! # async fn run() -> commerce::Result<()> {
//! let client = Client::builder("sk_live").build()?;
//!
//! let mut paginator = Paginator::new(25, move |offset, limit| {
//!     let client = client.clone();
//!     Box::pin(async move {
//!         let params = LicenseListParams {
//!             base: ListParams::new().with_offset(offset).with_limit(limit),
//!             ..Default::default()
//!         };
//!         let resp = client.licenses().list(&params).await?;
//!         Ok((resp.data, resp.total))
//!     })
//! });
//!
//! while let Some(license) = paginator.next_item().await? {
//!     println!("{}", license.license_key);
//! }
//! # Ok(())
//! # }
//! ```

use std::future::Future;
use std::pin::Pin;

use crate::error::Result;

/// Boxed future type returned by page fetchers. Callers typically build
/// one by returning `Box::pin(async move { ... })` from a closure.
pub type PageFuture<'a, T> = Pin<Box<dyn Future<Output = Result<(Vec<T>, i64)>> + Send + 'a>>;

type FetchFn<T> = Box<dyn FnMut(i64, i64) -> PageFuture<'static, T> + Send>;

/// Stateful paginator that walks a list endpoint page by page.
///
/// Construct with [`Paginator::new`] and drive forward with
/// [`Paginator::next_item`]. The paginator tracks the current page, the
/// server-reported total, and stops once all items have been yielded or
/// an empty page is returned.
pub struct Paginator<T>
where
    T: Send + 'static,
{
    page_size: i64,
    fetch: FetchFn<T>,
    // Items not yet yielded from the current page.
    buffered: Vec<T>,
    // Offset of the NEXT page to fetch (not the current page).
    offset: i64,
    // Total items reported by the server (set after first fetch).
    total: Option<i64>,
    done: bool,
}

impl<T> Paginator<T>
where
    T: Send + 'static,
{
    /// Create a paginator that fetches pages of `page_size` items. When
    /// `page_size <= 0`, the paginator defaults to 25 — matching the Go
    /// SDK's `NewIterator`.
    ///
    /// The `fetch` closure receives `(offset, limit)` and returns a future
    /// resolving to `(Vec<T>, total_count)`. Return an empty `Vec` or an
    /// `offset >= total` to signal completion.
    pub fn new<F>(page_size: i64, fetch: F) -> Self
    where
        F: FnMut(i64, i64) -> PageFuture<'static, T> + Send + 'static,
    {
        let limit = if page_size <= 0 { 25 } else { page_size };
        Self {
            page_size: limit,
            fetch: Box::new(fetch),
            buffered: Vec::new(),
            offset: 0,
            total: None,
            done: false,
        }
    }

    /// Return the next item in the result set, advancing the paginator
    /// state. Returns `Ok(None)` after the last item.
    pub async fn next_item(&mut self) -> Result<Option<T>> {
        if let Some(item) = self.buffered.pop() {
            return Ok(Some(item));
        }
        if self.done {
            return Ok(None);
        }
        if let Some(total) = self.total {
            if self.offset >= total {
                self.done = true;
                return Ok(None);
            }
        }

        let (items, total) = (self.fetch)(self.offset, self.page_size).await?;
        if items.is_empty() {
            self.done = true;
            return Ok(None);
        }

        self.offset += items.len() as i64;
        self.total = Some(total);
        // Reverse so repeated `pop()` yields items in the server's order.
        let mut items = items;
        items.reverse();
        self.buffered = items;
        Ok(self.buffered.pop())
    }

    /// Drain the paginator into a `Vec`, preserving server order.
    pub async fn collect_all(mut self) -> Result<Vec<T>> {
        let mut out = Vec::new();
        while let Some(item) = self.next_item().await? {
            out.push(item);
        }
        Ok(out)
    }

    /// Total items reported by the server, set after the first fetch.
    /// Returns `None` before the first call to [`Self::next_item`].
    #[must_use]
    pub fn total(&self) -> Option<i64> {
        self.total
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn drains_multiple_pages_in_order() {
        // Three pages: [1,2,3], [4,5], [].
        let pages: Vec<Vec<i32>> = vec![vec![1, 2, 3], vec![4, 5], vec![]];
        let total = 5_i64;
        let pages_arc = std::sync::Arc::new(std::sync::Mutex::new(pages));

        let pages_clone = pages_arc.clone();
        let mut paginator = Paginator::new(3, move |_offset, _limit| {
            let pages = pages_clone.clone();
            Box::pin(async move {
                let mut p = pages.lock().unwrap();
                if p.is_empty() {
                    return Ok((Vec::new(), total));
                }
                Ok((p.remove(0), total))
            })
        });

        let mut collected = Vec::new();
        while let Some(n) = paginator.next_item().await.unwrap() {
            collected.push(n);
        }
        assert_eq!(collected, vec![1, 2, 3, 4, 5]);
    }

    #[tokio::test]
    async fn collect_all_shortcut() {
        let pages: Vec<Vec<i32>> = vec![vec![10, 20], vec![30]];
        let pages_arc = std::sync::Arc::new(std::sync::Mutex::new(pages));
        let pages_clone = pages_arc.clone();
        let paginator = Paginator::new(2, move |_offset, _limit| {
            let pages = pages_clone.clone();
            Box::pin(async move {
                let mut p = pages.lock().unwrap();
                if p.is_empty() {
                    return Ok((Vec::new(), 3_i64));
                }
                Ok((p.remove(0), 3_i64))
            })
        });
        let all = paginator.collect_all().await.unwrap();
        assert_eq!(all, vec![10, 20, 30]);
    }
}
