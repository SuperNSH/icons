#[rustfmt::skip]
mod icons;

pub use icons::*;

use nsh_core::prelude::{Registry, native_module};

#[native_module("supernsh-icons-simple-icons/native")]
fn native(_registry: &mut Registry) {}
