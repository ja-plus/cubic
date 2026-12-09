//! Core library for the dockerc desktop application.

// cpui's immediate-mode closures read better with explicit nested guards.
#![allow(clippy::collapsible_if)]

pub mod config;
pub mod engine;
pub mod models;
pub mod ui;
