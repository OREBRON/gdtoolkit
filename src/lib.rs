//! Complexity metrics for GDScript and Godot shader files.

pub mod analysis;
pub mod baseline;
pub mod cli;
mod cognitive;
mod collect;
pub mod config;
mod cyclomatic;
pub mod exclude;
pub mod files;
pub mod finding;
pub mod flags;
pub mod language;
pub mod limits;
mod lines;
mod logical;
pub mod metric;
mod nesting;
mod parameters;
mod parse;
mod rank;
mod recursion;
mod render;
pub mod report;
mod rules;
mod text;
mod tighten;
mod tree;
