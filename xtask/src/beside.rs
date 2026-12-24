//! The focused set's document and record checks, several at a time (`XTASK.31`).
//!
//! The commit gate has run its checks side by side since `XTASK.27`, behind a front that is this program under the name
//! `cargo` ([`crate::gate_cargo`]). The focused set ran the same checks one after another. It uses the same front now.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

/// Run `work` for every item, at most `workers` at a time, and return the results in the items' order.
pub fn each<T: Sync, R: Send>(
    items: &[T],
    workers: usize,
    work: impl Fn(&T) -> R + Sync,
) -> Vec<R> {
    let next = AtomicUsize::new(0);
    let results: Vec<Mutex<Option<R>>> = items.iter().map(|_| Mutex::new(None)).collect();
    std::thread::scope(|scope| {
        for _ in 0..workers.clamp(1, items.len().max(1)) {
            scope.spawn(|| loop {
                let at = next.fetch_add(1, Ordering::Relaxed);
                let Some(item) = items.get(at) else { break };
                let result = work(item);
                *results[at].lock().expect("a result is only stored") = Some(result);
            });
        }
    });
    results
        .into_iter()
        .map(|result| {
            result
                .into_inner()
                .expect("a result is only stored")
                .expect("every item was taken once")
        })
        .collect()
}

/// Half the cores, as the gate has it: the longest checks fill the rest with pools of their own.
pub fn workers() -> usize {
    std::thread::available_parallelism().map_or(4, |cores| cores.get().div_ceil(2))
}

/// The front: a directory with a private copy of this program named `cargo`, removed when it is dropped.
pub struct Front {
    directory: PathBuf,
    real: PathBuf,
}

impl Front {
    /// Make one below `scratch`.
    pub fn new(scratch: &Path) -> Result<Self, String> {
        let path = std::env::var_os("PATH").unwrap_or_default();
        let real = std::env::split_paths(&path)
            .map(|directory| directory.join("cargo"))
            .find(|cargo| cargo.is_file())
            .ok_or("cargo is not on the PATH, and every check needs it")?;
        let directory = scratch.join(format!("focused-front.{}", std::process::id()));
        let front = Self { directory, real };
        let copied = std::fs::create_dir_all(&front.directory)
            .and_then(|()| std::env::current_exe())
            .and_then(|own| std::fs::copy(own, front.directory.join("cargo")));
        match copied {
            Ok(_) => Ok(front),
            Err(error) => Err(format!("{}: {error}", front.directory.display())),
        }
    }

    /// Give a command this front as its first `cargo`.
    pub fn before(&self, command: &mut Command) {
        let mut path = std::ffi::OsString::from(&self.directory);
        if let Some(rest) = std::env::var_os("PATH") {
            path.push(":");
            path.push(rest);
        }
        command
            .env("PATH", path)
            .env(crate::gate_cargo::REAL, &self.real)
            .env(crate::gate_cargo::LOCK, self.directory.join("lock"))
            .env_remove(crate::gate_cargo::HELD);
    }
}

impl Drop for Front {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.directory);
    }
}

#[cfg(test)]
mod tests {
    use super::each;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Barrier;

    #[test]
    fn the_results_keep_the_order_and_each_item_is_taken_once() {
        let taken = AtomicUsize::new(0);
        let items: Vec<usize> = (0..200).collect();
        for workers in [0, 1, 7, 500] {
            taken.store(0, Ordering::Relaxed);
            let results = each(&items, workers, |item| {
                taken.fetch_add(1, Ordering::Relaxed);
                item * 3
            });
            assert_eq!(results, items.iter().map(|i| i * 3).collect::<Vec<_>>());
            assert_eq!(taken.load(Ordering::Relaxed), items.len());
        }
        assert_eq!(each(&[] as &[usize], 4, |item| *item), []);
    }

    /// Three that wait for each other end only if they run at the same time.
    #[test]
    fn as_many_run_at_once_as_there_are_workers() {
        let all = Barrier::new(3);
        assert_eq!(each(&[1, 2, 3], 3, |item| (all.wait(), *item).1), [1, 2, 3]);
    }
}
