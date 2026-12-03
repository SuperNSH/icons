#[rustfmt::skip]
mod icons;

pub use icons::*;

use nsh_core::prelude::{Registry, native_module};

#[native_module("supernsh-icons-line-md/native")]
fn native(_registry: &mut Registry) {}
