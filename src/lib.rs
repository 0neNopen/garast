//! `Garast`: a standalone native Windows 11 Clear Liquid Glass dock.
//!
//! The library exposes every module so that pure logic can be unit-tested
//! without starting the GUI. See `docs/ARCHITECTURE.md` for the invariants.

pub mod config;
pub mod core;
pub mod dock_store;
pub mod platform;
pub mod ui;
