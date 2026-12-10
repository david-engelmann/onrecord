//! `onrecord` is an append-only, cryptographically self-verifying claim store for cross-session
//! AI agent memory.
//!
//! Every stored claim carries `text`, `asserter`, ISO-8601 `asserted_at`, non-empty `evidence`,
//! linear `supersedes` provenance, optional `subject` and `due` (`YYYY-MM-DD`) fields, optional
//! downstream `extra` properties (such as `tetlock` confessions), and a position-bound Canonical
//! Form 1 identifier (`claim-<16hex>`, [`derive_id`]). Concurrent [`Store::add`] calls serialize
//! under an OS-level exclusive advisory file lock.
//!
//! ```text
//! let store = onrecord::Store::new(onrecord::RecPath::new("record.jsonl"));
//! let id = store.add(request)?;
//! let defects = store.check()?;
//! assert!(defects.is_empty());
//! ```

/// The command line front end, `add`, `get`, `subject`, `due`, `check`, `completions`, `mcp`, and `mcp-config`, over a [`Store`].
#[cfg(not(target_arch = "wasm32"))]
pub mod cli;
/// Canonical Form 1 digests, the rendering a claim id is derived from.
pub mod digest;
/// JSON rendering of the record lines and of the `get`, `subject` and `due` views.
pub mod emit;
#[doc(hidden)]
pub mod helptext;
/// Strict JSON parser matching Canonical Form 1 value rules.
pub mod json;
/// Zero-dependency JSON-RPC 2.0 stdio MCP server for `onrecord mcp`.
#[cfg(not(target_arch = "wasm32"))]
pub mod mcp;
#[doc(hidden)]
pub mod pyrepr;
#[doc(hidden)]
pub mod repr_table;
/// The append only claim store, its record loader and its self audit.
pub mod store;
/// ISO 8601 timestamp grammar and parser.
pub mod timeparse;
/// Shared text, path and message helpers used by the store and the command line.
pub mod util;
/// Canonical JSON value and UTF-16 `Text` types.
pub mod value;

pub use store::{
    add_to_str, check_str, claim_defects, derive_id, due_from_str, get_from_str, inspect_str,
    load_record_bytes, subject_from_str, AddClaim, RecPath, StoreError,
};
#[cfg(not(target_arch = "wasm32"))]
pub use store::{load_record, Store};
pub use value::{Text, Value};

#[cfg(not(target_arch = "wasm32"))]
static LAUNCH_FDS: std::sync::OnceLock<[i32; 3]> = std::sync::OnceLock::new();

#[cfg(not(target_arch = "wasm32"))]
#[doc(hidden)]
pub fn note_launch_fds(fds: [i32; 3]) {
    let _ = LAUNCH_FDS.set(fds);
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn launch_fd_closed(fd: i32) -> bool {
    match LAUNCH_FDS.get() {
        Some(fds) => fds[fd as usize] == -1,
        None => false,
    }
}

/// Execute the `onrecord` command-line interface on a dedicated 512 MiB stack thread
/// and return the process exit code (`0`, `1`, `2`, or `120`).
#[cfg(not(target_arch = "wasm32"))]
pub fn run_cli() -> i32 {
    let child = std::thread::Builder::new()
        .stack_size(512 * 1024 * 1024)
        .spawn(crate::cli::run_cli)
        .expect("the CLI thread starts");
    child.join().unwrap_or(1)
}
