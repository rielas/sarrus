//! Game-theoretic value of every opening move, and of Negative's replies.
//!
//! `cargo run --release --example openings`

use matrix::board::{Board, GameState, Outcome};
use matrix::players::MinMax;
use rayon::prelude::*;

fn cell_class(pos: usize) -> &'static str {
    match pos {
        4 => "centre",
        0 | 2 | 6 | 8 => "corner",
        _ => "edge",
    }
}

fn main() {
    let player = MinMax::new();

    // Every opening move, solved exhaustively (no root cutoff).
    let mut openings: Vec<(usize, i32, Outcome)> = (0..9)
        .flat_map(|pos| (1..=9).map(move |num| (pos, num)))
        .collect::<Vec<_>>()
        .par_iter()
        .map(|&(pos, num)| {
            let mut board: Board = [0; 9];
            board[pos] = num;
            (pos, num, player.solve(&mut board))
        })
        .collect();
    openings.sort_by_key(|&(pos, num, _)| (pos, num));

    let wins = openings
        .iter()
        .filter(|&&(_, _, o)| o == Outcome::PositiveWins)
        .count();
    let draws = openings
        .iter()
        .filter(|&&(_, _, o)| o == Outcome::Draw)
        .count();
    let losses = openings.len() - wins - draws;

    println!("=== Value of the 81 opening moves (Positive to move) ===");
    println!("Positive wins: {wins}   Draw: {draws}   Negative wins: {losses}\n");

    println!("      digit: 1 2 3 4 5 6 7 8 9");
    for pos in 0..9 {
        let row: String = (1..=9)
            .map(|num| {
                match openings
                    .iter()
                    .find(|&&(p, n, _)| p == pos && n == num)
                    .unwrap()
                    .2
                {
                    Outcome::PositiveWins => "+",
                    Outcome::Draw => "=",
                    Outcome::NegativeWins => "-",
                }
            })
            .collect::<Vec<_>>()
            .join(" ");
        println!("cell {pos} ({:>6}): {row}", cell_class(pos));
    }

    // Cell placement looks irrelevant above. Check why: row and column 3-cycles
    // are even permutations, so they leave the determinant untouched, and
    // together they map any cell onto any other.
    let rotate_rows = |b: Board| [b[3], b[4], b[5], b[6], b[7], b[8], b[0], b[1], b[2]];
    let rotate_cols = |b: Board| [b[1], b[2], b[0], b[4], b[5], b[3], b[7], b[8], b[6]];
    let sample: Board = [1, 2, 3, 4, 5, 6, 7, 8, 9];
    println!(
        "\ndet unchanged by row 3-cycle: {}, by column 3-cycle: {}",
        matrix::board::calculate_determinant(&sample)
            == matrix::board::calculate_determinant(&rotate_rows(sample)),
        matrix::board::calculate_determinant(&sample)
            == matrix::board::calculate_determinant(&rotate_cols(sample)),
    );

    // How forgiving is the reply for Negative? Cell is irrelevant, so fix it.
    println!("\n=== Negative's 64 replies, by Positive's opening digit ===");
    for num in 1..=9 {
        let mut board: Board = [0; 9];
        board[4] = num;
        let state = GameState::new(board);

        let replies: Vec<Outcome> = state
            .get_possible_moves()
            .par_iter()
            .map(|&(p, n)| {
                let mut b = board;
                b[p] = n;
                player.solve(&mut b)
            })
            .collect();

        let holds = replies
            .iter()
            .filter(|&&o| o != Outcome::PositiveWins)
            .count();
        println!(
            "opening {num}: value {:?}, {holds}/64 replies avoid a Positive win",
            openings
                .iter()
                .find(|&&(p, n, _)| p == 4 && n == num)
                .unwrap()
                .2,
        );
    }

    println!("\npositions cached: {}", player.cached_positions());
}
