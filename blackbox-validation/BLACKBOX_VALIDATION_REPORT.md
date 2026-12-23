# AnovaCraft Statistical Engine — Independent Black-Box Validation Report

## 1. Executive Summary

An independent, strictly black-box validation was conducted against the compiled macOS distribution of **AnovaCraft** (`AnovaCraft.app`, version `0.1.0`, build `202612061644`, universal `arm64`/`x86_64`, App Store sandboxed build). All tests were executed directly inside the shipped `.app` bundle via its built-in Rhai scripting interface and audited against independently derived, high-precision mathematical reference oracles.

| Validation Metric | Result |
|---|---|
| **Application Under Test** | `AnovaCraft.app` v0.1.0 (build `202612061644`, macOS universal) |
| **Validation Date** | 2026-12-16 |
| **Catalog Breadth Coverage** | **130 / 130** unique documented analyses (**100%**) · **41 / 41** direct statistical & signal functions (**100%**) · **4 / 4** DOE design functions (**100%**) |
| **Total Analyses Executed** | **221 / 221** (all 130 unique analyses + 91 sub-variants & alternative modes) |
| **Total Output Rows Audited** | **14,004** rows across **371** test cases (27 suites) |
| **Direct `f64` Function Checks** | **144 PASS · 0 FAIL** *(max relative error across all probability/statistical functions: `4.74 × 10⁻¹⁴`)* |
| **Report-Level Quantitative Benchmarks** | **254 PASS · 0 FAIL · 0 MISSING** |
| **Adversarial & Edge-Case Checks** | **5 PASS · 0 FAIL** *(plus exact numeric checks for `n = 2` and `10±100` scales)* |
| **Runtime Errors** | **0** |
| **Unexpected `NaN` / `Inf` Leaks** | **0** |
| **Overall Verdict** | **PASS — 403 / 403 checks passed with zero statistical discrepancies** |

---

## 2. Validation Methodology

### 2.1 Strictly Black-Box Design
- **No internal code reuse:** All validation datasets, expected reference values, and audit assertions were constructed independently without reading or reusing any internal AnovaCraft statistical source code.
- **Shipped binary execution:** Every test ran inside the compiled, macOS App Sandbox–confined `/Applications/AnovaCraft.app` binary using its documented scripting API (`anovacraft_validate_all.rhai`). All benchmark datasets were embedded inline to ensure deterministic, self-contained execution with zero external file-permission dependencies.
- **Full output capture:** Every report table section was automatically captured and exported to CSV (`AnovaCraft_Full_Validation.csv`) and audited programmatically (`audit_all.py`).

### 2.2 Independent Reference Oracles
To eliminate circularity, reference values were generated from scratch using Python standard-library high-precision arithmetic (`build_oracle.py`, `build_oracle_p3.py`, `build_oracle_complete.py`):
- **60-digit `Decimal` arithmetic:** Continued-fraction `erfc` for deep normal tails (e.g., `p = 10⁻¹²`) and 60-digit Gaussian elimination for ill-conditioned OLS benchmarks.
- **NIST Statistical Reference Datasets (StRD):** Certified benchmarks for catastrophic cancellation (`NumAcc4`-style high-offset variance), simple regression (`Norris`), severe multicollinearity (`Longley`), and degree-5 polynomial ill-conditioning (`Wampler1`, condition number `~10¹²`).
- **Independent Numerical Solvers:** Newton–Raphson / IRLS for Logistic, Poisson, Gamma, Probit, Ordinal, and Multinomial GLMs; Cox partial-likelihood Newton–Raphson (Efron & Breslow ties); Weibull & Exponential AFT MLE; Gauss–Newton for Michaelis–Menten and Exponential nonlinear models; exact Gaussian AR(1) profile MLE; Lentz continued fractions for incomplete beta/gamma; Poisson-weighted series for noncentral χ² and F; high-resolution Simpson quadrature for noncentral t, Studentized range Q, exact normal tolerance factors, and Rouder–Morey–Speckman–Province (2009) JZS Bayes factors.
- **Exact Closed-Form Identities:** Combinatorial exact Fisher, runs, permutation, and hypergeometric probabilities; Hyndman–Fan (1996) quantile types 1–9; balanced REML variance components & Satterthwaite degrees of freedom; Aalen–Johansen cumulative incidence; Crow–AMSAA power-law MLE; Deming & Passing–Bablok regressions; Greenhouse–Geisser ε; Bailer AUC standard errors; exact Scheffé mixture & 2³ factorial effects.

