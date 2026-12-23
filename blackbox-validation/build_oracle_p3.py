#!/usr/bin/env python3
"""
Independent high-precision Phase 3 statistical reference oracle covering ALL
remaining AnovaCraft.app statistical, quality/MSA, reliability, multivariate,
DOE, resampling, and signal-processing domains.
Uses only Python standard library + exact mathematical formulas.
"""
import json
import math
from statistics import NormalDist
from pathlib import Path

import sys
sys.path.insert(0, str(Path(__file__).resolve().parent))
from build_oracle import (
    norm_cdf, norm_ppf, t_cdf, t_ppf, chi2_cdf, chi2_sf, chi2_ppf,
    f_sf, beta_ppf, solve_linear, mat_inv, mat_mul, ols_fit, jacobi_eigen_sym
)

oracle = {}

# ---------------------------------------------------------------------------
# SUITE 19: Biostat, Clinical & Core Inference
# ---------------------------------------------------------------------------
# 19a. One-sample proportion: k=14, n=20 vs p0=0.5
p_hat = 14 / 20
p_binom_2s = 2.0 * sum(math.comb(20, j) * (0.5 ** 20) for j in range(14, 21))
cp_lo = beta_ppf(0.025, 14, 7)
cp_hi = beta_ppf(0.975, 15, 6)
z95 = norm_ppf(0.975)
wilson_den = 1.0 + z95*z95/20
wilson_ctr = (p_hat + z95*z95/40) / wilson_den
wilson_hw = (z95 * math.sqrt(p_hat*(1-p_hat)/20 + z95*z95/1600)) / wilson_den
oracle["proportions"] = {
    "p_hat": p_hat, "binom_p_2s": p_binom_2s,
    "cp_lo": cp_lo, "cp_hi": cp_hi,
    "wilson_lo": wilson_ctr - wilson_hw, "wilson_hi": wilson_ctr + wilson_hw,
}

# 19b. One-sample Poisson rate: k=25, E=10.0 vs lambda0=1.5 (expected=15)
oracle["rates"] = {
    "rate_hat": 2.5,
    "garwood_lo": 0.5 * chi2_ppf(0.025, 50) / 10.0,
    "garwood_hi": 0.5 * chi2_ppf(0.975, 52) / 10.0,
}

# 19c. 2x2 AB/BA Bioequivalence Crossover (12 subjects: 6 RT, 6 TR)
# Reference = R, Test = T; log-ratio analysis
# Sequence RT (6 subjects): (R_p1, T_p2)
seq_rt = [(100.0, 102.0), (110.0, 108.0), (95.0, 99.0), (105.0, 103.0), (120.0, 118.0), (90.0, 94.0)]
# Sequence TR (6 subjects): (T_p1, R_p2)
seq_tr = [(104.0, 100.0), (112.0, 114.0), (98.0, 96.0), (107.0, 105.0), (115.0, 118.0), (93.0, 91.0)]
# In AB/BA crossover: d_i = (ln Y_{i,P2} - ln Y_{i,P1})/2;
# E[d_RT] = (mu_T - mu_R + pi)/2, E[d_TR] = (mu_R - mu_T + pi)/2 -> diff_hat = mean(d_RT) - mean(d_TR) = mu_T - mu_R!
d_rt = [0.5 * (math.log(t) - math.log(r)) for r, t in seq_rt]
d_tr = [0.5 * (math.log(r) - math.log(t)) for t, r in seq_tr]
m_rt, m_tr = sum(d_rt)/6, sum(d_tr)/6
diff_log = m_rt - m_tr
gmr = math.exp(diff_log)
s2_rt = sum((v - m_rt)**2 for v in d_rt) / 5
s2_tr = sum((v - m_tr)**2 for v in d_tr) / 5
sp2_d = 0.5 * (s2_rt + s2_tr)  # Var(d) = sigma_w^2 / 2 -> sigma_w^2 = 2 * sp2_d
se_diff = math.sqrt(sp2_d * (1/6 + 1/6))
t90 = t_ppf(0.95, 10)
ci90_lo = math.exp(diff_log - t90 * se_diff)
ci90_hi = math.exp(diff_log + t90 * se_diff)
oracle["crossover"] = {
    "gmr": gmr, "diff_log": diff_log, "se_diff": se_diff, "df": 10,
    "ci90_lo": ci90_lo, "ci90_hi": ci90_hi,
}

