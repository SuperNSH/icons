#[rustfmt::skip]
mod icons;

pub use icons::*;

use nsh_core::prelude::{Registry, native_module};

#[native_module("supernsh-icons-tabler/native")]
fn native(_registry: &mut Registry) {}
