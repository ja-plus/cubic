//! Core library for the cubic desktop application.

// cpui's immediate-mode closures read better with explicit nested guards.
#![allow(clippy::collapsible_if)]

pub mod config;
pub mod engine;
pub mod i18n;
pub mod models;
pub mod system_theme;
pub mod ui;
