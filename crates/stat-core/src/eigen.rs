//! Eigen-decompositions of small dense symmetric matrices (a few hundred
//! rows at most): covariance, correlation and SSCP matrices, and the
//! symmetric-definite generalized problems of multivariate analysis.
//!
//! * [`symmetric_eigen`]: `A = V Λ Vᵀ` by cyclic Jacobi rotations (Golub &
//!   Van Loan, *Matrix Computations*, 4th ed., §8.5). Jacobi is slower than
//!   tridiagonal QR but delivers small eigenvalues to high relative accuracy,
//!   which matters for nearly singular covariance matrices.
//! * [`generalized_symmetric_eigen`]: `A v = λ B v` with `A` symmetric and
//!   `B` symmetric positive definite, reduced to a standard problem through
//!   the Cholesky factor `B = L Lᵀ`: `(L⁻¹ A L⁻ᵀ) w = λ w`, `v = L⁻ᵀ w`
//!   (Golub & Van Loan §8.7.2). The eigenvectors are `B`-orthonormal:
//!   `Vᵀ B V = I`. This is the eigen-analysis of `E⁻¹H` in MANOVA and of
//!   `W⁻¹B` in canonical discriminant analysis.
//!
//! Matrices are row vectors (`Vec<Vec<f64>>`, each inner vector a row).

use crate::matrix::{scale_by_power_of_two, unit_scale_exponent};
use crate::{Result, StatError};

/// Eigenvalues (largest first) and unit eigenvectors of a symmetric matrix.
///
/// Returns `(values, vectors)` where `vectors[k]` is the eigenvector of
/// `values[k]`. Each eigenvector's largest-magnitude component is made
/// positive, so the signs are reproducible. Only the lower triangle need be
/// exact; the matrix is symmetrized as `(A + Aᵀ)/2` first.
///
/// # Errors
/// A non-square matrix or a non-finite element.
pub fn symmetric_eigen(a: &[Vec<f64>]) -> Result<(Vec<f64>, Vec<Vec<f64>>)> {
    let (values, v) = jacobi(a, true)?;
    let n = values.len();
    let mut pairs: Vec<(f64, Vec<f64>)> = (0..n)
        .map(|i| {
            let mut vec: Vec<f64> = v.iter().map(|row| row[i]).collect();
            orient(&mut vec);
            (values[i], vec)
        })
        .collect();
    pairs.sort_by(|a, b| b.0.total_cmp(&a.0));
    Ok(pairs.into_iter().unzip())
}

/// Eigenvalues (largest first) of a symmetric matrix: the values of
/// [`symmetric_eigen`], bit for bit, without accumulating the vectors.
///
/// # Errors
/// As [`symmetric_eigen`].
pub fn symmetric_eigenvalues(a: &[Vec<f64>]) -> Result<Vec<f64>> {
    let (mut values, _) = jacobi(a, false)?;
    values.sort_by(|a, b| b.total_cmp(a));
    Ok(values)
}

