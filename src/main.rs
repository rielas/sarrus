use matrix::board::{GameState, Outcome};
use matrix::players::{BruteForce, MinMax, Player, Random, play_out};

#[derive(Debug, Default)]
struct SimulationResults {
    played: usize,
    pos_wins: usize,
    neg_wins: usize,
    draws: usize,
}

impl SimulationResults {
    fn record(&mut self, outcome: Outcome) {
        self.played += 1;

        match outcome {
            Outcome::PositiveWins => self.pos_wins += 1,
            Outcome::NegativeWins => self.neg_wins += 1,
            Outcome::Draw => self.draws += 1,
        }
    }

    fn percentage(&self, wins: usize) -> f64 {
        if self.played == 0 {
            0.0
        } else {
            100.0 * wins as f64 / self.played as f64
        }
    }

    fn report(&self) {
        println!("\n=== Simulation Results ({} games) ===", self.played);
        println!(
            "Positive player wins: {} ({:.1}%)",
            self.pos_wins,
            self.percentage(self.pos_wins)
        );
        println!(
            "Negative player wins: {} ({:.1}%)",
            self.neg_wins,
            self.percentage(self.neg_wins)
        );
        println!(
            "Draws: {} ({:.1}%)",
            self.draws,
            self.percentage(self.draws)
        );
    }
}

fn run_simulation(games: usize, positive: &dyn Player, negative: &dyn Player) -> SimulationResults {
    let mut results = SimulationResults::default();

    println!("Running {} simulations...", games);

    for game in 1..=games {
        let state = play_out(GameState::new([0; 9]), positive, negative);

        if let Some(det) = state.get_determinant() {
            results.record(Outcome::from_determinant(det));
        }

        if game % 100 == 0 {
            println!(
                "Completed {} games - Pos: {}, Neg: {}, Draws: {}",
                game, results.pos_wins, results.neg_wins, results.draws
            );
        }
    }

    results
}

fn main() {
    // The permutation table costs ~10ms and 14MB to build, so the players are
    // created once here and shared by every game rather than rebuilt in the loop.
    let player_a = MinMax::new(); // Random {};
    let player_b = Random {}; // BruteForce::new();

    // Every one of the 81 opening moves leaves exactly 20008 favourable
    // completions, so the empty board tells us nothing. One digit placed is
    // enough to spread the scores out.
    let opening = GameState::new([0, 0, 0, 0, 0, 0, 0, 0, 0]);
    opening.report_state();
    // player_b
    //     .analyse(&opening)
    //     .expect("the board is not full")
    //     .report();

    run_simulation(10000, &player_a, &player_b).report();
}
