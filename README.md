# matrix

The determinant game. Two players fill a 3x3 matrix by alternately placing the
digits 1 to 9, each used exactly once. **Positive** wants the determinant of the
finished matrix to be greater than zero, **Negative** wants it less than zero.
A determinant of exactly zero is a draw.

Positive moves first, and on every turn a player chooses both which empty cell
to fill and which unused digit to put in it — so the opening has 81 legal moves.

## The answer

**Positive wins with perfect play**, from an empty board and from a lone 7 in
the centre alike. `MinMax` proves it in about 0.3s:

```
cargo test --release
```

The game has 17,209,234 reachable non-terminal positions, small enough to hold
the whole solved game in memory, so nothing here is a heuristic estimate.

## The opening

Positive wins, but only after opening correctly — **36 of the 81 opening moves
lose outright**. Solving each of them (`cargo run --release --example openings`,
about 3s) splits them cleanly:

|  | openings | value |
|---|---|---|
| digit 4, 5, 6, 7 or 8 | 45 | Positive wins |
| digit 1, 2, 3 or 9 | 36 | Negative wins |

No draws, and **the cell makes no difference at all** — only the digit does. Row
and column 3-cycles are even permutations, so they leave the determinant
untouched, and between them they map any cell onto any other. There is no
corner/edge/centre theory in this game.

The win is not delicate. After any of the five good digits, none of Negative's
64 replies avoids a Positive win. After a bad one it is Negative who must be
precise: opening with a 1, 2, 3 or 9 leaves only 6, 4, 2 and 4 saving replies
respectively, so a wrong opening is usually survivable against an imperfect
opponent — and never against `MinMax`.

Worth knowing because `BruteForce` cannot see any of this: every one of the 81
openings leaves exactly 20008 favourable completions, so its counting metric
rates the losing moves and the winning moves identically. The opening is the
sharpest decision in the game and the one place that metric is blind.

## Playing it as a person

None of the above helps at a kitchen table, but the determinant has a shape you
can hold in your head. By Sarrus' rule it is three products added and three
subtracted:

```
a b c        + lines:  aei   bfg   cdh
d e f        - lines:  ceg   bdi   afh
g h i        det = (sum of + lines) - (sum of - lines)
```

Those are the main diagonal and the anti-diagonal, each with its two wrapped
copies. Two facts follow, and `cargo run --release --example human` checks both:

- **Every cell lies on exactly one + line and exactly one - line.** Every digit
  you place therefore does one thing for you and one thing against you.
- **Every + line crosses every - line in exactly one cell.**

The best board in the game, determinant **412**, is what that reasoning looks
like when it goes perfectly — 7, 8 and 9 all on one + line:

```
1 4 8
7 2 6        7, 8, 9 on the + line c-d-h
5 9 3
```

So, five rules:

1. **Move first, and open 5, 6, 7 or 8.** Anywhere: the cell provably does not
   matter yet. Opening **9 loses**, and so do 1, 2 and 3 — which is the useful
   trick here, because "bigger is better" is exactly what an opponent will guess.
2. **Play a big digit only where its - line is already weak.** A 9 sharing a
   - line with another big digit hands over a term worth hundreds.
3. **Dump 1, 2 and 3 onto - lines that already hold something big.** One small
   digit is enough to kill a line's product.
4. **Aim to finish with 7, 8 and 9 on one + line.**
5. **Defending, mirror all of it**: build a - line and poison their + lines.

Played by a program, that is worth:

| | result |
|---|---|
| against random play | **99.5%** wins |
| against all 147,456 possible defences | loses **1,026**, or **0.70%** |

Not perfect, but losing needs the opponent to find a precise refutation.

One warning. Bolting the proven move-3 answering digit onto these rules makes
them **worse** — 0.85% losses against 0.70%. That rule guarantees a winning
digit exists but says nothing about which cell, and forcing the digit while
guessing the cell goes wrong more often than counting lines does. Use the rule
for the opening, where it is complete, and ignore it after that.

## Engines

All implement the `Player` trait.

| | approach | cost | plays |
|---|---|---|---|
| `MinMax` | searches to the end, caching each board's outcome in a transposition table | ~0.3s for the full game, then instant | perfectly |
| `BruteForce` | counts how many of the 9! full boards still reachable from a move end in the mover's favour | ~10ms table build, ~50ms per opening move | well, not perfectly — it assumes the opponent plays uniformly at random |
| `Opening<P>` | plays a known winning first move, then delegates to `P` | free | as `P` does, minus its opening blunder |
| `Book` | looks the position up in a precomputed table of perfect moves | ~1µs per move, no search | perfectly, as Positive |

`MinMax` stops expanding a node the moment it reaches the best result its side
could possibly get. Because it only ever cuts off at that extreme, every cached
outcome is exact, unlike the bounds an alpha-beta window would store.

`Opening` is worth having because the tie at move one has to be broken on
something, and `BruteForce` breaks it on the best determinant still reachable —
which lands it on a 1, losing the game before it has begun. `Opening::new(BruteForce::new())`
is the same engine without that one move. It fixes nothing after it.

## Playing perfectly without searching

Row and column permutations of matching sign, and transposition, leave the
determinant alone — 36 maps in all, so the game is 36 times smaller than it
looks. Collapsing it that way, the positions Positive can actually be shown
while following a winning line are few enough to write down:

```
move 1:    1        move 5:   744
move 3:   24        move 7:  8824
                    total:   9593
```

Move 9 is forced, so it costs nothing to know. The whole strategy is 96KB, in
`assets/book.bin`, and `Book::embedded()` loads it with no solver involved:
canonicalise the board, look up the move, map it back. `Book` beats `MinMax`
as Positive, and `test_never_loses_to_any_defence` checks it against every line
Negative can pick rather than a sample.

Regenerate the table after changing how it is built:

```
cargo run --release --example gen_book
```

The opening is small enough for a person, too. After 5 in the centre, Negative's
64 replies collapse to 24 positions, and the digit to answer with turns out not
to depend on *where* Negative played at all — only on what: answer **9**, unless
Negative played 7, 8 or 9, in which case answer **8**, **7**, **8**. The cell is
the hard part, and does not compress; usually only one to three of the seven
free cells still win. Beyond move 3 no rule like this survives — `strategy`
prints the evidence.

## Running

```
cargo run --release
```

Plays 10000 games of `Book` (as Positive) against `Random`, and wins all of them.

```
cargo run --release --example openings
```

Solves all 81 opening moves and reports the value of each.

```
cargo run --release --example human
```

Checks the Sarrus decomposition and measures the five rules above, exhaustively.

```
cargo run --release --example strategy
```

Shows where the strategy compresses into rules and where it stops doing so.

## Layout

```
src/board.rs             Digit, Board, Outcome, GameState, the determinant
src/symmetry.rs          the 36 maps that leave a determinant alone
src/players/mod.rs       the Player trait and play_out
src/players/minmax.rs    perfect play
src/players/book.rs      perfect play without searching
src/players/brute_force.rs
src/players/opening.rs   a winning first move in front of another engine
src/players/random.rs
src/main.rs              the simulation
assets/book.bin          the strategy, 9593 positions
examples/openings.rs     the value of every opening move
examples/human.rs        the six Sarrus lines, and rules built on them
examples/strategy.rs     where the strategy compresses and where it does not
examples/gen_book.rs     rebuilds assets/book.bin
```
