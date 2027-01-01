import DetGame.Cert.D1
import DetGame.Cert.D2
import DetGame.Cert.D3
import DetGame.Cert.D4
import DetGame.Cert.D5
import DetGame.Cert.D6
import DetGame.Cert.D7
import DetGame.Cert.D8
import DetGame.Cert.D9

/-! Generated. Gathers the separate replies of each certificate together. -/

namespace DetGame

theorem cert1 : ∀ c ∈ (rm 4 (rm 0 allCells)), ∀ e ∈ (rm 9 (rm 1 allDigits)),
    ∃ w, reply negLeaf negOff w 6 (0 + 1 * 16 ^ 0 + 9 * 16 ^ 4) (rm 4 (rm 0 allCells)) (rm 9 (rm 1 allDigits)) c e = true := by
  intro c hc e he
  have hc : c ∈ [1, 2, 3, 5, 6, 7, 8] := hc
  have he : e ∈ [2, 3, 4, 5, 6, 7, 8] := he
  simp only [List.mem_cons, List.not_mem_nil, or_false] at hc he
  rcases hc with rfl | rfl | rfl | rfl | rfl | rfl | rfl <;>
    rcases he with rfl | rfl | rfl | rfl | rfl | rfl | rfl
  exact ⟨_, r1_12⟩; exact ⟨_, r1_13⟩; exact ⟨_, r1_14⟩; exact ⟨_, r1_15⟩; exact ⟨_, r1_16⟩; exact ⟨_, r1_17⟩; exact ⟨_, r1_18⟩
  exact ⟨_, r1_22⟩; exact ⟨_, r1_23⟩; exact ⟨_, r1_24⟩; exact ⟨_, r1_25⟩; exact ⟨_, r1_26⟩; exact ⟨_, r1_27⟩; exact ⟨_, r1_28⟩
  exact ⟨_, r1_32⟩; exact ⟨_, r1_33⟩; exact ⟨_, r1_34⟩; exact ⟨_, r1_35⟩; exact ⟨_, r1_36⟩; exact ⟨_, r1_37⟩; exact ⟨_, r1_38⟩
  exact ⟨_, r1_52⟩; exact ⟨_, r1_53⟩; exact ⟨_, r1_54⟩; exact ⟨_, r1_55⟩; exact ⟨_, r1_56⟩; exact ⟨_, r1_57⟩; exact ⟨_, r1_58⟩
  exact ⟨_, r1_62⟩; exact ⟨_, r1_63⟩; exact ⟨_, r1_64⟩; exact ⟨_, r1_65⟩; exact ⟨_, r1_66⟩; exact ⟨_, r1_67⟩; exact ⟨_, r1_68⟩
  exact ⟨_, r1_72⟩; exact ⟨_, r1_73⟩; exact ⟨_, r1_74⟩; exact ⟨_, r1_75⟩; exact ⟨_, r1_76⟩; exact ⟨_, r1_77⟩; exact ⟨_, r1_78⟩
  exact ⟨_, r1_82⟩; exact ⟨_, r1_83⟩; exact ⟨_, r1_84⟩; exact ⟨_, r1_85⟩; exact ⟨_, r1_86⟩; exact ⟨_, r1_87⟩; exact ⟨_, r1_88⟩