/// Cyclic Jacobi rotations: the diagonal after convergence (unsorted) and,
/// when `vectors` is set, the accumulated rotations (else empty).
fn jacobi(a: &[Vec<f64>], vectors: bool) -> Result<(Vec<f64>, Vec<Vec<f64>>)> {
    let n = a.len();
    if a.iter().any(|r| r.len() != n) {
        return Err(invalid("symmetric_eigen: the matrix must be square"));
    }
    if a.iter().flatten().any(|x| !x.is_finite()) {
        return Err(invalid("symmetric_eigen: the matrix has a non-finite element"));
    }
    // Entries beyond 10^{±150} are brought to unit scale by an exact power of
    // two, since the rotations square them.
    let max_abs = a.iter().flatten().fold(0.0_f64, |m, x| m.max(x.abs()));
    let exponent = unit_scale_exponent(max_abs).unwrap_or(0);
    let mut m: Vec<Vec<f64>> = (0..n)
        .map(|i| {
            (0..n)
                .map(|j| 0.5 * (scale_by_power_of_two(a[i][j], exponent) + scale_by_power_of_two(a[j][i], exponent)))
                .collect()
        })
        .collect();
    let mut v: Vec<Vec<f64>> = if vectors {
        (0..n).map(|i| (0..n).map(|j| f64::from(u8::from(i == j))).collect()).collect()
    } else {
        Vec::new()
    };
    // Cyclic sweeps until every off-diagonal element is negligible against
    // its own two diagonal elements, |m_pq| ≤ ε·√(|m_pp|·|m_qq|) (Demmel &
    // Veselić, 1992). A test against the whole matrix's size instead would
    // leave a block of small-variance variables unrotated beside a large one.
    for _sweep in 0..100 {
        let mut rotated = false;
        for p in 0..n {
            for q in p + 1..n {
                let negligible = m[p][q].abs() <= f64::EPSILON * m[p][p].abs().sqrt() * m[q][q].abs().sqrt();
                if m[p][q] == 0.0 || negligible {
                    continue;
                }
                rotated = true;
                let theta = (m[q][q] - m[p][p]) / (2.0 * m[p][q]);
                let t = if theta == 0.0 { 1.0 } else { theta.signum() / (theta.abs() + theta.hypot(1.0)) };
                let cos = 1.0 / t.hypot(1.0);
                let sin = t * cos;
                for row in &mut m {
                    let (mkp, mkq) = (row[p], row[q]);
                    row[p] = cos * mkp - sin * mkq;
                    row[q] = sin * mkp + cos * mkq;
                }
                for k in 0..n {
                    let (mpk, mqk) = (m[p][k], m[q][k]);
                    m[p][k] = cos * mpk - sin * mqk;
                    m[q][k] = sin * mpk + cos * mqk;
                }
                // The rotation annihilates the pair; keep it exact so that a
                // tiny diagonal is not held back by rounding left in it.
                m[p][q] = 0.0;
                m[q][p] = 0.0;
                for row in &mut v {
                    let (vp, vq) = (row[p], row[q]);
                    row[p] = cos * vp - sin * vq;
                    row[q] = sin * vp + cos * vq;
                }
            }
        }
        if !rotated {
            break;
        }
    }
    Ok(((0..n).map(|i| scale_by_power_of_two(m[i][i], -exponent)).collect(), v))
}

/// Eigenvalues (largest first) and `B`-orthonormal eigenvectors of the
/// symmetric-definite problem `A v = λ B v`.
///
/// Returns `(values, vectors)` with `vectors[k]ᵀ B vectors[k] = 1`, so for
/// `B = E/ν` (an error covariance) each vector is a linear combination of
/// the variables with unit error variance. Each vector's largest-magnitude
/// component is made positive.
///
/// # Errors
/// Mismatched or non-square matrices, non-finite elements, or a `B` that is
/// not numerically positive definite (a Cholesky pivot at or below `1e-12`
/// of its own diagonal element).
pub fn generalized_symmetric_eigen(a: &[Vec<f64>], b: &[Vec<f64>]) -> Result<(Vec<f64>, Vec<Vec<f64>>)> {
    let n = a.len();
    if b.len() != n || a.iter().chain(b).any(|r| r.len() != n) {
        return Err(invalid("generalized_symmetric_eigen: the matrices must be square and of the same size"));
    }
    if a.iter().chain(b).flatten().any(|x| !x.is_finite()) {
        return Err(invalid("generalized_symmetric_eigen: a matrix has a non-finite element"));
    }
    let l = cholesky(b)
        .ok_or_else(|| invalid("generalized_symmetric_eigen: the second matrix is not positive definite"))?;
    // C = L⁻¹ A L⁻ᵀ: solve L X = A, then L Cᵀ = Xᵀ.
    let x: Vec<Vec<f64>> = (0..n).map(|j| forward(&l, &(0..n).map(|i| a[i][j]).collect::<Vec<_>>())).collect();
    // x[j] is column j of L⁻¹A; C = (L⁻¹A) L⁻ᵀ = (L⁻¹ (L⁻¹A)ᵀ)ᵀ.
    let rows_of_l_inv_a: Vec<Vec<f64>> = (0..n).map(|i| (0..n).map(|j| x[j][i]).collect()).collect();
    let c_cols: Vec<Vec<f64>> = (0..n).map(|i| forward(&l, &rows_of_l_inv_a[i])).collect();
    let c: Vec<Vec<f64>> = (0..n).map(|i| (0..n).map(|j| c_cols[j][i]).collect()).collect();
    let (values, w) = symmetric_eigen(&c)?;
    let vectors = w
        .iter()
        .map(|wk| {
            let mut v = backward_transpose(&l, wk);
            orient(&mut v);
            v
        })
        .collect();
    Ok((values, vectors))
}

