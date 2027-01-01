import DetGame.Game

/-!
# The opening cell does not matter

Cyclic shifts of the rows and of the columns leave the determinant alone, and
between them they carry any cell to any other.
-/

namespace DetGame

/-- The shift that carries cell `c` to cell 0, and its inverse. -/
def shift (c i : Fin 9) : Fin 9 :=
  ⟨3 * ((i.val / 3 + 3 - c.val / 3) % 3) + (i.val % 3 + 3 - c.val % 3) % 3, by omega⟩

def unshift (c i : Fin 9) : Fin 9 :=
  ⟨3 * ((i.val / 3 + c.val / 3) % 3) + (i.val % 3 + c.val % 3) % 3, by omega⟩

theorem shift_unshift : ∀ c i, shift c (unshift c i) = i := by decide
theorem unshift_shift : ∀ c i, unshift c (shift c i) = i := by decide
theorem unshift_zero : ∀ c, unshift c 0 = c := by decide

theorem shift_eq_iff (c i j : Fin 9) : shift c i = j ↔ i = unshift c j := by
  constructor
  · rintro rfl; exact (unshift_shift c i).symm
  · rintro rfl; exact shift_unshift c j

theorem play_shift (c e : Fin 9) (d : Nat) (b : Board) :
    play b e d ∘ shift c = play (b ∘ shift c) (unshift c e) d := by
  funext i; simp only [play, Function.comp, shift_eq_iff]

theorem legal_shift {c e : Fin 9} {d : Nat} {b : Board} (h : Legal b e d) :
    Legal (b ∘ shift c) (unshift c e) d :=
  ⟨by simp only [Function.comp, shift_unshift]; exact h.1, h.2.1, h.2.2.1, fun i => h.2.2.2 _⟩

theorem legal_unshift {c e : Fin 9} {d : Nat} {b : Board} (h : Legal (b ∘ shift c) e d) :
    Legal b (shift c e) d :=
  ⟨h.1, h.2.1, h.2.2.1, fun i => by
    have := h.2.2.2 (unshift c i); simpa only [Function.comp, shift_unshift] using this⟩

theorem CanForce.shift {G : Board → Prop} {c : Fin 9} (hG : ∀ b, G b → G (b ∘ shift c)) :
    ∀ n t b, CanForce G n t b → CanForce G n t (b ∘ DetGame.shift c)
  | 0, _, b, h => hG b h
  | n + 1, true, _, ⟨e, d, hl, h⟩ =>
      ⟨unshift c e, d, legal_shift hl, by
        rw [← play_shift]; exact CanForce.shift hG n false _ h⟩
  | n + 1, false, _, h => fun e d hl => by
      have := CanForce.shift hG n true _ (h _ d (legal_unshift hl))
      rwa [play_shift, unshift_shift] at this

theorem det_shift (c : Fin 9) (b : Board) : det (b ∘ shift c) = det b := by
  have hc : c = 0 ∨ c = 1 ∨ c = 2 ∨ c = 3 ∨ c = 4 ∨ c = 5 ∨ c = 6 ∨ c = 7 ∨ c = 8 := by
    revert c; decide
  rcases hc with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;>
  simp [det, Function.comp, shift] <;> grind

theorem positive_shift (c : Fin 9) (b : Board) (h : Positive b) : Positive (b ∘ shift c) := by
  unfold Positive; rw [det_shift]; exact h

theorem negative_shift (c : Fin 9) (b : Board) (h : Negative b) : Negative (b ∘ shift c) := by
  unfold Negative; rw [det_shift]; exact h

theorem from_zero {G : Board → Prop} (hG : ∀ c b, G b → G (b ∘ shift c)) (c : Fin 9)
    {n t d} (h : CanForce G n t (play empty 0 d)) : CanForce G n t (play empty c d) := by
  have := CanForce.shift (hG c) n t _ h
  rw [play_shift, unshift_zero] at this
  exact this

end DetGame
