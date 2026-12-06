//! Platform-independent logic of the 7 Wonders Assistant.
//!
//! Everything here is plain Rust with no I/O, so it is shared by the Leptos
//! front-end (compiled to WebAssembly) and covered by ordinary unit tests.

pub mod csv;
pub mod data;
pub mod date;
pub mod model;
pub mod random;
pub mod scoring;
pub mod stats;

pub use data::{Category, Edition, Lang, Pack, Wonder, WONDERS};
pub use model::{AppData, Game, GameStatus, PlayerScore, Seat, Settings, SetupPrefs, Side, SideMode};
pub use random::Rng;
