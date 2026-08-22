//! What the web app says, in a terminal: the recommended move and the reasons
//! for it, at every position of a game.
//!
//! `cargo run --release --example coach`

use matrix::analysis::{Analyst, Verdict, explain};
use matrix::board::{Board, GameState};
use matrix::players::sarrus::cell_name;

fn show(board: &Board) {
    for row in board.chunks(3) {
        let cells: Vec<String> = row
            .iter()
            .map(|&x| if x == 0 { ".".into() } else { x.to_string() })
            .collect();
        println!("    {}", cells.join(" "));
    }
}

fn main() {
    let analyst = Analyst::new();
    let mut state = GameState::new([0; 9]);
    let mut move_number = 1;

    while !state.is_game_over() {
        let analysis = analyst.analyse(&state).unwrap();
        let best = analysis.best();

        println!("=== move {move_number}: {} to play ===", analysis.mover());
        show(&state.board);
        println!(
            "\n  play {} at {} — {} of {} moves win, {} draw, {} lose",
            best.digit(),
            cell_name(best.cell()),
            analysis.count(Verdict::Win),
            analysis.moves.len(),
            analysis.count(Verdict::Draw),
            analysis.count(Verdict::Loss),
        );

        for sentence in explain(&analysis, best.mv, &state.board) {
            println!("\n  {sentence}");
        }
        println!();

        state = state.make_move(best.cell(), best.digit());
        move_number += 1;
    }

    println!("=== final ===");
    show(&state.board);
    println!("\n  determinant {}", state.get_determinant().unwrap());
}
