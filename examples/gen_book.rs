//! Regenerates the shipped strategy table.
//!
//! `cargo run --release --example gen_book`

use matrix::players::Book;
use std::time::Instant;

fn main() {
    let started = Instant::now();
    let book = Book::generate();
    let bytes = book.to_bytes();

    std::fs::create_dir_all("assets").expect("assets/ should be writable");
    std::fs::write("assets/book.bin", &bytes).expect("assets/book.bin should be writable");

    println!(
        "{} positions, {} bytes, solved in {:.1?}",
        book.len(),
        bytes.len(),
        started.elapsed()
    );
}