theorem cert2 : ∀ c ∈ (rm 4 (rm 0 allCells)), ∀ e ∈ (rm 9 (rm 2 allDigits)),
    ∃ w, reply negLeaf negOff w 6 (0 + 2 * 16 ^ 0 + 9 * 16 ^ 4) (rm 4 (rm 0 allCells)) (rm 9 (rm 2 allDigits)) c e = true := by
  intro c hc e he
  have hc : c ∈ [1, 2, 3, 5, 6, 7, 8] := hc
  have he : e ∈ [1, 3, 4, 5, 6, 7, 8] := he
  simp only [List.mem_cons, List.not_mem_nil, or_false] at hc he
  rcases hc with rfl | rfl | rfl | rfl | rfl | rfl | rfl <;>
    rcases he with rfl | rfl | rfl | rfl | rfl | rfl | rfl
  exact ⟨_, r2_11⟩; exact ⟨_, r2_13⟩; exact ⟨_, r2_14⟩; exact ⟨_, r2_15⟩; exact ⟨_, r2_16⟩; exact ⟨_, r2_17⟩; exact ⟨_, r2_18⟩
  exact ⟨_, r2_21⟩; exact ⟨_, r2_23⟩; exact ⟨_, r2_24⟩; exact ⟨_, r2_25⟩; exact ⟨_, r2_26⟩; exact ⟨_, r2_27⟩; exact ⟨_, r2_28⟩
  exact ⟨_, r2_31⟩; exact ⟨_, r2_33⟩; exact ⟨_, r2_34⟩; exact ⟨_, r2_35⟩; exact ⟨_, r2_36⟩; exact ⟨_, r2_37⟩; exact ⟨_, r2_38⟩
  exact ⟨_, r2_51⟩; exact ⟨_, r2_53⟩; exact ⟨_, r2_54⟩; exact ⟨_, r2_55⟩; exact ⟨_, r2_56⟩; exact ⟨_, r2_57⟩; exact ⟨_, r2_58⟩
  exact ⟨_, r2_61⟩; exact ⟨_, r2_63⟩; exact ⟨_, r2_64⟩; exact ⟨_, r2_65⟩; exact ⟨_, r2_66⟩; exact ⟨_, r2_67⟩; exact ⟨_, r2_68⟩
  exact ⟨_, r2_71⟩; exact ⟨_, r2_73⟩; exact ⟨_, r2_74⟩; exact ⟨_, r2_75⟩; exact ⟨_, r2_76⟩; exact ⟨_, r2_77⟩; exact ⟨_, r2_78⟩
  exact ⟨_, r2_81⟩; exact ⟨_, r2_83⟩; exact ⟨_, r2_84⟩; exact ⟨_, r2_85⟩; exact ⟨_, r2_86⟩; exact ⟨_, r2_87⟩; exact ⟨_, r2_88⟩

theorem cert3 : ∀ c ∈ (rm 5 (rm 0 allCells)), ∀ e ∈ (rm 1 (rm 3 allDigits)),
    ∃ w, reply negLeaf negOff w 6 (0 + 3 * 16 ^ 0 + 1 * 16 ^ 5) (rm 5 (rm 0 allCells)) (rm 1 (rm 3 allDigits)) c e = true := by
  intro c hc e he
  have hc : c ∈ [1, 2, 3, 4, 6, 7, 8] := hc
  have he : e ∈ [2, 4, 5, 6, 7, 8, 9] := he
  simp only [List.mem_cons, List.not_mem_nil, or_false] at hc he
  rcases hc with rfl | rfl | rfl | rfl | rfl | rfl | rfl <;>
    rcases he with rfl | rfl | rfl | rfl | rfl | rfl | rfl
  exact ⟨_, r3_12⟩; exact ⟨_, r3_14⟩; exact ⟨_, r3_15⟩; exact ⟨_, r3_16⟩; exact ⟨_, r3_17⟩; exact ⟨_, r3_18⟩; exact ⟨_, r3_19⟩
  exact ⟨_, r3_22⟩; exact ⟨_, r3_24⟩; exact ⟨_, r3_25⟩; exact ⟨_, r3_26⟩; exact ⟨_, r3_27⟩; exact ⟨_, r3_28⟩; exact ⟨_, r3_29⟩
  exact ⟨_, r3_32⟩; exact ⟨_, r3_34⟩; exact ⟨_, r3_35⟩; exact ⟨_, r3_36⟩; exact ⟨_, r3_37⟩; exact ⟨_, r3_38⟩; exact ⟨_, r3_39⟩
  exact ⟨_, r3_42⟩; exact ⟨_, r3_44⟩; exact ⟨_, r3_45⟩; exact ⟨_, r3_46⟩; exact ⟨_, r3_47⟩; exact ⟨_, r3_48⟩; exact ⟨_, r3_49⟩
  exact ⟨_, r3_62⟩; exact ⟨_, r3_64⟩; exact ⟨_, r3_65⟩; exact ⟨_, r3_66⟩; exact ⟨_, r3_67⟩; exact ⟨_, r3_68⟩; exact ⟨_, r3_69⟩
  exact ⟨_, r3_72⟩; exact ⟨_, r3_74⟩; exact ⟨_, r3_75⟩; exact ⟨_, r3_76⟩; exact ⟨_, r3_77⟩; exact ⟨_, r3_78⟩; exact ⟨_, r3_79⟩
  exact ⟨_, r3_82⟩; exact ⟨_, r3_84⟩; exact ⟨_, r3_85⟩; exact ⟨_, r3_86⟩; exact ⟨_, r3_87⟩; exact ⟨_, r3_88⟩; exact ⟨_, r3_89⟩

