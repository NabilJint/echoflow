//! Pluggable seam for the local translation engine.
//!
//! This crate is deliberately a stub: the Translation slice (spec 8) picks
//! the actual engine and model, constrained to a permissive license as fixed
//! in spec 1 (Stack & architecture).

pub trait Translate {
    fn translate(&self, text: &str, target_lang: &str) -> String;
}
