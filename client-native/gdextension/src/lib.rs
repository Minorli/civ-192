//! Godot 4 GDExtension entry point and reusable client modules for `civ-192`.

pub mod bridge;
pub mod interpolator;
pub mod session;

use godot::prelude::*;

pub use bridge::Civ192NetBridge;

struct Civ192Extension;

#[gdextension]
unsafe impl ExtensionLibrary for Civ192Extension {}