theorem cert4 : ∀ c ∈ (rm 0 allCells), ∀ e ∈ (rm 4 allDigits),
    ∃ w, reply posLeaf posOff w 7 (0 + 4 * 16 ^ 0) (rm 0 allCells) (rm 4 allDigits) c e = true := by
  intro c hc e he
  have hc : c ∈ [1, 2, 3, 4, 5, 6, 7, 8] := hc
  have he : e ∈ [1, 2, 3, 5, 6, 7, 8, 9] := he
  simp only [List.mem_cons, List.not_mem_nil, or_false] at hc he
  rcases hc with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;>
    rcases he with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  exact ⟨_, r4_11⟩; exact ⟨_, r4_12⟩; exact ⟨_, r4_13⟩; exact ⟨_, r4_15⟩; exact ⟨_, r4_16⟩; exact ⟨_, r4_17⟩; exact ⟨_, r4_18⟩; exact ⟨_, r4_19⟩
  exact ⟨_, r4_21⟩; exact ⟨_, r4_22⟩; exact ⟨_, r4_23⟩; exact ⟨_, r4_25⟩; exact ⟨_, r4_26⟩; exact ⟨_, r4_27⟩; exact ⟨_, r4_28⟩; exact ⟨_, r4_29⟩
  exact ⟨_, r4_31⟩; exact ⟨_, r4_32⟩; exact ⟨_, r4_33⟩; exact ⟨_, r4_35⟩; exact ⟨_, r4_36⟩; exact ⟨_, r4_37⟩; exact ⟨_, r4_38⟩; exact ⟨_, r4_39⟩
  exact ⟨_, r4_41⟩; exact ⟨_, r4_42⟩; exact ⟨_, r4_43⟩; exact ⟨_, r4_45⟩; exact ⟨_, r4_46⟩; exact ⟨_, r4_47⟩; exact ⟨_, r4_48⟩; exact ⟨_, r4_49⟩
  exact ⟨_, r4_51⟩; exact ⟨_, r4_52⟩; exact ⟨_, r4_53⟩; exact ⟨_, r4_55⟩; exact ⟨_, r4_56⟩; exact ⟨_, r4_57⟩; exact ⟨_, r4_58⟩; exact ⟨_, r4_59⟩
  exact ⟨_, r4_61⟩; exact ⟨_, r4_62⟩; exact ⟨_, r4_63⟩; exact ⟨_, r4_65⟩; exact ⟨_, r4_66⟩; exact ⟨_, r4_67⟩; exact ⟨_, r4_68⟩; exact ⟨_, r4_69⟩
  exact ⟨_, r4_71⟩; exact ⟨_, r4_72⟩; exact ⟨_, r4_73⟩; exact ⟨_, r4_75⟩; exact ⟨_, r4_76⟩; exact ⟨_, r4_77⟩; exact ⟨_, r4_78⟩; exact ⟨_, r4_79⟩
  exact ⟨_, r4_81⟩; exact ⟨_, r4_82⟩; exact ⟨_, r4_83⟩; exact ⟨_, r4_85⟩; exact ⟨_, r4_86⟩; exact ⟨_, r4_87⟩; exact ⟨_, r4_88⟩; exact ⟨_, r4_89⟩

