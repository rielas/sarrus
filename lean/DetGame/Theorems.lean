import DetGame.Symmetry
import DetGame.Cert.All

/-! # The theorems -/

namespace DetGame

theorem legal_start {c : Fin 9} {d : Nat} (h1 : 1 ≤ d) (h9 : d ≤ 9) : Legal empty c d :=
  ⟨rfl, h1, h9, fun _ => by simp only [empty]; omega⟩

theorem inv_open (d : Nat) (h1 : 1 ≤ d) (h9 : d ≤ 9) :
    Inv (0 + d * 16 ^ 0) (rm 0 allCells) (rm d allDigits) (play empty 0 d) :=
  Inv.start.step (c := 0) (legal_start h1 h9)

/-- Opening 4, 5, 6, 7 or 8 in the first cell wins for Positive. -/
theorem wins_at_zero (d : Nat) (h4 : 4 ≤ d) (h8 : d ≤ 8) :
    CanForce Positive 8 false (play empty 0 d) := by
  have : d = 4 ∨ d = 5 ∨ d = 6 ∨ d = 7 ∨ d = 8 := by omega
  rcases this with rfl | rfl | rfl | rfl | rfl
  · exact replies_sound posLeaf_sound (inv_open 4 (by decide) (by decide)) cert4
  · exact replies_sound posLeaf_sound (inv_open 5 (by decide) (by decide)) cert5
  · exact replies_sound posLeaf_sound (inv_open 6 (by decide) (by decide)) cert6
  · exact replies_sound posLeaf_sound (inv_open 7 (by decide) (by decide)) cert7
  · exact replies_sound posLeaf_sound (inv_open 8 (by decide) (by decide)) cert8

/-- Opening 1, 2, 3 or 9 in the first cell wins for Negative. -/
theorem loses_at_zero (d : Nat) (h : d = 1 ∨ d = 2 ∨ d = 3 ∨ d = 9) :
    CanForce Negative 8 true (play empty 0 d) := by
  rcases h with rfl | rfl | rfl | rfl
  · have hI := inv_open 1 (by decide) (by decide)
    have hl : Legal (play empty 0 1) 4 9 := hI.legal.2 ⟨mem_iff.1 (by decide), mem_iff.1 (by decide)⟩
    exact ⟨_, _, hl, replies_sound negLeaf_sound (hI.step hl) cert1⟩
  · have hI := inv_open 2 (by decide) (by decide)
    have hl : Legal (play empty 0 2) 4 9 := hI.legal.2 ⟨mem_iff.1 (by decide), mem_iff.1 (by decide)⟩
    exact ⟨_, _, hl, replies_sound negLeaf_sound (hI.step hl) cert2⟩
  · have hI := inv_open 3 (by decide) (by decide)
    have hl : Legal (play empty 0 3) 5 1 := hI.legal.2 ⟨mem_iff.1 (by decide), mem_iff.1 (by decide)⟩
    exact ⟨_, _, hl, replies_sound negLeaf_sound (hI.step hl) cert3⟩
  · have hI := inv_open 9 (by decide) (by decide)
    have hl : Legal (play empty 0 9) 4 1 := hI.legal.2 ⟨mem_iff.1 (by decide), mem_iff.1 (by decide)⟩
    exact ⟨_, _, hl, replies_sound negLeaf_sound (hI.step hl) cert9⟩

/-- **Positive wins the game**: from the empty board, moving first, Positive can
make the determinant positive against every defence. -/
theorem positive_wins : CanForce Positive 9 true empty :=
  ⟨0, 4, legal_start (by decide) (by decide), wins_at_zero 4 (by decide) (by decide)⟩

/-- **Which openings win**: a 4, 5, 6, 7 or 8, and the cell does not matter. -/
theorem opening_wins_iff (c : Fin 9) (d : Nat) (h1 : 1 ≤ d) (h9 : d ≤ 9) :
    CanForce Positive 8 false (play empty c d) ↔ 4 ≤ d ∧ d ≤ 8 := by
  constructor
  · intro h
    by_cases hd : d = 1 ∨ d = 2 ∨ d = 3 ∨ d = 9
    · exact (CanForce.exclusive (fun b (hp : 0 < det b) (hn : det b < 0) => by omega) 8 false _ h
        (from_zero negative_shift c (loses_at_zero d hd))).elim
    · omega
  · rintro ⟨h4, h8⟩
    exact from_zero positive_shift c (wins_at_zero d h4 h8)

/-- **Which openings lose**: after a 1, 2, 3 or 9 anywhere, Negative can force a
win, not merely a draw. -/
theorem opening_loses_iff (c : Fin 9) (d : Nat) (h1 : 1 ≤ d) (h9 : d ≤ 9) :
    CanForce Negative 8 true (play empty c d) ↔ d = 1 ∨ d = 2 ∨ d = 3 ∨ d = 9 := by
  constructor
  · intro h
    by_cases hd : 4 ≤ d ∧ d ≤ 8
    · exact (CanForce.exclusive (fun b (hp : 0 < det b) (hn : det b < 0) => by omega) 8 false _
        ((opening_wins_iff c d h1 h9).2 hd) h).elim
    · omega
  · intro hd
    exact from_zero negative_shift c (loses_at_zero d hd)

end DetGame

#print axioms DetGame.positive_wins
#print axioms DetGame.opening_wins_iff
#print axioms DetGame.opening_loses_iff
