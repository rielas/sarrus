//! The determinant game: two players alternately place the digits 1 to 9 into a
//! 3x3 matrix, each digit used once. Positive wants the determinant to end up
//! above zero, Negative wants it below.
//!
//! Positive moves first on an empty board and wins with perfect play, which
//! [`players::MinMax`] will confirm in about a third of a second.

pub mod analysis;
pub mod board;
pub mod players;
pub mod symmetry;
pub mod wasm;