theorem cert5 : ∀ c ∈ (rm 0 allCells), ∀ e ∈ (rm 5 allDigits),
    ∃ w, reply posLeaf posOff w 7 (0 + 5 * 16 ^ 0) (rm 0 allCells) (rm 5 allDigits) c e = true := by
  intro c hc e he
  have hc : c ∈ [1, 2, 3, 4, 5, 6, 7, 8] := hc
  have he : e ∈ [1, 2, 3, 4, 6, 7, 8, 9] := he
  simp only [List.mem_cons, List.not_mem_nil, or_false] at hc he
  rcases hc with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;>
    rcases he with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  exact ⟨_, r5_11⟩; exact ⟨_, r5_12⟩; exact ⟨_, r5_13⟩; exact ⟨_, r5_14⟩; exact ⟨_, r5_16⟩; exact ⟨_, r5_17⟩; exact ⟨_, r5_18⟩; exact ⟨_, r5_19⟩
  exact ⟨_, r5_21⟩; exact ⟨_, r5_22⟩; exact ⟨_, r5_23⟩; exact ⟨_, r5_24⟩; exact ⟨_, r5_26⟩; exact ⟨_, r5_27⟩; exact ⟨_, r5_28⟩; exact ⟨_, r5_29⟩
  exact ⟨_, r5_31⟩; exact ⟨_, r5_32⟩; exact ⟨_, r5_33⟩; exact ⟨_, r5_34⟩; exact ⟨_, r5_36⟩; exact ⟨_, r5_37⟩; exact ⟨_, r5_38⟩; exact ⟨_, r5_39⟩
  exact ⟨_, r5_41⟩; exact ⟨_, r5_42⟩; exact ⟨_, r5_43⟩; exact ⟨_, r5_44⟩; exact ⟨_, r5_46⟩; exact ⟨_, r5_47⟩; exact ⟨_, r5_48⟩; exact ⟨_, r5_49⟩
  exact ⟨_, r5_51⟩; exact ⟨_, r5_52⟩; exact ⟨_, r5_53⟩; exact ⟨_, r5_54⟩; exact ⟨_, r5_56⟩; exact ⟨_, r5_57⟩; exact ⟨_, r5_58⟩; exact ⟨_, r5_59⟩
  exact ⟨_, r5_61⟩; exact ⟨_, r5_62⟩; exact ⟨_, r5_63⟩; exact ⟨_, r5_64⟩; exact ⟨_, r5_66⟩; exact ⟨_, r5_67⟩; exact ⟨_, r5_68⟩; exact ⟨_, r5_69⟩
  exact ⟨_, r5_71⟩; exact ⟨_, r5_72⟩; exact ⟨_, r5_73⟩; exact ⟨_, r5_74⟩; exact ⟨_, r5_76⟩; exact ⟨_, r5_77⟩; exact ⟨_, r5_78⟩; exact ⟨_, r5_79⟩
  exact ⟨_, r5_81⟩; exact ⟨_, r5_82⟩; exact ⟨_, r5_83⟩; exact ⟨_, r5_84⟩; exact ⟨_, r5_86⟩; exact ⟨_, r5_87⟩; exact ⟨_, r5_88⟩; exact ⟨_, r5_89⟩