/// Lower Cholesky factor `L` of a symmetric positive-definite matrix
/// (`A = L Lᵀ`), or `None` when a pivot is at or below `1e-12` of its own
/// diagonal element (see [`cholesky_relative`]).
#[must_use]
pub fn cholesky(a: &[Vec<f64>]) -> Option<Vec<Vec<f64>>> {
    cholesky_relative(a, 1e-12)
}

/// Lower Cholesky factor `L` (`A = L Lᵀ`), or `None` when the matrix is not
/// numerically positive definite: pivot `i` (the part of `aᵢᵢ` that the
/// earlier variables do not explain, `aᵢᵢ(1 − R²ᵢ)`) at or below
/// `tolerance · aᵢᵢ`. Comparing each pivot with its own diagonal makes the
/// test independent of the variables' units, so a variable measured in
/// small units beside one in large units is not mistaken for a collinear
/// one.
#[must_use]
pub fn cholesky_relative(a: &[Vec<f64>], tolerance: f64) -> Option<Vec<Vec<f64>>> {
    let p = a.len();
    if a.iter().any(|r| r.len() != p) {
        return None;
    }
    let mut l = vec![vec![0.0; p]; p];
    for i in 0..p {
        for j in 0..=i {
            let s = a[i][j] - (0..j).map(|k| l[i][k] * l[j][k]).sum::<f64>();
            if i == j {
                let own = a[i][i];
                if !(own > 0.0 && own.is_finite()) || !s.is_finite() || s <= tolerance * own {
                    return None;
                }
                l[i][i] = s.sqrt();
            } else {
                l[i][j] = s / l[j][j];
            }
        }
    }
    Some(l)
}

/// Cholesky factor of a covariance (or mean-square) matrix whose variables
/// have values of sizes `scales` (largest |x| of each), or `None` when a
/// variable varies only by rounding — a standard deviation at most
/// 16·ε·scale, as a constant column of 0.1 leaves once its mean is a ulp
/// off — or when the matrix is not numerically positive definite
/// ([`cholesky`]). The pivot test alone is relative to each variable's own
/// diagonal, so it cannot tell such a column from a real one.
#[must_use]
pub fn covariance_cholesky(cov: &[Vec<f64>], scales: &[f64]) -> Option<Vec<Vec<f64>>> {
    if scales.len() != cov.len() {
        return None;
    }
    let rounding_only = |j: usize| {
        let sd = cov[j].get(j).copied().unwrap_or(f64::NAN).max(0.0).sqrt();
        sd <= 16.0 * f64::EPSILON * scales[j]
    };
    if (0..cov.len()).any(rounding_only) {
        return None;
    }
    cholesky(cov)
}

/// Largest |x| of each of `p` columns of `rows` (the scales
/// [`covariance_cholesky`] takes).
#[must_use]
pub fn column_scales<R: AsRef<[f64]>>(rows: &[R], p: usize) -> Vec<f64> {
    let mut scales = vec![0.0_f64; p];
    for r in rows {
        for (s, v) in scales.iter_mut().zip(r.as_ref()) {
            *s = s.max(v.abs());
        }
    }
    scales
}

/// Solve `L z = d` for lower-triangular `L`.
fn forward(l: &[Vec<f64>], d: &[f64]) -> Vec<f64> {
    let mut z = vec![0.0; d.len()];
    for i in 0..d.len() {
        z[i] = (d[i] - (0..i).map(|k| l[i][k] * z[k]).sum::<f64>()) / l[i][i];
    }
    z
}

/// Solve `Lᵀ z = d` for lower-triangular `L`.
fn backward_transpose(l: &[Vec<f64>], d: &[f64]) -> Vec<f64> {
    let n = d.len();
    let mut z = vec![0.0; n];
    for i in (0..n).rev() {
        z[i] = (d[i] - (i + 1..n).map(|k| l[k][i] * z[k]).sum::<f64>()) / l[i][i];
    }
    z
}

