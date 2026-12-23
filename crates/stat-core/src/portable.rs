//! Elementary functions that give the same bits on every platform.
//!
//! `f64::exp`, `ln`, `sin` and the like call the platform's maths library,
//! and those libraries (glibc, Apple's libm, the Windows C runtime) may
//! differ in the last bit. That is harmless for an estimate, but a seeded
//! random stream must not depend on it: one rejected draw in an
//! accept–reject step, or one value on the other side of a cut-off, shifts
//! every later draw, so the same seed would give different data on
//! different systems. The random generator ([`crate::rng`]), the random
//! draws of the distribution catalog and the generated sample tables use
//! these versions instead, which come from the `libm` crate (a pure-Rust
//! port of the musl library, MIT licence): the same code, and so the same
//! results, everywhere. (`sqrt` is correctly rounded by IEEE 754 on every
//! platform and needs no replacement.)

/// Portable elementary functions on `f64` (see the module documentation);
/// each has the meaning of the `f64` method of the same name without `p_`.
pub trait PortableMath {
    /// `eˣ`.
    fn p_exp(self) -> Self;
    /// Natural logarithm.
    fn p_ln(self) -> Self;
    /// Base-10 logarithm.
    fn p_log10(self) -> Self;
    /// Sine (radians).
    fn p_sin(self) -> Self;
    /// Cosine (radians).
    fn p_cos(self) -> Self;
    /// `ln(1 + self)`, accurate for small `self`.
    fn p_ln_1p(self) -> Self;
    /// Hyperbolic tangent.
    fn p_tanh(self) -> Self;
    /// `self` raised to `y`.
    fn p_powf(self, y: Self) -> Self;
    /// `√(self² + y²)` without overflow.
    fn p_hypot(self, y: Self) -> Self;
    /// Four-quadrant arctangent of `self / x`.
    fn p_atan2(self, x: Self) -> Self;
}

impl PortableMath for f64 {
    fn p_exp(self) -> f64 {
        libm::exp(self)
    }
    fn p_ln(self) -> f64 {
        libm::log(self)
    }
    fn p_log10(self) -> f64 {
        libm::log10(self)
    }
    fn p_sin(self) -> f64 {
        libm::sin(self)
    }
    fn p_cos(self) -> f64 {
        libm::cos(self)
    }
    fn p_ln_1p(self) -> f64 {
        libm::log1p(self)
    }
    fn p_tanh(self) -> f64 {
        libm::tanh(self)
    }
    fn p_powf(self, y: f64) -> f64 {
        libm::pow(self, y)
    }
    fn p_hypot(self, y: f64) -> f64 {
        libm::hypot(self, y)
    }
    fn p_atan2(self, x: f64) -> f64 {
        libm::atan2(self, x)
    }
}

#[cfg(test)]
mod tests {
    use super::PortableMath;

    #[test]
    fn portable_functions_agree_with_the_standard_ones_to_an_ulp_or_two() {
        let close = |a: f64, b: f64| (a - b).abs() <= 4.0 * f64::EPSILON * b.abs().max(f64::MIN_POSITIVE);
        for &x in &[1e-300, 1e-8, 0.3, 1.0, 2.5, 17.0, 700.0] {
            assert!(close(x.p_exp(), x.exp()) || x > 709.0, "exp {x}");
            assert!(close(x.p_ln(), x.ln()) || x == 1.0, "ln {x}");
            assert!(close(x.p_log10(), x.log10()) || x == 1.0, "log10 {x}");
            assert!(close(x.p_sin(), x.sin()) && close(x.p_cos(), x.cos()), "trig {x}");
            assert!(close(x.p_tanh(), x.tanh()), "tanh {x}");
            assert!(close(x.p_ln_1p(), x.ln_1p()), "ln_1p {x}");
            // Not against `powf`: the Windows C runtime's `pow` is several
            // ulps out for tiny bases (1e-300^0.7), which is why this module exists.
            let pow = (0.7 * x.p_ln()).p_exp();
            assert!((x.p_powf(0.7) - pow).abs() <= 1e-13 * pow, "pow {x}");
            assert!(close(x.p_hypot(3.0), x.hypot(3.0)) && close(x.p_atan2(2.0), x.atan2(2.0)), "{x}");
        }
        assert_eq!(1.0f64.p_ln(), 0.0);
        assert_eq!(0.0f64.p_exp(), 1.0);
    }
}