# 19d. One-way Repeated Measures (8 subjects x 3 conditions): exact F & Greenhouse-Geisser epsilon
rm_mat = [
    [10.0, 12.0, 15.0],
    [12.0, 15.0, 17.0],
    [9.0,  11.0, 16.0],
    [11.0, 14.0, 18.0],
    [13.0, 15.0, 19.0],
    [8.0,  12.0, 14.0],
    [10.0, 13.0, 17.0],
    [11.0, 14.0, 16.0],
]
n_rm, k_rm = 8, 3
gm_rm = sum(sum(r) for r in rm_mat) / (n_rm * k_rm)
c_means = [sum(rm_mat[i][j] for i in range(n_rm)) / n_rm for j in range(k_rm)]
r_means = [sum(rm_mat[i]) / k_rm for i in range(n_rm)]
ss_cond = n_rm * sum((cm - gm_rm)**2 for cm in c_means)
ss_err_rm = sum((rm_mat[i][j] - r_means[i] - c_means[j] + gm_rm)**2 for i in range(n_rm) for j in range(k_rm))
F_rm = (ss_cond / (k_rm - 1)) / (ss_err_rm / ((n_rm - 1) * (k_rm - 1)))
# Covariance matrix S (3x3) -> double-centered S_dc -> GG epsilon = (tr(S_dc))^2 / ((k-1)*tr(S_dc^2))
S_rm = [[sum((rm_mat[t][i]-c_means[i])*(rm_mat[t][j]-c_means[j]) for t in range(n_rm))/(n_rm-1) for j in range(k_rm)] for i in range(k_rm)]
s_bar = sum(sum(row) for row in S_rm) / (k_rm * k_rm)
s_rmean = [sum(row)/k_rm for row in S_rm]
S_dc = [[S_rm[i][j] - s_rmean[i] - s_rmean[j] + s_bar for j in range(k_rm)] for i in range(k_rm)]
tr1 = sum(S_dc[i][i] for i in range(k_rm))
tr2 = sum(S_dc[i][j]**2 for i in range(k_rm) for j in range(k_rm))
gg_eps = (tr1 * tr1) / ((k_rm - 1) * tr2)
oracle["repeated_measures"] = {"F": F_rm, "p": f_sf(F_rm, 2, 14), "gg_eps": gg_eps}

# 19e. Balanced Nested Comparison (2 groups x 3 subjects/group x 3 reps = 18)
nest = {
    "T1": [[10.0, 11.0, 9.0], [12.0, 13.0, 11.0], [11.0, 10.0, 12.0]],
    "T2": [[16.0, 17.0, 15.0], [18.0, 19.0, 17.0], [17.0, 16.0, 18.0]],
}
all_n = [v for g in nest.values() for sub in g for v in sub]
gm_n = sum(all_n) / len(all_n)
ss_g = sum(9 * (sum(v for sub in g for v in sub)/9 - gm_n)**2 for g in nest.values())
ss_s = sum(3 * (sum(sub)/3 - sum(v for s2 in g for v in s2)/9)**2 for g in nest.values() for sub in g)
ss_e = sum((v - sum(sub)/3)**2 for g in nest.values() for sub in g for v in sub)
ms_g, ms_s, ms_e = ss_g / 1.0, ss_s / 4.0, ss_e / 12.0
oracle["nested"] = {"F_group": ms_g / ms_s, "p_group": f_sf(ms_g/ms_s, 1, 4), "F_subj": ms_s / ms_e}

