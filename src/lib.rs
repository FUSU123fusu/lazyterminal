//! lazyterminal library crate.
//!
//! Exposes internal modules for integration tests. The binary crate (`main.rs`)
//! declares its own `mod` items independently.

pub mod config;
pub mod fsx;
pub mod verify_download;