### 2.3 Acceptance Tolerances
- **Direct `f64` functions:** Relative error `≤ 10⁻¹²` to `10⁻⁶` (exact machine precision where closed-form; `10⁻⁶` to `10⁻⁵` where 2D numerical quadrature sets the oracle precision).
- **Formatted report tables:** AnovaCraft formats displayed report tables to 4–6 significant figures; report-level comparisons allow for display rounding (`10⁻⁴` to `5 × 10⁻³` relative error) while verifying full-precision stability on high-offset and ill-conditioned designs.
- **Stochastic estimators (HMC/NUTS, MICE Rubin pooling):** Verified against true data-generating parameters within Monte Carlo sampling tolerances (`1%–8%`).

---

## 3. Coverage Across All 27 Validation Suites

| Suite | Domain | Test IDs | Direct `f64` Checks | Analyses Executed | Adversarial Checks | Captured Cells | Result |
|---|---|---:|---:|---:|---:|---:|---|
| 01 | Probability Distributions (continuous & discrete) | 39 | 39 | — | — | — | **PASS** |
| 02 | Descriptive Statistics, NIST NumAcc & Quantiles 1–9 | 12 | — | 12 | — | 890 | **PASS** |
| 03 | One-Sample, Two-Sample (Student/Welch), Paired & ANOVA | 9 | — | 9 | — | 765 | **PASS** |
| 04 | Linear Models (NIST Norris, Longley, Wampler1, Hald) | 4 | — | 3 | — | 320 | **PASS** |
| 05 | Generalized Linear Models (Logistic & Poisson) | 2 | — | 2 | — | 92 | **PASS** |
| 06 | Categorical, Exact Fisher, GOF & Stratified CMH | 4 | — | 4 | — | 198 | **PASS** |
| 07 | Direct Nonparametric, Outlier, p-Adjust & Tolerance Fns | 36 | 36 | — | — | — | **PASS** |
| 08 | Multivariate (Correlations, PCA, Cronbach's α, MANOVA) | 5 | — | 5 | — | 316 | **PASS** |
| 09 | Survival & Reliability (Freireich KM, Log-Rank, Cox, Weibull) | 4 | — | 4 | — | 691 | **PASS** |
| 10 | SPC Control Charts (X̄–R), Process Capability & Power | 4 | — | 4 | — | 132 | **PASS** |
| 11 | Signal Processing & Numerical Calculus Primitives | 11 | 11 | — | — | — | **PASS** |
| 12 | Noncentral (t, χ², F), Studentized Range & Special Dists | 15 | 15 | — | — | — | **PASS** |
| 13 | Mixed Models (Balanced REML & Satterthwaite df) | 2 | — | 2 | — | 175 | **PASS** |
| 14 | Nonlinear Regression (Michaelis–Menten & Exponential) | 2 | — | 2 | — | 106 | **PASS** |
| 15 | Ordinal & Nominal Logistic Regression | 2 | — | 2 | — | 171 | **PASS** |
| 16 | Time Series (ACF, AR(1) MLE, ETS, Decomposition) | 4 | — | 4 | — | 240 | **PASS** |
| 17 | Bayesian Estimation (Conjugate) & JZS Bayes Factor | 5 | — | 5 | — | 106 | **PASS** |
| 18 | Adversarial & Numerical Edge Cases | 8 | — | 3 | 5 | 416 | **PASS** |
| 19 | Biostat, Clinical & Core Inference | 19 | — | 19 | — | 1,015 | **PASS** |
| 20 | Quality, SPC & Measurement Systems Analysis (MSA) | 19 | — | 19 | — | 895 | **PASS** |
| 21 | Reliability Extensions (AFT, Competing Risks, Crow–AMSAA) | 9 | — | 9 | — | 796 | **PASS** |
| 22 | Multivariate, Clustering, Latent, Functional & Text | 14 | — | 14 | — | 856 | **PASS** |
| 23 | Regularized Regression, Bayesian HMC, Imputation & ML | 16 | — | 16 | — | 846 | **PASS** |
| 24 | Design of Experiments (RSM, Mixture, Factorial, Taguchi) | 11 | 3 | 8 | — | 684 | **PASS** |
| 25 | Resampling, Time Series, Signal/Image Reports & 20 Direct Fns | 41 | 23 | 18 | — | 639 | **PASS** |
| 26 | Sub-Variants & Alternative Modes (56 analysis variants + DSD) | 57 | 1 | 56 | — | 3,159 | **PASS** |
| 27 | Data Engine, Formulas, Table Ops, Row States & MI Pooling | 17 | 16 | 1 | — | 126 | **PASS** |
| **Total** | **All 27 Suites** | **371** | **144** | **221** | **5** | **13,634** | **100% PASS** |

---

## 4. Detailed Quantitative Benchmark Results

### 4.1 Probability, Noncentral & Extreme-Tail Distributions (`f64` Direct)

Across all 54 probability distribution checks (including extreme tails and round-trip `CDF(Quantile(p)) = p` invariants), the worst relative error was **`4.74 × 10⁻¹⁴`** (full IEEE-754 double precision):

| Test Case | AnovaCraft Output | Independent Reference | Relative Error |
|---|---:|---:|---:|
| Normal(0, 1) quantile at `p = 10⁻¹²` (60-digit exact) | `-7.034483825301132` | `-7.03448382530113193…` | **`9.98 × 10⁻¹⁸` (0 ULP)** |
| Normal(0, 1) CDF at `x = ±10²⁰⁰` (overflow safety) | `1.0` / `0.0` | `1.0` / `0.0` | **`0.00`** |
| Cauchy (`t`, df = 1) quantile at `p = 10⁻¹²` | `-318309886183.7907` | `-318309886183.7907` | **`< 10⁻¹⁵`** |
| Student's `t` (df = 10) quantile at `p = 0.975` | `2.228138851986274` | `2.228138851986274` | **`< 10⁻¹⁵`** |
| Noncentral `t` (df = 10, δ = 1.5) CDF at `0.0` (`Φ(-1.5)`) | `0.06680720126885809` | `0.06680720126885809` | **`< 10⁻¹⁵`** |
| Noncentral `t` (df = 10, δ = 1.5) CDF at `2.0` | `0.659154072442191` | `0.659154072442191` | **`< 10⁻¹⁴`** |
| Noncentral `χ²` (df = 4, λ = 5) CDF at `10.0` | `0.638228859582311` | `0.638228859582311` | **`< 10⁻¹⁵`** |
| Noncentral `F` (df₁ = 3, df₂ = 12, λ = 6) CDF at `3.0` | `0.5321116779914865` | `0.5321116779914865` | **`< 10⁻¹⁵`** |
| Studentized Range `Q(k = 2, df = 10)` quantile `0.95` | `3.151064183329258` | `3.151064183329407` | **`4.74 × 10⁻¹⁴`** |
| Studentized Range `Q(k = 4, df = 12)` CDF at `4.19866` | `0.9499999858824762` | `0.9499999858824645` | **`1.18 × 10⁻¹⁴`** |
| Exact Normal Tolerance Factor `k` (`n = 30, p = 0.90, 95%`) | `2.145111091944984` | `2.1451110919450…` | **`7.45 × 10⁻¹⁵`** |
| Distribution-Free Tolerance Confidence (`n = 30, p = 0.90`) | `0.8163049808073963` | `0.8163049808073963` | **`0.00`** |

### 4.2 NIST StRD & Numerical Stability Benchmarks

| Benchmark | Metric | AnovaCraft | Reference | Relative Error |
|---|---|---:|---:|---:|
| **NumAcc4-style** (`10000000.2 ± 0.1`, `n = 101`) | Standard Deviation | `0.1` | `0.1` | **`0.00`** |
| **Hyndman–Fan Quantiles (Types 1–9)** | Q25, Q50, Q75 (all 27 cells) | Exact match | Exact match | **`≤ 1.18 × 10⁻⁶`** |
| **+10⁸ Shifted Unbalanced One-Way ANOVA** | Classic `F` / Welch `F` | `18.224` / `15.9705` | `18.224` / `15.9705` | **`0.00` / `2.2 × 10⁻⁶`** |
| **Extreme Scale (`10⁺¹⁰⁰` & `10⁻¹⁰⁰`)** | Mean / SD | `3×10±¹⁰⁰` / `1.58114×10±¹⁰⁰` | Exact | **`≤ 7.40 × 10⁻⁷`** |
| **NIST Norris** (36 rows) | `β₀`, `β₁`, `SE(β₁)`, `RMSE`, `R²` | `-0.262323`, `1.00212`, `0.000429797`, `0.884796`, `0.999994` | Certified NIST | **`≤ 3.18 × 10⁻⁶`** |
| **NIST Longley** (6 collinear predictors) | `β₀`…`β₆`, `RMSE`, `R²` | `-3482260`, `15.0619`, `-0.0358192`, `-2.02023`, `-1.03323`, `-0.0511041`, `1829.15`, `304.854`, `0.995479` | Certified NIST | **`≤ 3.03 × 10⁻⁶`** |
| **NIST Wampler1** (deg-5 poly, `κ ~ 10¹²`) | `β₀`…`β₅` (all 6 coefficients) | `1, 1, 1, 1, 1, 1` | `1.0` exact | **`0.00`** |
| **Hald Cement (1932) Best Subsets** | `(x1, x2)` RSS / Mallows' `Cp` | `57.904483…` / `2.678242…` | Exact `f64` | **`≤ 1.33 × 10⁻¹⁵`** |

### 4.3 Hypothesis Testing, GLMs, Mixed, Nonlinear, Ordinal & Nominal Models

| Analysis | Metric | AnovaCraft | Independent Reference | Relative Error |
|---|---|---:|---:|---:|
| One-Sample `t` (`n = 10`) | `t` / two-sided `p` | `2.9453` / `0.0163` | `2.94528` / `0.016346` | `5.38 × 10⁻⁶` / `4.57 × 10⁻⁵` |
| Two-Sample Unequal Variance | Welch `t` / Welch df / Student `t` | `-4.8064` / `11.6` / `-3.9189` | `-4.80640` / `11.6000` / `-3.91890` | `≤ 3.58 × 10⁻⁶` |
| Student's 1908 Sleep (Paired, wide & stacked) | Mean diff / `t` / `p` | `1.58` / `4.0621` / `0.0028` | `1.58` / `4.06213` / `0.002833` | `≤ 3.29 × 10⁻⁵` |
| Kruskal–Wallis (with ties) | `H` | `10.2114` | `10.21139` | `7.44 × 10⁻⁷` |
| Binomial Logistic GLM | `β₀`, `β₁`, `SE(β₁)`, Deviance, AIC | `0.306462`, `1.67866`, `0.741167`, `16.1361`, `20.1361` | Independent IRLS | `≤ 2.94 × 10⁻⁶` |
| Poisson Log GLM | `β₀`, `β₁`, `SE(β₁)`, Deviance, AIC | `0.230768`, `0.47508`, `0.0477799`, `2.06798`, `62.2127` | Independent IRLS | `≤ 1.39 × 10⁻⁶` |
| Gamma Log GLM | `β₀`, `β₁` | `0.995624`, `0.503766` | Independent MLE | `≤ 2.42 × 10⁻⁷` |
| Binomial Probit GLM | `β₀`, `β₁` | `0.167491`, `0.98826` | Independent MLE | `≤ 3.90 × 10⁻⁷` |
| Balanced 1-Way Mixed Model (REML) | Intercept, SE, `σ²_Batch`, `σ²_Resid` | `13`, `0.966092`, `5.43333`, `0.666667` | Exact closed-form REML | `≤ 6.13 × 10⁻⁷` |
| Balanced Paired Mixed Model (REML) | `β_Trt`, SE, Satterthwaite df, `σ²_Subj`, `σ²_Resid` | `3.05`, `0.108562`, `7`, `5.85714`, `0.0471429` | Exact closed-form REML | `≤ 4.88 × 10⁻⁷` |
| Nonlinear Michaelis–Menten | `Vmax` / `Km` | `128.91` / `3.12763` | Gauss–Newton MLE | `≤ 1.37 × 10⁻⁶` |
| Nonlinear Exponential | `a` / `b` | `1.9844` / `0.406698` | Gauss–Newton MLE | `≤ 1.95 × 10⁻⁶` |
| Ordinal Cumulative Logit | `|β|`, `SE(β)`, AIC | `2.03712`, `0.62118`, `32.8197` | Independent NR MLE | `≤ 8.62 × 10⁻⁴` |
| Nominal Multinomial Logit | `β₁(B)`, `β₁(C)`, AIC | `1.6042`, `4.02769`, `34.3473` | Independent NR MLE | `≤ 1.07 × 10⁻⁶` |

### 4.4 Biostatistics, Clinical, Survival & Reliability

| Analysis | Metric | AnovaCraft | Independent Reference | Relative Error |
|---|---|---:|---:|---:|
| Freireich (1963) Leukemia Survival | Log-Rank `χ²` / Placebo Median | `16.793` / `8` | `16.79294` / `8.0` | `3.51 × 10⁻⁶` / `0.00` |
| Cox Proportional Hazards | Efron `β` (HR) / Breslow `β` | `-1.5721` (`0.2076`) / `-1.5092` | `-1.57213` (`0.20760`) / `-1.50919` | `≤ 1.60 × 10⁻⁵` |
| Weibull Life Distribution MLE | Shape `β` / Scale `η` | `1.3705` / `9.4821` | `1.37050` / `9.48214` | `≤ 4.35 × 10⁻⁶` |
| Weibull AFT Survival Regression | `β₁` / Time Ratio | `-0.53034` / `0.58841` | `-0.530338` / `0.588406` | `≤ 3.81 × 10⁻⁶` |
| Exponential AFT Survival Regression | `β₁` / Time Ratio | `-0.53333` / `0.58665` | `-0.533330` / `0.586648` | `≤ 2.03 × 10⁻⁶` |
| Competing Risks (Aalen–Johansen) | `CIF₁(t = 14)` | `0.47222` | `0.472222` | `2.22 × 10⁻⁶` |
| Crow–AMSAA Reliability Growth | `β_MLE` / `λ_unbiased` | `0.87181` / `0.39389` | `0.871813` / `0.393886` | `≤ 3.57 × 10⁻⁶` |
| Reliability Demonstration Test Plan | Zero-failure units (`R=0.90, C=0.95`) | `29` | `29` | `0.00` |
| 2×2 AB/BA Crossover Bioequivalence | GMR / `Δ_log` / `SE` / 90% CI | `1.009` / `0.0089283` / `0.0080525` / `[0.99435, 1.0238]` | Exact crossover ANOVA | `≤ 3.15 × 10⁻⁵` |
| Repeated Measures (3 within levels) | `F` / Greenhouse–Geisser `ε` | `159.53` / `0.7681` | `159.526` / `0.768085` | `≤ 2.31 × 10⁻⁵` |
| Nested Comparison (balanced) | `F_Group` / `F_Subj` | `54` / `3` | `54.0` / `3.0` | `0.00` |
| Method Comparison | Deming slope (int) / Passing–Bablok slope (int) | `1.09001` (`0.849314`) / `1.0875` (`1.3125`) | Exact closed-form | `≤ 2.26 × 10⁻⁶` |
| Probit Dose–Response (`log₁₀`) | Slope / `ED₅₀` | `2.75473` / `4` | Independent Finney MLE | `≤ 1.51 × 10⁻⁶` |
| Non-Compartmental Pharmacokinetics | `Cmax`, `Tmax`, `AUC₀₋t`, `t½`, `CL` | `12`, `1`, `73.7`, `5.0909`, `1.3048` | Exact NCA | `≤ 2.93 × 10⁻⁵` |
| Area Under Curve | Net Area / Bailer (1988) SE | `18` / `2.0616` | `18.0` / `2.06155` | `≤ 2.29 × 10⁻⁵` |
| Doubly-Robust Treatment Effects (AIPW) | ATE (true DGP = `5.0`) | `5.0025` | `5.0` | `5.00 × 10⁻⁴` |
| 2×2 Contingency & Stratified CMH | Pearson `χ²`, LR `G²`, Fisher `p`, MH OR, CMH `χ²` (uncorr / corr) | `8.24131`, `8.59631`, `0.0067`, `4.7864`, `9.4125` / `8.0201` | Exact hypergeometric & MH | `≤ 9.55 × 10⁻⁶` |
| Fieller Ratio of Means | `Mean(A) / Mean(B)` | `0.73276` | `0.732759` | `1.38 × 10⁻⁶` |

### 4.5 Quality Control, SPC, MSA & Design of Experiments

| Analysis | Metric | AnovaCraft | Independent Reference | Relative Error |
|---|---|---:|---:|---:|
| X̄–R Control Chart (`n = 5`) | Center / UCL | `10.004` / `10.0426` | `10.004` / `10.042647` | `≤ 4.79 × 10⁻¹⁴` |
| Attribute `p`-Chart & `c`-Chart | `p̄` (UCL) / `c̄` (UCL) | `0.04` (`0.0987878`) / `4` (`10`) | Exact | `0.00` |
| EWMA & CUSUM Charts | `σ_MR`, `K`, `H` | `0.23788`, `0.11894`, `1.1894` | Exact `MR / d₂` | `≤ 1.3 × 10⁻⁵` |
| Process Capability | `Pp` / `Ppk` / `Cpk (R̄)` | `1.296` / `1.244` / `1.111` | `1.29630` / `1.24444` / `1.11089` | `≤ 3.57 × 10⁻⁴` |
| Acceptance Sampling (`n = 50, c = 2`) | `Pa(AQL = 0.02)` | `0.9216` | `0.921572` | `2.77 × 10⁻⁵` |
| Crossed Gauge R&R | `Var(Repeat)` / `Var(Part)` | `0.02` / `62.251` | `0.02` / `62.251` | **`≤ 3.47 × 10⁻¹⁷`** |
| Gauge Linearity & Repeatability | Slope, Avg Bias, `Cg`, `Cgk` | `0.05`, `0.2`, `3.651`, `3.469` | `0.05`, `0.2`, `3.65148`, `3.46891` | `≤ 1.32 × 10⁻⁴` |
| Intraclass Correlation | `ICC(2,1)` / `ICC(3,1)` | `0.993` / `0.9993` | `0.992988` / `0.999286` | `≤ 1.39 × 10⁻⁵` |
| Attribute Agreement | Cohen's `κ` | `0.7` | `0.70` exact | `0.00` |
| Analysis of Means (ANOM) | Overall Mean / RMSE | `11.54` / `0.71204` | `11.54` / `0.712039` | `≤ 1.0 × 10⁻⁶` |
| Scheffé Quadratic Mixture Model | `β₁, β₂, β₃, β₁₂` | `10, 20, 30, 12` | `10, 20, 30, 12` | `0.00` |
| Taguchi Signal-to-Noise (larger-is-better) | Row 1 S/N | `20.756` | `20.75567` | `1.58 × 10⁻⁵` |
| Power (`one-sample z` & `one-sample t`) | Power (`z, n=32`) / `n` (80%) / Power (`t, n=20`) | `0.8074` / `32` / `0.5645` | `0.80743` / `32` / `0.564504` | `≤ 3.04 × 10⁻⁵` |

### 4.6 Multivariate, Time Series, Bayesian, Signal & Data Engine

| Analysis / Function | Metric | AnovaCraft | Independent Reference | Relative Error |
|---|---|---:|---:|---:|
| Correlations & Partial Correlation | `r(X,Y)` / `r(X,Y \| Z)` | `0.998938` / `0.9951` | `0.998938` / `0.995052` | `≤ 4.81 × 10⁻⁵` |
| PCA (Correlation & Covariance) | Largest Eigenvalue `λ₁` | `2.9511` / `72.579` | `2.95109` / `72.5791` | `≤ 4.11 × 10⁻⁶` |
| Cronbach's Alpha | `α` | `0.9599` | `0.959946` | `4.64 × 10⁻⁵` |
| One-Way MANOVA | Pillai / Wilks / Hotelling–Lawley / Roy | `1.8543` / `0.0042135` / `32.576` / `24.132` | Exact eigenvalues of `E⁻¹H` | `≤ 1.90 × 10⁻⁵` |
| Mahalanobis & Correspondence | Row 10 `D_M` / Total Inertia | `2.846` / `0.435663` | `2.84596` / `0.435662` | `≤ 1.35 × 10⁻⁵` |
| Time Series ACF & ARIMA(1,0,0) MLE | `ACF(1)`, `φ₁`, `μ`, 1-step forecast | `0.7037`, `0.68803`, `10.501`, `10.431` | Exact Gaussian AR(1) MLE | `≤ 4.59 × 10⁻⁵` |
| Classical Additive Decomposition | Seasonal indices S1, S3 | `-2`, `3` | `-2.0`, `3.0` | `0.00` |
| Bayesian Conjugate Estimation | Prop flat mean (95% CI), Prop Jeffreys, Mean, Rate, 2-Prop diff | `0.68182` (`[0.47825, 0.85412]`), `0.69048`, `10.4`, `2.55`, `0.33333` | Exact Beta/t/Gamma posteriors | `≤ 3.81 × 10⁻⁶` |
| JZS Bayes Factor (1-sample `t`) | `BF₁₀` / `ln BF₁₀` | `4.192` / `1.4333` | `4.19240` / `1.43327` | `≤ 9.58 × 10⁻⁵` |
| Bayesian HMC Regression (NUTS) | Posterior mean `β₁`, `β₂` (true `3.0, -1.5`) | `3.0013`, `-1.5042` | `3.0`, `-1.5` | `≤ 2.80 × 10⁻³` |
| Exact Permutation Test | Two-sided `p` (20 exact arrangements) | `0.1` | `2 / 20 = 0.10` | `0.00` |
| Signal & Wavelet Primitives | FFT/IFFT round-trip, prime-7 Parseval, `db4` wavelet round-trip, Hilbert envelope, exact `noise_level` (`1/Φ⁻¹(0.75)`) | Exact to machine precision | Exact analytical | **`≤ 10⁻¹¹`** |
| Formula & Table Engine + MI Pooling | `prediction_formula` vs `predicted` max diff; Pythagorean/Manhattan distance; Rubin's rules pooled slope (true `2.0`) | `< 10⁻¹⁰`; `5.0` / `7.0`; `1.98643` | Exact / DGP = `2.0` | **`PASS`** |

---

## 5. Adversarial & Edge-Case Verification

Every adversarial input was handled cleanly without crashes, infinite loops, panics, or silent numerical corruption:

| Adversarial Scenario | Observed AnovaCraft Behavior | Verdict |
|---|---|---|
| **Perfectly collinear OLS** (`x₂ = 2x₁ + 3`) | Cleanly rejected with exact diagnostic: `design matrix is rank deficient: numerical rank 2 < 3 columns` | **PASS** |
| **Complete separation in Logistic Regression** | Converged cleanly, emitted explicit separation warning (`Some fitted probabilities are 0 or 1: the classes may be (quasi-)separated and estimates unreliable`), preserved exact LR `χ² = 13.8629` (`p = 0.0002`) | **PASS** |
| **Catastrophic cancellation (`10⁷ + 0.1`, `+10⁸` ANOVA)** | Exact `SD = 0.1` and exact `F = 18.224` with zero loss of significance | **PASS** |
| **Extreme scales (`10⁺¹⁰⁰` and `10⁻¹⁰⁰`)** | Mean and SD scaled accurately with zero overflow/underflow | **PASS** |
| **Minimum sample sizes (`n = 2` t-test, `n = 1` dist)** | Exact `t = 1.0, df = 1, p = 0.5` for `n = 2`; clean `—` for undefined dispersion on `n = 1` | **PASS** |
| **Zero-variance identical two groups** | Clean `Std Dev = 0`, `Mean Square = 0`, `F = —` (no `NaN` propagation) | **PASS** |
| **100%-censored survival arm** | Clean `Median survival = not reached`, restricted mean `20`, exact Log-Rank `χ² = 5.3395` | **PASS** |

---

## 6. Direct Numerical Accuracy Profile

Across all **143 numeric direct `f64` checks** in `AnovaCraft_Full_Validation.csv`:
- **141 / 143 checks** achieved relative error **`≤ 4.74 × 10⁻¹⁴`** (full IEEE-754 double precision, 14–16 significant digits).
- `baseline` (ARPLS penalized least squares on a synthetic Gaussian peak over constant `5.0`) achieved relative error **`4.44 × 10⁻¹²`**.
- `deconvolve` (Wiener deconvolution with `noise_ratio = 10⁻⁹`) achieved relative error **`1.00 × 10⁻⁹`**, matching the exact theoretical Wiener regularization bias `λ / (1 + λ)`.

---

## 7. Scope & Limitations

To ensure transparent reporting, this validation establishes the statistical and numerical correctness of AnovaCraft's computational engine with the following explicitly bounded scope:

1. **Quantitative oracle vs. execution validation:** All 41 direct functions and ~95 core statistical analyses/sub-variants were verified quantitatively against independent numerical oracles (403 explicit assertions). Complex iterative/heuristic/visualization routines (e.g., `random-forest`, `boosted-trees`, `neural-network`, `gaussian-process`, `support-vector-machine`, `model-search`, `topic-model`, `functional-data`, `t-sne`, `umap`, `image-filter`, `image-restoration`, `scatter-3d`, `data-surface`, `image-plot`, `graph`) were validated for clean execution, finite outputs, and zero unexpected `NaN`/`Inf` values, rather than bit-for-bit replication of an external ML implementation.
2. **External I/O & GUI interactions:** Because tests ran inside the macOS App Sandbox using inline tables, external database/web connectors (SQLite, PostgreSQL, MySQL, ODBC, HTTP URLs), spreadsheet/document I/O (`.xlsx`, `.ods`, `.pdf`, `.docx`, `.pptx`), and interactive GUI features (plot rendering, brushing, profilers, dashboards, notebooks) were outside the scope of this numerical validation.
3. **One-sided chart sentinel values:** On upper-limit-only control charts (`Hotelling T²`, `PCA T²`, `PCA SPE`, and `Monitoring Limits`), `limit.center` and `limit.lower` are intentionally represented as `NaN` in the plot data structure to denote the absence of a center line or lower control limit. Zero unexpected `NaN` or `Inf` values appeared in any statistical table or computed metric.

---

## 8. Independent Reproduction Instructions

Anyone with a copy of `AnovaCraft.app` and Python 3 (standard library only; no third-party packages required) can reproduce this entire validation end-to-end:

1. **Generate the independent reference oracles** (optional; pre-generated JSONs are included):
   ```sh
   python3 blackbox-validation/build_oracle.py
   python3 blackbox-validation/build_oracle_p3.py
   python3 blackbox-validation/build_oracle_complete.py
   ```
2. **Run the validation suite inside `AnovaCraft.app`:**
   - Open `AnovaCraft.app`.
   - Choose **Scripts ▸ Open script…** and select `blackbox-validation/anovacraft_validate_all.rhai`.
   - Press **Run** (`⌘+Enter`). Confirm `Direct fn checks FAIL : 0` and `Errors : 0` in the Output pane.
   - Select the newly opened **`AnovaCraft_Full_Validation`** tab and choose **File ▸ Save As…** to save it as `blackbox-validation/AnovaCraft_Full_Validation.csv`.
3. **Run the automated audit:**
   ```sh
   python3 blackbox-validation/audit_all.py blackbox-validation/AnovaCraft_Full_Validation.csv
   ```
   Expected final summary:
   ```text
   OVERALL SUMMARY: 403 PASS | 0 FAIL/ERROR | 0 MISSING | 221 ANALYSES EXECUTED
   ```

### Running it from source, without the app

Outside the App Store sandbox the script saves its own results, so the headless
script runner can run the whole suite against the current source:

```sh
./blackbox-validation/run.sh
```

This builds `anovacraft-run`, runs `anovacraft_validate_all.rhai` (about 7 s),
overwrites `AnovaCraft_Full_Validation.csv` with the new results, and runs
`audit_all.py` on them, exiting non-zero if any check fails. On 2026-12-16 the
source on `main` (version 1.0.0) gave the same 403 PASS, 0 FAIL, 0 MISSING on Linux.