/// Make the largest-magnitude component positive.
fn orient(v: &mut [f64]) {
    let big = v.iter().copied().fold(0.0_f64, |best, x| if x.abs() > best.abs() { x } else { best });
    if big < 0.0 {
        v.iter_mut().for_each(|x| *x = -*x);
    }
}

fn invalid(message: &str) -> StatError {
    StatError::InvalidArgument { message: message.into() }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The values-only route gives the same bits as the full one.
    #[test]
    fn eigenvalues_alone_equal_the_full_decomposition() {
        let mut rng = crate::rng::Rng::new(3);
        for n in [1, 2, 7, 30] {
            let b: Vec<f64> = (0..n * n).map(|_| rng.normal()).collect();
            let a: Vec<Vec<f64>> =
                (0..n).map(|i| (0..n).map(|j| (0..n).map(|k| b[i * n + k] * b[j * n + k]).sum::<f64>() - 1.0).collect()).collect();
            assert_eq!(symmetric_eigenvalues(&a).unwrap(), symmetric_eigen(&a).unwrap().0);
        }
    }

    fn close(a: f64, b: f64, tol: f64) -> bool {
        (a - b).abs() <= tol * (1.0 + b.abs())
    }

    /// Eigenvalues of a known matrix (reference: NumPy `eigh`), and the
    /// decomposition reconstructs the matrix.
    #[test]
    fn symmetric_known_values_and_reconstruction() {
        let a = vec![vec![4.0, 1.0, 2.0], vec![1.0, 3.0, 0.5], vec![2.0, 0.5, 5.0]];
        let (l, v) = symmetric_eigen(&a).unwrap();
        // numpy.linalg.eigh([[4,1,2],[1,3,.5],[2,.5,5]])
        let expected = [6.831254430698_f64, 3.072223952005, 2.096521617297];
        for (x, e) in l.iter().zip(expected) {
            assert!(close(*x, e, 1e-10), "{x} vs {e}");
        }
        for i in 0..3 {
            for j in 0..3 {
                let r: f64 = (0..3).map(|k| l[k] * v[k][i] * v[k][j]).sum();
                assert!(close(r, a[i][j], 1e-12));
                let ortho: f64 = (0..3).map(|k| v[i][k] * v[j][k]).sum();
                assert!(close(ortho, f64::from(u8::from(i == j)), 1e-12));
            }
        }
        assert!(symmetric_eigen(&[vec![1.0, 2.0]]).is_err());
    }

    /// `A v = λ B v`, `vᵀ B v = 1`, and the eigenvalues match those of
    /// `B⁻¹A` (NumPy `scipy.linalg.eigh(A, B)`).
    #[test]
    fn generalized_problem() {
        let a = vec![vec![2.0, 1.0, 0.0], vec![1.0, 3.0, 1.0], vec![0.0, 1.0, 1.0]];
        let b = vec![vec![4.0, 1.0, 0.5], vec![1.0, 2.0, 0.3], vec![0.5, 0.3, 1.5]];
        let (l, v) = generalized_symmetric_eigen(&a, &b).unwrap();
        for k in 0..3 {
            let av: Vec<f64> = (0..3).map(|i| (0..3).map(|j| a[i][j] * v[k][j]).sum()).collect();
            let bv: Vec<f64> = (0..3).map(|i| (0..3).map(|j| b[i][j] * v[k][j]).sum()).collect();
            for i in 0..3 {
                assert!(close(av[i], l[k] * bv[i], 1e-11));
            }
            let norm: f64 = (0..3).map(|i| v[k][i] * bv[i]).sum();
            assert!(close(norm, 1.0, 1e-12));
        }
        // scipy.linalg.eigh(A, B, eigvals_only=True)[::-1]
        let expected = [1.687088468806_f64, 0.650633047937, 0.274954539595];
        for (x, e) in l.iter().zip(expected) {
            assert!(close(*x, e, 1e-10), "{x} vs {e}");
        }
        let singular = vec![vec![1.0, 1.0, 0.0], vec![1.0, 1.0, 0.0], vec![0.0, 0.0, 1.0]];
        assert!(generalized_symmetric_eigen(&a, &singular).is_err());
    }

    /// A variable in small units beside one in large units is not singular:
    /// the pivot test is relative to each variable's own variance.
    #[test]
    fn cholesky_is_independent_of_units() {
        // Modulus in Pa (SD 1e9) and pH (SD 0.1), correlation 0.3.
        let (s1, s2, r) = (1e9_f64, 0.1_f64, 0.3);
        let a = vec![vec![s1 * s1, r * s1 * s2], vec![r * s1 * s2, s2 * s2]];
        let l = cholesky(&a).expect("well-conditioned correlation");
        assert!(close(l[1][1], s2 * (1.0 - r * r).sqrt(), 1e-12));
        let b = vec![vec![4.0, 2.0], vec![2.0, 1.0]];
        assert!(cholesky(&b).is_none(), "exactly collinear");
        let (values, _) = generalized_symmetric_eigen(&a, &a).unwrap();
        assert!(values.iter().all(|v| close(*v, 1.0, 1e-9)), "{values:?}");
    }

    /// A column of 0.1 repeated has a variance near 10⁻³⁴ (its mean is a ulp
    /// off), which the relative pivot test alone accepts.
    #[test]
    fn covariance_cholesky_refuses_rounding_only_columns() {
        let rows: Vec<[f64; 2]> = (0..10).map(|i| [f64::from(i), 0.1]).collect();
        let mean1 = rows.iter().map(|r| r[1]).sum::<f64>() / 10.0;
        let var1 = rows.iter().map(|r| (r[1] - mean1).powi(2)).sum::<f64>() / 9.0;
        assert!(var1 > 0.0, "the mean is a ulp off");
        let cov = vec![vec![55.0 / 6.0, 0.0], vec![0.0, var1]];
        assert!(cholesky(&cov).is_some());
        let scales = column_scales(&rows, 2);
        assert_eq!(scales, vec![9.0, 0.1]);
        assert!(covariance_cholesky(&cov, &scales).is_none());
        let real = vec![vec![55.0 / 6.0, 0.0], vec![0.0, 1e-20]];
        assert!(covariance_cholesky(&real, &[9.0, 1e-9]).is_some());
    }

    /// Singular and indefinite matrices still converge to their eigenvalues.
    #[test]
    fn jacobi_converges_on_singular_and_indefinite_matrices() {
        // Rank 1 (collinear covariance) and an indefinite 3 × 3.
        let a = vec![vec![1.0, 2.0, 3.0], vec![2.0, 4.0, 6.0], vec![3.0, 6.0, 9.0]];
        let (l, v) = symmetric_eigen(&a).unwrap();
        assert!(close(l[0], 14.0, 1e-14), "{l:?}");
        assert!(l[1].abs() < 1e-14 && l[2].abs() < 1e-14, "{l:?}");
        for k in 0..3 {
            for i in 0..3 {
                let av: f64 = (0..3).map(|j| a[i][j] * v[k][j]).sum();
                assert!((av - l[k] * v[k][i]).abs() < 1e-13, "{k} {i}");
            }
        }
        let b = vec![vec![0.0, 1.0, 0.0], vec![1.0, 0.0, 1e-8], vec![0.0, 1e-8, -3.0]];
        let (l, _) = symmetric_eigen(&b).unwrap();
        let trace: f64 = l.iter().sum();
        assert!((trace + 3.0).abs() < 1e-14, "{l:?}");
        assert!(l.iter().any(|x| close(*x, 1.0, 1e-12)) && l.iter().any(|x| close(*x, -1.0, 1e-12)), "{l:?}");
    }

    /// A correlated pair with variances near 1e-5 beside a variance of 1e11
    /// still has its eigenvalues found to full relative accuracy.
    #[test]
    fn small_blocks_converge_beside_large_variances() {
        let a = vec![vec![1e11, 0.0, 0.0], vec![0.0, 1e-5, 0.9e-5], vec![0.0, 0.9e-5, 1e-5]];
        let (l, _) = symmetric_eigen(&a).unwrap();
        assert!(close(l[0], 1e11, 1e-15));
        assert!((l[1] - 1.9e-5).abs() <= 1e-12 * 1.9e-5, "{}", l[1]);
        assert!((l[2] - 1e-6).abs() <= 1e-10 * 1e-6, "{}", l[2]);
    }
}
