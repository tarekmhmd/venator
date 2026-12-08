//! Deterministic note generation for Project Venator.
//!
//! The note stage must work with no model file, no GPU and no network. This
//! crate implements that baseline: sentence extraction, cue-phrase action
//! items, RAKE keyphrases, and a [`NotesDoc`](venator_core::NotesDoc) renderer.
//!
//! An optional language model can later add prose on top; it never replaces
//! this path, because this path cannot hallucinate.

#![forbid(unsafe_code)]

pub mod action_items;
pub mod chunk;
pub mod extractive;
pub mod keyphrase;
pub mod render;
pub mod text;

pub use action_items::{action_items, decisions, Signal};
pub use chunk::{chunks, sentences, split_sentences, Chunk, Sentence};
pub use keyphrase::{extract as keyphrases, Keyphrase};
pub use render::{build, timestamp, Notes};
