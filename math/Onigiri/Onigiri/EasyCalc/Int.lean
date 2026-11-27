/-
Copyright (c) 2026 Nguyen Vu Khang. All rights reserved.
Released under Apache 2.0 license as described in the file LICENSE.
Authors: Nguyen Vu Khang
-/
module

public import Mathlib.Algebra.Ring.Int.Defs
public import Mathlib.Algebra.Ring.Parity
public import Mathlib.Data.Rat.Init

import Mathlib.Algebra.Ring.Int.Parity

/-! Easy Calculations for Natural Numbers. -/

public section
namespace EasyCalc
namespace Int

/-- The factor of an odd number is odd. -/
theorem odd_dvd_odd {a d : ℤ} : Odd a → d ∣ a → Odd d
  := by --
  intro ha₁ ⟨n, hn⟩
  by_contra hd
  rw [Int.not_odd_iff_even] at hd
  have ha₂ : Even a := by
    rw [hn]
    exact Even.mul_right hd n
  rw [<-Int.not_odd_iff_even] at ha₂
  exact ha₂ ha₁ -- ∎

end Int
end EasyCalc
end