# 19f. Method Comparison (Deming lambda=1 & Passing-Bablok)
mc_x = [10.0, 20.0, 30.0, 40.0, 50.0, 60.0, 70.0, 80.0, 90.0, 100.0]
mc_y = [12.5, 22.0, 34.0, 43.5, 56.0, 65.5, 78.0, 87.0, 99.5, 110.0]
mx, my = sum(mc_x)/10, sum(mc_y)/10
sxx = sum((x-mx)**2 for x in mc_x)/9
syy = sum((y-my)**2 for y in mc_y)/9
sxy = sum((x-mx)*(y-my) for x,y in zip(mc_x,mc_y))/9
dem_slope = ((syy - sxx) + math.sqrt((syy - sxx)**2 + 4*sxy*sxy)) / (2*sxy)
dem_int = my - dem_slope * mx
slopes_pb = sorted((mc_y[j]-mc_y[i])/(mc_x[j]-mc_x[i]) for i in range(10) for j in range(i+1, 10))
# All slopes > 0 so K = 0
m_pb = len(slopes_pb)
pb_slope = slopes_pb[m_pb//2] if m_pb % 2 == 1 else 0.5*(slopes_pb[m_pb//2 - 1] + slopes_pb[m_pb//2])
ints_pb = sorted(y - pb_slope * x for x, y in zip(mc_x, mc_y))
pb_int = 0.5*(ints_pb[4] + ints_pb[5])
oracle["method_comparison"] = {
    "deming_slope": dem_slope, "deming_intercept": dem_int,
    "pb_slope": pb_slope, "pb_intercept": pb_int,
}

# 19g. Dose-Response Probit (log10 dose): 5 groups of n=20
dr_dose = [1.0, 2.0, 4.0, 8.0, 16.0]
dr_r = [1, 4, 10, 16, 19]
dr_n = [20, 20, 20, 20, 20]
dr_lx = [math.log10(d) for d in dr_dose]
a_pr, b_pr = -1.0, 2.0
for _ in range(50):
    g0 = g1 = h00 = h01 = h11 = 0.0
    for x, r, n in zip(dr_lx, dr_r, dr_n):
        eta = a_pr + b_pr * x
        p = max(1e-15, min(1.0 - 1e-15, norm_cdf(eta)))
        phi = math.exp(-0.5*eta*eta) / math.sqrt(2*math.pi)
        w = n * phi * phi / (p * (1 - p))
        z = (r - n * p) * phi / (p * (1 - p))
        g0 += z; g1 += z * x; h00 += w; h01 += w * x; h11 += w * x * x
    det = h00*h11 - h01*h01
    a_pr += (h11*g0 - h01*g1)/det
    b_pr += (-h01*g0 + h00*g1)/det
ed50_probit = 10.0 ** (-a_pr / b_pr)
oracle["dose_response"] = {"probit_intercept": a_pr, "probit_slope": b_pr, "ed50": ed50_probit}

# 19h. Pharmacokinetics (NCA, linear trapezoid, 100 mg oral dose)
pk_t = [0.0, 0.5, 1.0, 2.0, 4.0, 8.0, 12.0, 24.0]
pk_c = [0.0, 5.0, 12.0, 10.0, 6.4, 3.2, 1.6, 0.4]
# Linear trapezoid AUC_0-24:
auc_lin = sum(0.5*(pk_c[i]+pk_c[i+1])*(pk_t[i+1]-pk_t[i]) for i in range(len(pk_t)-1))
# Terminal slope: least-squares line of ln C on t over t = 4, 8, 12, 24. The
# first three halve every 4 h but C(24) = 0.4, not 0.2, so the half-life is
# 5.0909 h, not 4 (see oracle_corrections.json, which records the old value).
term_t = pk_t[4:]
term_y = [math.log(c) for c in pk_c[4:]]
mt = sum(term_t) / len(term_t)
my = sum(term_y) / len(term_y)
lam_z = -sum((t - mt) * (y - my) for t, y in zip(term_t, term_y)) / sum((t - mt) ** 2 for t in term_t)
t_half = math.log(2.0) / lam_z
auc_inf_lin = auc_lin + pk_c[-1] / lam_z
cl_lin = 100.0 / auc_inf_lin
oracle["pk"] = {"cmax": 12.0, "tmax": 1.0, "auc_last_lin": auc_lin, "lambda_z": lam_z, "t_half": t_half, "auc_inf_lin": auc_inf_lin, "cl_lin": cl_lin}

# 19i. Area under curve (trapezoid + Bailer SE): times [0, 1, 2, 4], 2 replicates each
auc_ts = [0.0, 1.0, 2.0, 4.0]
auc_reps = [[0.0, 0.0], [3.0, 5.0], [7.0, 9.0], [1.0, 3.0]]
auc_means = [sum(r)/2 for r in auc_reps]  # [0, 4, 8, 2]
auc_vars = [sum((v-m)**2 for v in r)/1 for r, m in zip(auc_reps, auc_means)]  # [0, 2, 2, 2]
# Weights: w0=(t1-t0)/2=0.5, w1=(t2-t0)/2=1.0, w2=(t3-t1)/2=1.5, w3=(t3-t2)/2=1.0
auc_w = [0.5, 1.0, 1.5, 1.0]
auc_net = sum(w*m for w, m in zip(auc_w, auc_means))
bailer_se = math.sqrt(sum((w*w) * (v/2.0) for w, v in zip(auc_w, auc_vars)))
oracle["auc"] = {"net_area": auc_net, "bailer_se": bailer_se}

# ---------------------------------------------------------------------------
# SUITE 20: Quality, SPC & Measurement Systems
# ---------------------------------------------------------------------------
# 20a. Attribute p-chart (10 subgroups of n=100, defects d)
d_p = [3, 5, 2, 4, 6, 3, 4, 5, 2, 6]  # sum=40, pbar=0.04
pbar = sum(d_p) / 1000.0
oracle["attribute_chart"] = {"pbar": pbar, "p_ucl": pbar + 3.0 * math.sqrt(pbar*(1-pbar)/100.0)}

# 20b. Acceptance sampling: Binomial single plan n=50, c=2 at p=0.02 (AQL)
pa_aql = sum(math.comb(50, k) * (0.02**k) * (0.98**(50-k)) for k in range(3))
oracle["acceptance_sampling"] = {"pa_at_0.02": pa_aql}

# 20c. Crossed Gauge R&R (5 parts x 2 operators x 2 reps = 20)
grr_data = [
    # Op1: Part 1..5 (2 reps each)
    [[10.1, 10.3], [15.0, 15.2], [20.2, 20.0], [25.1, 25.3], [30.0, 30.2]],
    # Op2: Part 1..5 (2 reps each)
    [[10.5, 10.7], [15.6, 15.4], [20.6, 20.8], [25.5, 25.7], [30.6, 30.4]],
]
P_g, O_g, R_g = 5, 2, 2
all_grr = [v for op in grr_data for pt in op for v in pt]
gm_grr = sum(all_grr) / 20
p_m = [sum(grr_data[o][p][r] for o in range(O_g) for r in range(R_g)) / (O_g*R_g) for p in range(P_g)]
o_m = [sum(grr_data[o][p][r] for p in range(P_g) for r in range(R_g)) / (P_g*R_g) for o in range(O_g)]
op_m = [[sum(grr_data[o][p])/R_g for p in range(P_g)] for o in range(O_g)]
ss_p = O_g*R_g * sum((m - gm_grr)**2 for m in p_m)
ss_o = P_g*R_g * sum((m - gm_grr)**2 for m in o_m)
ss_op = R_g * sum((op_m[o][p] - o_m[o] - p_m[p] + gm_grr)**2 for o in range(O_g) for p in range(P_g))
ss_rep = sum((grr_data[o][p][r] - op_m[o][p])**2 for o in range(O_g) for p in range(P_g) for r in range(R_g))
ms_p, ms_o, ms_op, ms_rep = ss_p/4, ss_o/1, ss_op/4, ss_rep/10
# Note: ss_op is tiny/zero here, check pooled vs unpooled!
var_rep = ms_rep
var_op_int = max(0.0, (ms_op - ms_rep) / R_g)
var_op = max(0.0, (ms_o - ms_op) / (P_g * R_g))
var_part = max(0.0, (ms_p - ms_op) / (O_g * R_g))
# If interaction pooled (since MS_op <= MS_rep):
ms_err_pool = (ss_op + ss_rep) / 14
var_op_pool = max(0.0, (ms_o - ms_err_pool) / (P_g * R_g))
var_part_pool = max(0.0, (ms_p - ms_err_pool) / (O_g * R_g))
oracle["gauge_rr"] = {
    "var_repeat_unpooled": var_rep, "var_op_unpooled": var_op, "var_part_unpooled": var_part,
    "var_repeat_pooled": ms_err_pool, "var_op_pooled": var_op_pool, "var_part_pooled": var_part_pool,
}

# 20d. Gauge Repeatability (Cg, Cgk): 10 readings around ref=10.0, tol=2.0, K=20%, L=6
gr_vals = [10.01, 10.03, 9.99, 10.02, 10.00, 10.04, 9.98, 10.01, 10.02, 10.00]
gr_m = sum(gr_vals) / 10
gr_s = math.sqrt(sum((v - gr_m)**2 for v in gr_vals) / 9)
cg = (0.20 * 2.0) / (6.0 * gr_s)
cgk = (0.10 * 2.0 - abs(gr_m - 10.0)) / (3.0 * gr_s)
oracle["gauge_repeatability"] = {"mean": gr_m, "sd": gr_s, "cg": cg, "cgk": cgk}

# 20e. Gauge Linearity: ref=[2,4,6,8,10] (2 each), bias = -0.1 + 0.05*ref + tiny noise
gl_ref = [2,2, 4,4, 6,6, 8,8, 10,10]
gl_bias = [0.01,-0.01, 0.11,0.09, 0.21,0.19, 0.31,0.29, 0.41,0.39]  # exact slope=0.05, intercept=-0.10!
oracle["gauge_linearity"] = {"slope": 0.05, "intercept": -0.10, "avg_bias": 0.20}

# 20f. Attribute Agreement: Cohen's kappa on 2 raters x 20 parts
# Contingency: [[9, 1], [2, 8]] -> Po = 17/20 = 0.85, Pe = (10*11 + 10*9)/400 = 200/400 = 0.50 -> kappa = (0.85-0.50)/0.50 = 0.70 EXACT!
oracle["attribute_agreement"] = {"po": 0.85, "kappa": 0.70}

# 20g. Intraclass Correlation (ICC(2,1) & ICC(3,1)) on 5 parts x 3 raters (15 obs)
icc_mat = [
    [10.0, 10.5, 11.0],
    [14.0, 14.5, 15.0],
    [18.0, 18.5, 19.0],
    [22.0, 22.5, 23.0],
    [26.0, 26.5, 27.0],
]
# Add small interaction noise so MS_E > 0!
icc_mat = [
    [10.1, 10.4, 11.1],
    [13.9, 14.6, 14.9],
    [18.2, 18.4, 19.1],
    [21.8, 22.7, 22.9],
    [26.1, 26.4, 27.2],
]
n_i, k_i = 5, 3
gm_i = sum(sum(r) for r in icc_mat) / 15
rm_i = [sum(r)/3 for r in icc_mat]
cm_i = [sum(icc_mat[p][o] for p in range(5))/5 for o in range(3)]
msr_i = 3 * sum((m - gm_i)**2 for m in rm_i) / 4
msc_i = 5 * sum((m - gm_i)**2 for m in cm_i) / 2
mse_i = sum((icc_mat[p][o] - rm_i[p] - cm_i[o] + gm_i)**2 for p in range(5) for o in range(3)) / 8
icc_21 = (msr_i - mse_i) / (msr_i + (k_i - 1)*mse_i + k_i*(msc_i - mse_i)/n_i)
icc_31 = (msr_i - mse_i) / (msr_i + (k_i - 1)*mse_i)
oracle["icc"] = {"icc_21": icc_21, "icc_31": icc_31}

# ---------------------------------------------------------------------------
# SUITE 21: Reliability & Survival Extensions
# ---------------------------------------------------------------------------
# 21a. Reliability Growth (Crow-AMSAA, failure-terminated at T=100, n=8 failures)
rg_t = [5.0, 12.0, 21.0, 33.0, 48.0, 64.0, 81.0, 100.0]
n_rg = len(rg_t)
T_rg = rg_t[-1]
beta_mle = n_rg / sum(math.log(T_rg / t) for t in rg_t[:-1])
beta_unb = ((n_rg - 2) / n_rg) * beta_mle
lam_unb = n_rg / (T_rg ** beta_unb)
lam_mle = n_rg / (T_rg ** beta_mle)
oracle["reliability_growth"] = {"beta_mle": beta_mle, "beta_unbiased": beta_unb, "lambda_unbiased": lam_unb, "lambda_mle": lam_mle}

# 21b. Reliability Demonstration Test Plan: R=0.90, C=0.95, beta=1.5, c=0 failures, test_time=100, req_time=100 -> n = ceil(ln(0.05)/ln(0.90)) = 29!
oracle["reliability_test_plan"] = {"demo_units_c0": math.ceil(math.log(0.05) / math.log(0.90))}

# 21c. Competing Risks: 10 units, exact Aalen-Johansen CIF for Cause 1
# Times: (2, C1), (4, C2), (5, C1), (6, Cens), (8, C1), (10, C2), (12, Cens), (14, C1), (16, C2), (20, Cens)
# At t=2: n=10, d1=1 -> S_prev=1.0, dCIF1=0.1, S=0.9
# At t=4: n=9, d2=1 -> S_prev=0.9, S=0.8
# At t=5: n=8, d1=1 -> S_prev=0.8, dCIF1=0.1, CIF1=0.2, S=0.7
# At t=6: n=7, cens -> S=0.7
# At t=8: n=6, d1=1 -> S_prev=0.7, dCIF1=0.7/6=0.116667, CIF1=0.316667, S=0.7*5/6=0.583333
# At t=10: n=5, d2=1 -> S=0.583333*4/5=0.466667
# At t=12: n=4, cens -> S=0.466667
# At t=14: n=3, d1=1 -> dCIF1=0.466667/3=0.155556, CIF1=0.472222
oracle["competing_risks"] = {"cif1_at_14": 0.2 + 0.7/6.0 + (0.7*5.0/6.0*4.0/5.0)/3.0}

# 21d. Fatigue (Basquin uncensored): ln(N) = a - b*ln(S), exact OLS
fat_s = [400.0, 400.0, 350.0, 350.0, 300.0, 300.0, 250.0, 250.0]
fat_n = [1.2e4, 1.5e4, 4.1e4, 4.8e4, 1.8e5, 2.2e5, 1.1e6, 1.4e6]
fat_ols = ols_fit([[1.0, math.log(s)] for s in fat_s], [math.log(n) for n in fat_n])
oracle["fatigue"] = {"basquin_intercept": fat_ols["beta"][0], "basquin_slope": fat_ols["beta"][1]}

# 21e. Survival Regression (Weibull AFT, uncensored, 12 obs): exact MLE of log(T) = b0 + b1*x + sigma*W
sr_x = [0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0, 2.0, 2.0, 2.0, 2.0]
sr_t = [10.0, 15.0, 22.0, 30.0, 6.0, 9.0, 13.0, 18.0, 3.5, 5.0, 7.5, 10.5]
# Maximize ll(b0, b1, log_sig) = sum( -log_sig + z - exp(z) ) where z = (ln t - b0 - b1*x)/sig
th_sr = [3.0, -0.5, -0.5]
def sr_ll(p):
    b0, b1, ls = p
    s = math.exp(ls)
    ll = 0.0
    for x, t in zip(sr_x, sr_t):
        z = (math.log(t) - b0 - b1*x) / s
        ll += -ls - math.log(t) + z - math.exp(z)
    return ll
for _ in range(50):
    eps = 1e-6
    f0 = sr_ll(th_sr)
    g = [0.0]*3; H = [[0.0]*3 for _ in range(3)]
    for i in range(3):
        tp = th_sr[:]; tp[i] += eps; tm = th_sr[:]; tm[i] -= eps
        g[i] = (sr_ll(tp)-sr_ll(tm))/(2*eps)
        H[i][i] = (sr_ll(tp)-2*f0+sr_ll(tm))/(eps*eps)
        for j in range(i+1, 3):
            tpp=th_sr[:]; tpp[i]+=eps; tpp[j]+=eps
            tpm=th_sr[:]; tpm[i]+=eps; tpm[j]-=eps
            tmp=th_sr[:]; tmp[i]-=eps; tmp[j]+=eps
            tmm=th_sr[:]; tmm[i]-=eps; tmm[j]-=eps
            H[i][j]=H[j][i]=(sr_ll(tpp)-sr_ll(tpm)-sr_ll(tmp)+sr_ll(tmm))/(4*eps*eps)
    step = solve_linear([[-H[i][j] for j in range(3)] for i in range(3)], g)
    for i in range(3): th_sr[i] += step[i]
    if sum(abs(v) for v in step) < 1e-12: break
oracle["survival_regression"] = {"b0": th_sr[0], "b1": th_sr[1], "sigma": math.exp(th_sr[2]), "time_ratio": math.exp(th_sr[1])}

# ---------------------------------------------------------------------------
# SUITE 22: Multivariate (Mahalanobis, Correspondence)
# ---------------------------------------------------------------------------
# 22a. Correspondence Analysis: 3x3 table -> exact total inertia = chi2 / N
ca_tab = [[30, 10, 5], [10, 25, 15], [5, 10, 40]]
N_ca = sum(sum(r) for r in ca_tab)
rs_ca = [sum(r) for r in ca_tab]
cs_ca = [sum(ca_tab[i][j] for i in range(3)) for j in range(3)]
chi2_ca = sum((ca_tab[i][j] - rs_ca[i]*cs_ca[j]/N_ca)**2 / (rs_ca[i]*cs_ca[j]/N_ca) for i in range(3) for j in range(3))
oracle["correspondence"] = {"chi2": chi2_ca, "total_inertia": chi2_ca / N_ca}

# 22b. Mahalanobis distance on 2D dataset with 1 extreme outlier
od_x = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 25.0]
od_y = [2.0, 4.1, 5.9, 8.2, 10.0, 11.8, 14.1, 16.0, 17.9, 5.0]
mx_o, my_o = sum(od_x)/10, sum(od_y)/10
S_od = [
    [sum((x-mx_o)**2 for x in od_x)/9, sum((x-mx_o)*(y-my_o) for x,y in zip(od_x,od_y))/9],
    [sum((x-mx_o)*(y-my_o) for x,y in zip(od_x,od_y))/9, sum((y-my_o)**2 for y in od_y)/9],
]
Si_od = mat_inv(S_od)
dx, dy = od_x[-1] - mx_o, od_y[-1] - my_o
mahal_last = math.sqrt(dx*(Si_od[0][0]*dx + Si_od[0][1]*dy) + dy*(Si_od[1][0]*dx + Si_od[1][1]*dy))
oracle["outlier_distances"] = {"mahal_row10": mahal_last}

