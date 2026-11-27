/-
Copyright (c) 2026 Nguyen Vu Khang. All rights reserved.
Released under Apache 2.0 license as described in the file LICENSE.
Authors: Nguyen Vu Khang
-/
module

public import Mathlib.Algebra.Ring.Int.Defs
public import Mathlib.Algebra.Ring.Parity
public import Mathlib.Data.Rat.Init

import Mathlib.Algebra.Order.Monoid.NatCast
import Mathlib.Data.Nat.Prime.Basic
import Mathlib.Data.Rat.Lemmas

/-! Easy Calculations for Rational Numbers. -/

public section
namespace EasyCalc
namespace Rat

/-- If a Rational number has an even denominator, then its numerator must be odd. -/
theorem even_den_odd_num {q : ℚ} (hq : Even q.den) : Odd q.num
  := by --
  rw [<-Int.natAbs_odd]
  let a := q.num.natAbs
  let b := q.den
  by_contra ha₂
  rw [Nat.not_odd_iff_even] at ha₂
  have h : 2 ∣ a.gcd b := Nat.dvd_gcd ha₂.two_dvd hq.two_dvd
  rw [q.reduced] at h
  exact (Nat.two_dvd_ne_zero.mpr rfl) h -- ∎

/-- If we have a fraction made from dividing an odd integer by 2, then its
  denominator is 2. -/
theorem odd_div_two_den_two {n : ℤ} : Odd n → ((n : ℚ) / 2).den = 2
  := by --
  intro hn
  rw [<-Int.ofNat_inj]
  refine Rat.den_div_eq_of_coprime zero_lt_two ?_
  rw [Int.natAbs_natCast]
  exact Odd.coprime_two_right hn.natAbs -- ∎

end Rat
end EasyCalc
end
