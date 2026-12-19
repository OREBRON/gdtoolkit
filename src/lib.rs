//! Complexity metrics for GDScript and Godot shader files.

pub mod analysis;
pub mod baseline;
pub mod cli;
mod cognitive;
mod collect;
mod cyclomatic;
pub mod files;
pub mod flags;
pub mod language;
pub mod limits;
mod line;
mod lines;
mod logical;
pub mod metric;
mod nesting;
mod parameters;
mod parse;
mod recursion;
pub mod report;
mod rules;
mod tree;