theorem cert6 : ∀ c ∈ (rm 0 allCells), ∀ e ∈ (rm 6 allDigits),
    ∃ w, reply posLeaf posOff w 7 (0 + 6 * 16 ^ 0) (rm 0 allCells) (rm 6 allDigits) c e = true := by
  intro c hc e he
  have hc : c ∈ [1, 2, 3, 4, 5, 6, 7, 8] := hc
  have he : e ∈ [1, 2, 3, 4, 5, 7, 8, 9] := he
  simp only [List.mem_cons, List.not_mem_nil, or_false] at hc he
  rcases hc with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;>
    rcases he with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  exact ⟨_, r6_11⟩; exact ⟨_, r6_12⟩; exact ⟨_, r6_13⟩; exact ⟨_, r6_14⟩; exact ⟨_, r6_15⟩; exact ⟨_, r6_17⟩; exact ⟨_, r6_18⟩; exact ⟨_, r6_19⟩
  exact ⟨_, r6_21⟩; exact ⟨_, r6_22⟩; exact ⟨_, r6_23⟩; exact ⟨_, r6_24⟩; exact ⟨_, r6_25⟩; exact ⟨_, r6_27⟩; exact ⟨_, r6_28⟩; exact ⟨_, r6_29⟩
  exact ⟨_, r6_31⟩; exact ⟨_, r6_32⟩; exact ⟨_, r6_33⟩; exact ⟨_, r6_34⟩; exact ⟨_, r6_35⟩; exact ⟨_, r6_37⟩; exact ⟨_, r6_38⟩; exact ⟨_, r6_39⟩
  exact ⟨_, r6_41⟩; exact ⟨_, r6_42⟩; exact ⟨_, r6_43⟩; exact ⟨_, r6_44⟩; exact ⟨_, r6_45⟩; exact ⟨_, r6_47⟩; exact ⟨_, r6_48⟩; exact ⟨_, r6_49⟩
  exact ⟨_, r6_51⟩; exact ⟨_, r6_52⟩; exact ⟨_, r6_53⟩; exact ⟨_, r6_54⟩; exact ⟨_, r6_55⟩; exact ⟨_, r6_57⟩; exact ⟨_, r6_58⟩; exact ⟨_, r6_59⟩
  exact ⟨_, r6_61⟩; exact ⟨_, r6_62⟩; exact ⟨_, r6_63⟩; exact ⟨_, r6_64⟩; exact ⟨_, r6_65⟩; exact ⟨_, r6_67⟩; exact ⟨_, r6_68⟩; exact ⟨_, r6_69⟩
  exact ⟨_, r6_71⟩; exact ⟨_, r6_72⟩; exact ⟨_, r6_73⟩; exact ⟨_, r6_74⟩; exact ⟨_, r6_75⟩; exact ⟨_, r6_77⟩; exact ⟨_, r6_78⟩; exact ⟨_, r6_79⟩
  exact ⟨_, r6_81⟩; exact ⟨_, r6_82⟩; exact ⟨_, r6_83⟩; exact ⟨_, r6_84⟩; exact ⟨_, r6_85⟩; exact ⟨_, r6_87⟩; exact ⟨_, r6_88⟩; exact ⟨_, r6_89⟩

