//! Browser-local persistence for calculator form state.
//!
//! Backed by `dioxus-sdk-storage` (localStorage on web). The crate is SSR
//! safe: during server-side rendering it returns a plain signal, and on a
//! hydrated client it renders defaults first, then applies the stored values.
//! Writes happen automatically when the signal value changes.

use dioxus::prelude::*;
use dioxus_sdk_storage::LocalStorage;
use dioxus_sdk_storage::use_storage;
use serde::Serialize;
use serde::de::DeserializeOwned;

/// A signal whose value is loaded from localStorage on mount and written back
/// on every change.
///
/// `key` is the localStorage key; `default` is used when nothing is stored yet
/// (and during server-side rendering, so SSR output is deterministic).
pub fn use_stored<T>(key: &'static str, default: T) -> Signal<T>
where
    T: Serialize + DeserializeOwned + Clone + Send + Sync + PartialEq + 'static,
{
    use_storage::<LocalStorage, _>(key.to_string(), move || default)
}