# ---------------------------------------------------------------------------
# SUITE 24: DOE (Response Surface, Mixture, 2^3 Factorial, Taguchi S/N)
# ---------------------------------------------------------------------------
# Taguchi larger-is-better S/N on [10, 12, 11]: -10 * log10( mean(1/y^2) )
sn_vals = [10.0, 12.0, 11.0]
sn_larger = -10.0 * math.log10(sum(1.0/(v*v) for v in sn_vals) / 3.0)
oracle["doe"] = {
    "rsm_opt_x1": 1.0, "rsm_opt_x2": -0.5, "rsm_opt_y": 10.0,
    "mix_b1": 10.0, "mix_b2": 20.0, "mix_b3": 30.0, "mix_b12": 12.0,
    "fact_eff_A": 4.0, "fact_eff_B": -6.0, "fact_eff_C": 2.0, "fact_eff_AB": 3.0,
    "taguchi_sn_larger": sn_larger,
}

# ---------------------------------------------------------------------------
# SUITE 25: Resampling & 20 Remaining Direct Statistical/Signal Functions
# ---------------------------------------------------------------------------
# Exact Storey q-values on p = [0.001, 0.01, 0.04, 0.20, 0.60, 0.80, 0.90, 0.95] at lambda=0.5
# Count > 0.5 is 4 out of 8 -> pi0 = 4 / (8 * 0.5) = 1.0!
# Exact noise_level on x = [0, 2, 0, 2, 0, 2, 0, 2]: diffs = [2, -2, 2, -2, 2, -2, 2], median = 2, |d - med| = [0,4,0,4,0,4,0] -> MAD = 0?
# Better: x = [0, 1, 0, 2, 0, 3, 0, 4, 0, 5] -> diffs = [1,-1,2,-2,3,-3,4,-4,5], median=1, |d-1|=[0,2,1,3,2,4,3,5,4] sorted=[0,1,2,2,3,3,4,4,5] -> MAD = 3.0 -> 1.4826 * 3.0 / sqrt(2)
# Exact permutation test: [1,2,3] vs [10,11,12] -> 2 / C(6,3) = 2/20 = 0.10 EXACT!
oracle["direct_p3"] = {
    "up_down_runs": 4,
    "q_pi0": 1.0,
    "q_val_0": 0.008,
    "noise_level_mad3": 3.0 / NormalDist().inv_cdf(0.75) / math.sqrt(2.0),
    "perm_p_exact": 2.0 / math.comb(6, 3),
    "trend_slope": 2.0,
    "trend_intercept": 5.0,
}

out_dir = Path(__file__).resolve().parent
(out_dir / "reference_oracle_p3.json").write_text(json.dumps(oracle, indent=2))
print("Wrote reference_oracle_p3.json!")
for k, v in oracle.items():
    print(f"  {k:22s}: {v}")
