//! Schwellwerk core domain model and deterministic console state machine.
//!
//! Pure data and logic with zero audio-I/O, filesystem, or UI dependencies.
//! Implements the four-layer organ console semantics (physical inputs, logical
//! registration, coupler routing, and reference-counted physical pipe demand).

pub mod console;
pub mod model;

pub use console::{ConsoleAction, ConsoleState};
pub use model::*;