theorem cert7 : ∀ c ∈ (rm 0 allCells), ∀ e ∈ (rm 7 allDigits),
    ∃ w, reply posLeaf posOff w 7 (0 + 7 * 16 ^ 0) (rm 0 allCells) (rm 7 allDigits) c e = true := by
  intro c hc e he
  have hc : c ∈ [1, 2, 3, 4, 5, 6, 7, 8] := hc
  have he : e ∈ [1, 2, 3, 4, 5, 6, 8, 9] := he
  simp only [List.mem_cons, List.not_mem_nil, or_false] at hc he
  rcases hc with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;>
    rcases he with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  exact ⟨_, r7_11⟩; exact ⟨_, r7_12⟩; exact ⟨_, r7_13⟩; exact ⟨_, r7_14⟩; exact ⟨_, r7_15⟩; exact ⟨_, r7_16⟩; exact ⟨_, r7_18⟩; exact ⟨_, r7_19⟩
  exact ⟨_, r7_21⟩; exact ⟨_, r7_22⟩; exact ⟨_, r7_23⟩; exact ⟨_, r7_24⟩; exact ⟨_, r7_25⟩; exact ⟨_, r7_26⟩; exact ⟨_, r7_28⟩; exact ⟨_, r7_29⟩
  exact ⟨_, r7_31⟩; exact ⟨_, r7_32⟩; exact ⟨_, r7_33⟩; exact ⟨_, r7_34⟩; exact ⟨_, r7_35⟩; exact ⟨_, r7_36⟩; exact ⟨_, r7_38⟩; exact ⟨_, r7_39⟩
  exact ⟨_, r7_41⟩; exact ⟨_, r7_42⟩; exact ⟨_, r7_43⟩; exact ⟨_, r7_44⟩; exact ⟨_, r7_45⟩; exact ⟨_, r7_46⟩; exact ⟨_, r7_48⟩; exact ⟨_, r7_49⟩
  exact ⟨_, r7_51⟩; exact ⟨_, r7_52⟩; exact ⟨_, r7_53⟩; exact ⟨_, r7_54⟩; exact ⟨_, r7_55⟩; exact ⟨_, r7_56⟩; exact ⟨_, r7_58⟩; exact ⟨_, r7_59⟩
  exact ⟨_, r7_61⟩; exact ⟨_, r7_62⟩; exact ⟨_, r7_63⟩; exact ⟨_, r7_64⟩; exact ⟨_, r7_65⟩; exact ⟨_, r7_66⟩; exact ⟨_, r7_68⟩; exact ⟨_, r7_69⟩
  exact ⟨_, r7_71⟩; exact ⟨_, r7_72⟩; exact ⟨_, r7_73⟩; exact ⟨_, r7_74⟩; exact ⟨_, r7_75⟩; exact ⟨_, r7_76⟩; exact ⟨_, r7_78⟩; exact ⟨_, r7_79⟩
  exact ⟨_, r7_81⟩; exact ⟨_, r7_82⟩; exact ⟨_, r7_83⟩; exact ⟨_, r7_84⟩; exact ⟨_, r7_85⟩; exact ⟨_, r7_86⟩; exact ⟨_, r7_88⟩; exact ⟨_, r7_89⟩

theorem cert8 : ∀ c ∈ (rm 0 allCells), ∀ e ∈ (rm 8 allDigits),
    ∃ w, reply posLeaf posOff w 7 (0 + 8 * 16 ^ 0) (rm 0 allCells) (rm 8 allDigits) c e = true := by
  intro c hc e he
  have hc : c ∈ [1, 2, 3, 4, 5, 6, 7, 8] := hc
  have he : e ∈ [1, 2, 3, 4, 5, 6, 7, 9] := he
  simp only [List.mem_cons, List.not_mem_nil, or_false] at hc he
  rcases hc with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;>
    rcases he with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  exact ⟨_, r8_11⟩; exact ⟨_, r8_12⟩; exact ⟨_, r8_13⟩; exact ⟨_, r8_14⟩; exact ⟨_, r8_15⟩; exact ⟨_, r8_16⟩; exact ⟨_, r8_17⟩; exact ⟨_, r8_19⟩
  exact ⟨_, r8_21⟩; exact ⟨_, r8_22⟩; exact ⟨_, r8_23⟩; exact ⟨_, r8_24⟩; exact ⟨_, r8_25⟩; exact ⟨_, r8_26⟩; exact ⟨_, r8_27⟩; exact ⟨_, r8_29⟩
  exact ⟨_, r8_31⟩; exact ⟨_, r8_32⟩; exact ⟨_, r8_33⟩; exact ⟨_, r8_34⟩; exact ⟨_, r8_35⟩; exact ⟨_, r8_36⟩; exact ⟨_, r8_37⟩; exact ⟨_, r8_39⟩
  exact ⟨_, r8_41⟩; exact ⟨_, r8_42⟩; exact ⟨_, r8_43⟩; exact ⟨_, r8_44⟩; exact ⟨_, r8_45⟩; exact ⟨_, r8_46⟩; exact ⟨_, r8_47⟩; exact ⟨_, r8_49⟩
  exact ⟨_, r8_51⟩; exact ⟨_, r8_52⟩; exact ⟨_, r8_53⟩; exact ⟨_, r8_54⟩; exact ⟨_, r8_55⟩; exact ⟨_, r8_56⟩; exact ⟨_, r8_57⟩; exact ⟨_, r8_59⟩
  exact ⟨_, r8_61⟩; exact ⟨_, r8_62⟩; exact ⟨_, r8_63⟩; exact ⟨_, r8_64⟩; exact ⟨_, r8_65⟩; exact ⟨_, r8_66⟩; exact ⟨_, r8_67⟩; exact ⟨_, r8_69⟩
  exact ⟨_, r8_71⟩; exact ⟨_, r8_72⟩; exact ⟨_, r8_73⟩; exact ⟨_, r8_74⟩; exact ⟨_, r8_75⟩; exact ⟨_, r8_76⟩; exact ⟨_, r8_77⟩; exact ⟨_, r8_79⟩
  exact ⟨_, r8_81⟩; exact ⟨_, r8_82⟩; exact ⟨_, r8_83⟩; exact ⟨_, r8_84⟩; exact ⟨_, r8_85⟩; exact ⟨_, r8_86⟩; exact ⟨_, r8_87⟩; exact ⟨_, r8_89⟩

