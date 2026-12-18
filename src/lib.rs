//! Complexity metrics for GDScript and Godot shader files.

pub mod analysis;
pub mod cli;
mod cognitive;
mod cyclomatic;
pub mod files;
pub mod flags;
pub mod language;
mod logical;
mod parse;
mod recursion;
pub mod report;
mod rules;
mod tree;