theorem cert9 : ∀ c ∈ (rm 4 (rm 0 allCells)), ∀ e ∈ (rm 1 (rm 9 allDigits)),
    ∃ w, reply negLeaf negOff w 6 (0 + 9 * 16 ^ 0 + 1 * 16 ^ 4) (rm 4 (rm 0 allCells)) (rm 1 (rm 9 allDigits)) c e = true := by
  intro c hc e he
  have hc : c ∈ [1, 2, 3, 5, 6, 7, 8] := hc
  have he : e ∈ [2, 3, 4, 5, 6, 7, 8] := he
  simp only [List.mem_cons, List.not_mem_nil, or_false] at hc he
  rcases hc with rfl | rfl | rfl | rfl | rfl | rfl | rfl <;>
    rcases he with rfl | rfl | rfl | rfl | rfl | rfl | rfl
  exact ⟨_, r9_12⟩; exact ⟨_, r9_13⟩; exact ⟨_, r9_14⟩; exact ⟨_, r9_15⟩; exact ⟨_, r9_16⟩; exact ⟨_, r9_17⟩; exact ⟨_, r9_18⟩
  exact ⟨_, r9_22⟩; exact ⟨_, r9_23⟩; exact ⟨_, r9_24⟩; exact ⟨_, r9_25⟩; exact ⟨_, r9_26⟩; exact ⟨_, r9_27⟩; exact ⟨_, r9_28⟩
  exact ⟨_, r9_32⟩; exact ⟨_, r9_33⟩; exact ⟨_, r9_34⟩; exact ⟨_, r9_35⟩; exact ⟨_, r9_36⟩; exact ⟨_, r9_37⟩; exact ⟨_, r9_38⟩
  exact ⟨_, r9_52⟩; exact ⟨_, r9_53⟩; exact ⟨_, r9_54⟩; exact ⟨_, r9_55⟩; exact ⟨_, r9_56⟩; exact ⟨_, r9_57⟩; exact ⟨_, r9_58⟩
  exact ⟨_, r9_62⟩; exact ⟨_, r9_63⟩; exact ⟨_, r9_64⟩; exact ⟨_, r9_65⟩; exact ⟨_, r9_66⟩; exact ⟨_, r9_67⟩; exact ⟨_, r9_68⟩
  exact ⟨_, r9_72⟩; exact ⟨_, r9_73⟩; exact ⟨_, r9_74⟩; exact ⟨_, r9_75⟩; exact ⟨_, r9_76⟩; exact ⟨_, r9_77⟩; exact ⟨_, r9_78⟩
  exact ⟨_, r9_82⟩; exact ⟨_, r9_83⟩; exact ⟨_, r9_84⟩; exact ⟨_, r9_85⟩; exact ⟨_, r9_86⟩; exact ⟨_, r9_87⟩; exact ⟨_, r9_88⟩

end DetGame
