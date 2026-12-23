# Second references for the black-box oracles

First-reference values: 563; covered by a second reference: 489 (87%); comparisons: 1009; disagreements settled by a correction to the first reference: 16; open disagreements: 0.

Agreement needs LRE ≥ 9 for closed forms and ≥ 6 for iterative solvers.

## Disagreements settled (see blackbox-validation/oracle_corrections.json)

| Value | Second reference | First (oracle) | Second | LRE | Corrected value | Why |
|---|---|---|---|---|---|---|
| `direct/grubbs_p` | python | 7.2049477495284009e-09 | 7.2049485445414442e-09 | 7.0 | 7.2049485445414459e-09 | The expected value typed into the black-box script was off in the 7th digit (the check's 1e-5 tolerance hid it); the engine's value equals 2n P(T > t) to 15 digits. Settled by SciPy t.sf and a 50-digit mpmath evaluation. The script now carries the corrected value. |
| `direct/grubbs_p` | python:mpmath | 7.2049477495284009e-09 | 7.2049485445414459e-09 | 7.0 | 7.2049485445414459e-09 | The expected value typed into the black-box script was off in the 7th digit (the check's 1e-5 tolerance hid it); the engine's value equals 2n P(T > t) to 15 digits. Settled by SciPy t.sf and a 50-digit mpmath evaluation. The script now carries the corrected value. |
| `direct/grubbs_p` | r | 7.2049477495284009e-09 | 7.2049485445414401e-09 | 7.0 | 7.2049485445414459e-09 | The expected value typed into the black-box script was off in the 7th digit (the check's 1e-5 tolerance hid it); the engine's value equals 2n P(T > t) to 15 digits. Settled by SciPy t.sf and a 50-digit mpmath evaluation. The script now carries the corrected value. |
| `reference_oracle/phase2_ordinal_nominal.ord_se_beta` | python | 0.62031834104470052 | 0.6211798489007937 | 2.9 | 0.62117987237852612 | The oracle took the standard error from a finite-difference Hessian with step 1e-6, which loses about half the digits (re-running it under another Python gives 0.62196). Settled by a 40-digit mpmath Hessian (mp.diff) and statsmodels OrderedModel, which agree to 8 digits. |
| `reference_oracle/phase2_ordinal_nominal.ord_se_beta` | python:mpmath | 0.62031834104470052 | 0.62117987237852612 | 2.9 | 0.62117987237852612 | The oracle took the standard error from a finite-difference Hessian with step 1e-6, which loses about half the digits (re-running it under another Python gives 0.62196). Settled by a 40-digit mpmath Hessian (mp.diff) and statsmodels OrderedModel, which agree to 8 digits. |
| `reference_oracle/phase2_ordinal_nominal.ord_se_beta` | r | 0.62031834104470052 | 0.62117958809210205 | 2.9 | 0.62117987237852612 | The oracle took the standard error from a finite-difference Hessian with step 1e-6, which loses about half the digits (re-running it under another Python gives 0.62196). Settled by a 40-digit mpmath Hessian (mp.diff) and statsmodels OrderedModel, which agree to 8 digits. |
| `reference_oracle_p3/direct_p3.noise_level_mad3` | python | 3.1450695413615257 | 3.1450742475225919 | 5.8 | 3.1450742475225915 | The oracle used the rounded constant 1.4826 for 1/Phi^-1(0.75) = 1.482602218505602; the black-box script already used the exact constant, and build_oracle_p3.py now does too. Settled by SciPy median_abs_deviation(scale='normal'). |
| `reference_oracle_p3/direct_p3.noise_level_mad3` | r | 3.1450695413615257 | 3.1450742475225901 | 5.8 | 3.1450742475225915 | The oracle used the rounded constant 1.4826 for 1/Phi^-1(0.75) = 1.482602218505602; the black-box script already used the exact constant, and build_oracle_p3.py now does too. Settled by SciPy median_abs_deviation(scale='normal'). |
| `reference_oracle_p3/pk.auc_inf_lin` | python | 76.008312065422345 | 76.637851719628443 | 2.1 | 76.637851719628443 | As pk.lambda_z. |
| `reference_oracle_p3/pk.auc_inf_lin` | r | 76.008312065422345 | 76.637851719628401 | 2.1 | 76.637851719628443 | As pk.lambda_z. |
| `reference_oracle_p3/pk.cl_lin` | python | 1.3156455824716562 | 1.3048382458036472 | 2.1 | 1.3048382458036472 | As pk.lambda_z. |
| `reference_oracle_p3/pk.cl_lin` | r | 1.3156455824716562 | 1.30483824580365 | 2.1 | 1.3048382458036472 | As pk.lambda_z. |
| `reference_oracle_p3/pk.lambda_z` | python | 0.17328679513998632 | 0.1361539104671321 | 0.6 | 0.1361539104671321 | The oracle assumed C(24 h) = 0.2 (an exact 4 h half-life) but the data have 0.4, so the terminal log-linear fit over 4, 8, 12 and 24 h gives ln 2 / 5.0909. build_oracle_p3.py now computes the fitted slope, so a rebuilt oracle file holds the corrected value. Settled by NumPy polyfit and exact rational least squares. |
| `reference_oracle_p3/pk.lambda_z` | r | 0.17328679513998632 | 0.13615391046713199 | 0.6 | 0.1361539104671321 | The oracle assumed C(24 h) = 0.2 (an exact 4 h half-life) but the data have 0.4, so the terminal log-linear fit over 4, 8, 12 and 24 h gives ln 2 / 5.0909. build_oracle_p3.py now computes the fitted slope, so a rebuilt oracle file holds the corrected value. Settled by NumPy polyfit and exact rational least squares. |
| `reference_oracle_p3/pk.t_half` | python | 4 | 5.0909090909090917 | 0.7 | 5.0909090909090908 | As pk.lambda_z. |
| `reference_oracle_p3/pk.t_half` | r | 4 | 5.0909090909090899 | 0.7 | 5.0909090909090908 | As pk.lambda_z. |

## All comparisons

| Value | Second reference | LRE | Status | Via |
|---|---|---|---|---|
| `direct/best_test_df` | python | 15.0 | agree | N - k |
| `direct/best_test_mse` | python | 15.0 | agree | statsmodels 0.15.0 anova_lm |
| `direct/beta_2_3_cdf_0.4` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `direct/beta_2_3_cdf_0.4` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `direct/beta_2_3_cdf_0.4` | r | 15.0 | agree | R 4.3.3 stats |
| `direct/beta_2_3_pdf_0.4` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `direct/beta_2_3_pdf_0.4` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `direct/beta_2_3_pdf_0.4` | r | 15.0 | agree | R 4.3.3 stats |
| `direct/binom_10_0.3_cdf_3` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `direct/binom_10_0.3_cdf_3` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `direct/binom_10_0.3_cdf_3` | r | 15.0 | agree | R 4.3.3 stats |
| `direct/binom_10_0.3_pmf_3` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `direct/binom_10_0.3_pmf_3` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `direct/binom_10_0.3_pmf_3` | r | 15.0 | agree | R 4.3.3 stats |
| `direct/chi2_10_q_0.95` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `direct/chi2_10_q_0.95` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `direct/chi2_10_q_0.95` | r | 14.6 | agree | R 4.3.3 stats |
| `direct/chi2_1_q_0.95` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `direct/chi2_1_q_0.95` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `direct/chi2_1_q_0.95` | r | 14.9 | agree | R 4.3.3 stats |
| `direct/chi2_2_cdf_4` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `direct/chi2_2_cdf_4` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `direct/chi2_2_cdf_4` | r | 15.0 | agree | R 4.3.3 stats |
| `direct/chi2_2_q_0.95` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `direct/chi2_2_q_0.95` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `direct/chi2_2_q_0.95` | r | 15.0 | agree | R 4.3.3 stats |
| `direct/combine_fisher_p` | python | 12.9 | agree | SciPy 1.18.1 combine_pvalues(fisher) |
| `direct/combine_fisher_p` | r | 12.9 | agree | R 4.3.3 pchisq |
| `direct/combine_fisher_stat` | python | 15.0 | agree | SciPy 1.18.1 combine_pvalues(fisher) |
| `direct/combine_fisher_stat` | r | 15.0 | agree | R 4.3.3 |
| `direct/combine_stouffer_p` | python | 14.7 | agree | SciPy 1.18.1 combine_pvalues(stouffer, weighted) |
| `direct/combine_stouffer_p` | r | 14.9 | agree | R 4.3.3 pnorm |
| `direct/combine_stouffer_z` | python | 15.0 | agree | SciPy 1.18.1 combine_pvalues(stouffer, weighted) |
| `direct/combine_stouffer_z` | r | 14.9 | agree | R 4.3.3 qnorm |
| `direct/dixon_r10` | python | 15.0 | agree | NumPy |
| `direct/dunnett_df` | python | 15.0 | agree | N - k |
| `direct/dunnett_mse` | python | 15.0 | agree | statsmodels 0.15.0 anova_lm |
| `direct/dunnett_t0` | python | 15.0 | agree | SciPy 1.18.1 dunnett |
| `direct/f_2_2_cdf_3` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `direct/f_2_2_cdf_3` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `direct/f_2_2_cdf_3` | r | 15.0 | agree | R 4.3.3 stats |
| `direct/f_2_2_q_0.95` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `direct/f_2_2_q_0.95` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `direct/f_2_2_q_0.95` | r | 15.0 | agree | R 4.3.3 stats |
| `direct/f_4_12_cdf_3.259` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `direct/f_4_12_cdf_3.259` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `direct/f_4_12_cdf_3.259` | r | 15.0 | agree | R 4.3.3 stats |
| `direct/f_4_12_q_0.95` | python | 14.9 | agree | SciPy 1.18.1 scipy.stats |
| `direct/f_4_12_q_0.95` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `direct/f_4_12_q_0.95` | r | 14.9 | agree | R 4.3.3 stats |
| `direct/fft_cos_k2_im` | python | 15.0 | agree | NumPy fft |
| `direct/fft_cos_k2_re` | python | 15.0 | agree | NumPy fft |
| `direct/fft_cos_k2_re` | r | 15.0 | agree | R 4.3.3 fft |
| `direct/fn_noise_level` | python | 15.0 | agree | SciPy 1.18.1 median_abs_deviation(scale=normal) |
| `direct/fn_q_values_0` | python | 15.0 | agree | statsmodels 0.15.0 multipletests(fdr_bh) |
| `direct/fn_up_down_runs` | python | 15.0 | agree | NumPy sign changes |
| `direct/gamma_2_3_cdf_6` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `direct/gamma_2_3_cdf_6` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `direct/gamma_2_3_cdf_6` | r | 15.0 | agree | R 4.3.3 stats |
| `direct/grubbs_G` | python | 15.0 | agree | NumPy |
| `direct/grubbs_G` | r | 15.0 | agree | R 4.3.3 |
| `direct/grubbs_idx` | python | 15.0 | agree | NumPy |
| `direct/grubbs_p` | python | 7.0 | corrected | SciPy 1.18.1 t.sf (Bonferroni form of the Grubbs p-value) |
| `direct/grubbs_p` | python:mpmath | 7.0 | corrected | mpmath 50 digits Bonferroni form 2n P(T > t) |
| `direct/grubbs_p` | r | 7.0 | corrected | R 4.3.3 pt (Bonferroni form) |
| `direct/hyper_20_7_5_cdf_2` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `direct/hyper_20_7_5_cdf_2` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `direct/hyper_20_7_5_cdf_2` | r | 15.0 | agree | R 4.3.3 stats |
| `direct/hyper_20_7_5_pmf_2` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `direct/hyper_20_7_5_pmf_2` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `direct/hyper_20_7_5_pmf_2` | r | 14.9 | agree | R 4.3.3 stats |
| `direct/logistic_2_3_cdf_5` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `direct/logistic_2_3_cdf_5` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `direct/logistic_2_3_cdf_5` | r | 15.0 | agree | R 4.3.3 stats |
| `direct/lognormal_1_0.5_cdf_3` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `direct/lognormal_1_0.5_cdf_3` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `direct/lognormal_1_0.5_cdf_3` | r | 15.0 | agree | R 4.3.3 stats |
| `direct/lognormal_1_0.5_q_0.5` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `direct/lognormal_1_0.5_q_0.5` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `direct/lognormal_1_0.5_q_0.5` | r | 14.7 | agree | R 4.3.3 stats |
| `direct/median_test_chi2` | python | 15.0 | agree | SciPy 1.18.1 median_test |
| `direct/median_test_chi2` | r | 15.0 | agree | R 4.3.3 chisq.test on above/at-or-below median |
| `direct/median_test_med` | python | 15.0 | agree | SciPy 1.18.1 median_test |
| `direct/ncchi2_4_5_cdf_10` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `direct/ncchi2_4_5_cdf_10` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `direct/ncchi2_4_5_cdf_10` | r | 15.0 | agree | R 4.3.3 stats |
| `direct/ncf_3_12_6_cdf_3` | python | 14.8 | agree | SciPy 1.18.1 scipy.stats |
| `direct/ncf_3_12_6_cdf_3` | python:mpmath | 14.9 | agree | mpmath 50 digits |
| `direct/ncf_3_12_6_cdf_3` | r | 9.8 | agree | R 4.3.3 stats |
| `direct/nct_10_0_cdf_2` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `direct/nct_10_0_cdf_2` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `direct/nct_10_0_cdf_2` | r | 15.0 | agree | R 4.3.3 stats |
| `direct/nct_10_1.5_cdf_0` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `direct/nct_10_1.5_cdf_0` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `direct/nct_10_1.5_cdf_0` | r | 15.0 | agree | R 4.3.3 stats |
| `direct/nct_10_1.5_cdf_2` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `direct/nct_10_1.5_cdf_2` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `direct/nct_10_1.5_cdf_2` | r | 12.6 | agree | R 4.3.3 stats |
| `direct/normal_0_1_cdf_-6` | python | 14.4 | agree | SciPy 1.18.1 scipy.stats |
| `direct/normal_0_1_cdf_-6` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `direct/normal_0_1_cdf_-6` | r | 15.0 | agree | R 4.3.3 stats |
| `direct/normal_0_1_cdf_1.96` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `direct/normal_0_1_cdf_1.96` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `direct/normal_0_1_cdf_1.96` | r | 15.0 | agree | R 4.3.3 stats |
| `direct/normal_0_1_pdf_0` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `direct/normal_0_1_pdf_0` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `direct/normal_0_1_pdf_0` | r | 15.0 | agree | R 4.3.3 stats |
| `direct/normal_0_1_pdf_1.96` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `direct/normal_0_1_pdf_1.96` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `direct/normal_0_1_pdf_1.96` | r | 15.0 | agree | R 4.3.3 stats |
| `direct/normal_0_1_q_0.975` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `direct/normal_0_1_q_0.975` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `direct/normal_0_1_q_0.975` | r | 14.7 | agree | R 4.3.3 stats |
| `direct/normal_0_1_q_1e-12` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `direct/normal_0_1_q_1e-12` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `direct/normal_0_1_q_1e-12` | r | 15.0 | agree | R 4.3.3 stats |
| `direct/normal_100_15_cdf_130` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `direct/normal_100_15_cdf_130` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `direct/normal_100_15_cdf_130` | r | 15.0 | agree | R 4.3.3 stats |
| `direct/normal_100_15_q_0.975` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `direct/normal_100_15_q_0.975` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `direct/normal_100_15_q_0.975` | r | 14.9 | agree | R 4.3.3 stats |
| `direct/padj_bh_2` | python | 15.0 | agree | statsmodels 0.15.0 multipletests |
| `direct/padj_bh_2` | r | 15.0 | agree | R 4.3.3 p.adjust |
| `direct/padj_bonf_0` | python | 15.0 | agree | statsmodels 0.15.0 multipletests |
| `direct/padj_bonf_0` | r | 15.0 | agree | R 4.3.3 p.adjust |
| `direct/padj_bonf_4` | python | 15.0 | agree | statsmodels 0.15.0 multipletests |
| `direct/padj_bonf_4` | r | 15.0 | agree | R 4.3.3 p.adjust |
| `direct/padj_by_0` | python | 15.0 | agree | statsmodels 0.15.0 multipletests |
| `direct/padj_by_0` | r | 15.0 | agree | R 4.3.3 p.adjust |
| `direct/padj_hoch_2` | python | 15.0 | agree | statsmodels 0.15.0 multipletests |
| `direct/padj_hoch_2` | r | 15.0 | agree | R 4.3.3 p.adjust |
| `direct/padj_holm_1` | python | 15.0 | agree | statsmodels 0.15.0 multipletests |
| `direct/padj_holm_1` | r | 15.0 | agree | R 4.3.3 p.adjust |
| `direct/padj_sidak_0` | python | 15.0 | agree | statsmodels 0.15.0 multipletests |
| `direct/pois_4.5_cdf_4` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `direct/pois_4.5_cdf_4` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `direct/pois_4.5_cdf_4` | r | 15.0 | agree | R 4.3.3 stats |
| `direct/pois_4.5_pmf_4` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `direct/pois_4.5_pmf_4` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `direct/pois_4.5_pmf_4` | r | 14.7 | agree | R 4.3.3 stats |
| `direct/q_2_10_cdf_3` | python | 14.6 | agree | SciPy 1.18.1 scipy.stats |
| `direct/q_2_10_cdf_3` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `direct/q_2_10_cdf_3` | r | 10.4 | agree | R 4.3.3 stats |
| `direct/q_2_10_q_0.95` | python | 14.0 | agree | SciPy 1.18.1 scipy.stats |
| `direct/q_2_10_q_0.95` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `direct/q_2_10_q_0.95` | r | 8.7 | agree | R 4.3.3 stats qtukey (secant search) |
| `direct/q_4_12_cdf_4.19866` | python | 14.4 | agree | SciPy 1.18.1 scipy.stats |
| `direct/q_4_12_cdf_4.19866` | python:mpmath | 14.8 | agree | mpmath 50 digits |
| `direct/q_4_12_cdf_4.19866` | r | 13.4 | agree | R 4.3.3 stats |
| `direct/runs_count` | python | 15.0 | agree | enumeration |
| `direct/runs_expected` | python | 15.0 | agree | enumeration |
| `direct/runs_p_exact` | python | 15.0 | agree | enumeration |
| `direct/runs_p_fewer` | python | 15.0 | agree | enumeration |
| `direct/t_10_cdf_2.228` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `direct/t_10_cdf_2.228` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `direct/t_10_cdf_2.228` | r | 15.0 | agree | R 4.3.3 stats |
| `direct/t_10_pdf_1.5` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `direct/t_10_pdf_1.5` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `direct/t_10_pdf_1.5` | r | 14.8 | agree | R 4.3.3 stats |
| `direct/t_10_q_0.975` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `direct/t_10_q_0.975` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `direct/t_10_q_0.975` | r | 14.7 | agree | R 4.3.3 stats |
| `direct/t_1_cdf_1` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `direct/t_1_cdf_1` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `direct/t_1_cdf_1` | r | 15.0 | agree | R 4.3.3 stats |
| `direct/t_1_pdf_2` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `direct/t_1_pdf_2` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `direct/t_1_pdf_2` | r | 15.0 | agree | R 4.3.3 stats |
| `direct/t_1_q_1e-12` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `direct/t_1_q_1e-12` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `direct/t_1_q_1e-12` | r | 15.0 | agree | R 4.3.3 stats |
| `direct/t_2_cdf_2` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `direct/t_2_cdf_2` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `direct/t_2_cdf_2` | r | 15.0 | agree | R 4.3.3 stats |
| `direct/t_2_q_0.975` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `direct/t_2_q_0.975` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `direct/t_2_q_0.975` | r | 15.0 | agree | R 4.3.3 stats |
| `direct/tol_df_conf` | python | 15.0 | agree | SciPy 1.18.1 beta.cdf (Wilks) |
| `direct/tol_df_conf` | r | 15.0 | agree | R 4.3.3 pbeta (Wilks) |
| `direct/tol_norm_k` | python | 14.2 | agree | SciPy 1.18.1 quadrature of the exact coverage (Odeh-Owen) |
| `direct/tri_0_10_4_cdf_4` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `direct/tri_0_10_4_cdf_4` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `direct/uniform_2_10_cdf_5` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `direct/uniform_2_10_cdf_5` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `direct/uniform_2_10_cdf_5` | r | 15.0 | agree | R 4.3.3 stats |
| `direct/weibull_2_10_cdf_5` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `direct/weibull_2_10_cdf_5` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `direct/weibull_2_10_cdf_5` | r | 15.0 | agree | R 4.3.3 stats |
| `direct/weibull_2_10_q_0.5` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `direct/weibull_2_10_q_0.5` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `direct/weibull_2_10_q_0.5` | r | 15.0 | agree | R 4.3.3 stats |
| `reference_oracle/contingency_2x2.fisher_p` | python | 15.0 | agree | SciPy 1.18.1 fisher_exact |
| `reference_oracle/contingency_2x2.fisher_p` | r | 15.0 | agree | R 4.3.3 fisher.test |
| `reference_oracle/contingency_2x2.lr_g2` | python | 15.0 | agree | SciPy 1.18.1 chi2_contingency(lambda_=log-likelihood) |
| `reference_oracle/contingency_2x2.lr_g2` | r | 15.0 | agree | R 4.3.3 G2 from chisq.test expected counts |
| `reference_oracle/contingency_2x2.lr_p` | python | 14.1 | agree | SciPy 1.18.1 chi2_contingency(lambda_=log-likelihood) |
| `reference_oracle/contingency_2x2.lr_p` | r | 14.2 | agree | R 4.3.3 pchisq |
| `reference_oracle/contingency_2x2.odds_ratio` | python | 15.0 | agree | SciPy 1.18.1 odds_ratio(kind=sample) |
| `reference_oracle/contingency_2x2.pearson_chi2` | python | 15.0 | agree | SciPy 1.18.1 chi2_contingency |
| `reference_oracle/contingency_2x2.pearson_chi2` | r | 15.0 | agree | R 4.3.3 chisq.test |
| `reference_oracle/contingency_2x2.pearson_p` | python | 14.2 | agree | SciPy 1.18.1 chi2_contingency |
| `reference_oracle/contingency_2x2.pearson_p` | r | 14.1 | agree | R 4.3.3 chisq.test |
| `reference_oracle/distributions.beta_2_3_cdf_0.4` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `reference_oracle/distributions.beta_2_3_cdf_0.4` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `reference_oracle/distributions.beta_2_3_cdf_0.4` | r | 15.0 | agree | R 4.3.3 stats |
| `reference_oracle/distributions.beta_2_3_pdf_0.4` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `reference_oracle/distributions.beta_2_3_pdf_0.4` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `reference_oracle/distributions.beta_2_3_pdf_0.4` | r | 15.0 | agree | R 4.3.3 stats |
| `reference_oracle/distributions.binom_10_0.3_cdf_3` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `reference_oracle/distributions.binom_10_0.3_cdf_3` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `reference_oracle/distributions.binom_10_0.3_cdf_3` | r | 15.0 | agree | R 4.3.3 stats |
| `reference_oracle/distributions.binom_10_0.3_pmf_3` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `reference_oracle/distributions.binom_10_0.3_pmf_3` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `reference_oracle/distributions.binom_10_0.3_pmf_3` | r | 15.0 | agree | R 4.3.3 stats |
| `reference_oracle/distributions.chi2_10_q_0.95` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `reference_oracle/distributions.chi2_10_q_0.95` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `reference_oracle/distributions.chi2_10_q_0.95` | r | 14.6 | agree | R 4.3.3 stats |
| `reference_oracle/distributions.chi2_1_q_0.95` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `reference_oracle/distributions.chi2_1_q_0.95` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `reference_oracle/distributions.chi2_1_q_0.95` | r | 14.9 | agree | R 4.3.3 stats |
| `reference_oracle/distributions.chi2_2_cdf_4` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `reference_oracle/distributions.chi2_2_cdf_4` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `reference_oracle/distributions.chi2_2_cdf_4` | r | 15.0 | agree | R 4.3.3 stats |
| `reference_oracle/distributions.chi2_2_q_0.95` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `reference_oracle/distributions.chi2_2_q_0.95` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `reference_oracle/distributions.chi2_2_q_0.95` | r | 15.0 | agree | R 4.3.3 stats |
| `reference_oracle/distributions.f_2_2_cdf_3` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `reference_oracle/distributions.f_2_2_cdf_3` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `reference_oracle/distributions.f_2_2_cdf_3` | r | 15.0 | agree | R 4.3.3 stats |
| `reference_oracle/distributions.f_2_2_q_0.95` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `reference_oracle/distributions.f_2_2_q_0.95` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `reference_oracle/distributions.f_2_2_q_0.95` | r | 15.0 | agree | R 4.3.3 stats |
| `reference_oracle/distributions.f_4_12_cdf_3.2591667269012454` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `reference_oracle/distributions.f_4_12_cdf_3.2591667269012454` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `reference_oracle/distributions.f_4_12_cdf_3.2591667269012454` | r | 15.0 | agree | R 4.3.3 stats |
| `reference_oracle/distributions.f_4_12_q_0.95` | python | 14.9 | agree | SciPy 1.18.1 scipy.stats |
| `reference_oracle/distributions.f_4_12_q_0.95` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `reference_oracle/distributions.f_4_12_q_0.95` | r | 14.9 | agree | R 4.3.3 stats |
| `reference_oracle/distributions.hyper_20_7_5_cdf_2` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `reference_oracle/distributions.hyper_20_7_5_cdf_2` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `reference_oracle/distributions.hyper_20_7_5_cdf_2` | r | 15.0 | agree | R 4.3.3 stats |
| `reference_oracle/distributions.hyper_20_7_5_pmf_2` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `reference_oracle/distributions.hyper_20_7_5_pmf_2` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `reference_oracle/distributions.hyper_20_7_5_pmf_2` | r | 14.9 | agree | R 4.3.3 stats |
| `reference_oracle/distributions.logistic_2_3_cdf_5` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `reference_oracle/distributions.logistic_2_3_cdf_5` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `reference_oracle/distributions.logistic_2_3_cdf_5` | r | 15.0 | agree | R 4.3.3 stats |
| `reference_oracle/distributions.lognormal_1_0.5_cdf_3` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `reference_oracle/distributions.lognormal_1_0.5_cdf_3` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `reference_oracle/distributions.lognormal_1_0.5_cdf_3` | r | 15.0 | agree | R 4.3.3 stats |
| `reference_oracle/distributions.lognormal_1_0.5_q_0.5` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `reference_oracle/distributions.lognormal_1_0.5_q_0.5` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `reference_oracle/distributions.lognormal_1_0.5_q_0.5` | r | 14.7 | agree | R 4.3.3 stats |
| `reference_oracle/distributions.normal_0_1_cdf_-6` | python | 14.2 | agree | SciPy 1.18.1 scipy.stats |
| `reference_oracle/distributions.normal_0_1_cdf_-6` | python:mpmath | 14.5 | agree | mpmath 50 digits |
| `reference_oracle/distributions.normal_0_1_cdf_-6` | r | 14.5 | agree | R 4.3.3 stats |
| `reference_oracle/distributions.normal_0_1_cdf_1.96` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `reference_oracle/distributions.normal_0_1_cdf_1.96` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `reference_oracle/distributions.normal_0_1_cdf_1.96` | r | 15.0 | agree | R 4.3.3 stats |
| `reference_oracle/distributions.normal_0_1_pdf_0` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `reference_oracle/distributions.normal_0_1_pdf_0` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `reference_oracle/distributions.normal_0_1_pdf_0` | r | 15.0 | agree | R 4.3.3 stats |
| `reference_oracle/distributions.normal_0_1_pdf_1.96` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `reference_oracle/distributions.normal_0_1_pdf_1.96` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `reference_oracle/distributions.normal_0_1_pdf_1.96` | r | 15.0 | agree | R 4.3.3 stats |
| `reference_oracle/distributions.normal_0_1_q_0.975` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `reference_oracle/distributions.normal_0_1_q_0.975` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `reference_oracle/distributions.normal_0_1_q_0.975` | r | 14.7 | agree | R 4.3.3 stats |
| `reference_oracle/distributions.normal_0_1_q_1e-12` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `reference_oracle/distributions.normal_0_1_q_1e-12` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `reference_oracle/distributions.normal_0_1_q_1e-12` | r | 15.0 | agree | R 4.3.3 stats |
| `reference_oracle/distributions.normal_100_15_cdf_130` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `reference_oracle/distributions.normal_100_15_cdf_130` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `reference_oracle/distributions.normal_100_15_cdf_130` | r | 15.0 | agree | R 4.3.3 stats |
| `reference_oracle/distributions.normal_100_15_q_0.975` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `reference_oracle/distributions.normal_100_15_q_0.975` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `reference_oracle/distributions.normal_100_15_q_0.975` | r | 14.9 | agree | R 4.3.3 stats |
| `reference_oracle/distributions.pois_4.5_cdf_4` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `reference_oracle/distributions.pois_4.5_cdf_4` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `reference_oracle/distributions.pois_4.5_cdf_4` | r | 15.0 | agree | R 4.3.3 stats |
| `reference_oracle/distributions.pois_4.5_pmf_4` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `reference_oracle/distributions.pois_4.5_pmf_4` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `reference_oracle/distributions.pois_4.5_pmf_4` | r | 14.7 | agree | R 4.3.3 stats |
| `reference_oracle/distributions.t_10_cdf_2.228138851986274` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `reference_oracle/distributions.t_10_cdf_2.228138851986274` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `reference_oracle/distributions.t_10_cdf_2.228138851986274` | r | 15.0 | agree | R 4.3.3 stats |
| `reference_oracle/distributions.t_10_pdf_1.5` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `reference_oracle/distributions.t_10_pdf_1.5` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `reference_oracle/distributions.t_10_pdf_1.5` | r | 14.8 | agree | R 4.3.3 stats |
| `reference_oracle/distributions.t_10_q_0.975` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `reference_oracle/distributions.t_10_q_0.975` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `reference_oracle/distributions.t_10_q_0.975` | r | 14.7 | agree | R 4.3.3 stats |
| `reference_oracle/distributions.t_1_cdf_1` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `reference_oracle/distributions.t_1_cdf_1` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `reference_oracle/distributions.t_1_cdf_1` | r | 15.0 | agree | R 4.3.3 stats |
| `reference_oracle/distributions.t_1_pdf_2` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `reference_oracle/distributions.t_1_pdf_2` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `reference_oracle/distributions.t_1_pdf_2` | r | 15.0 | agree | R 4.3.3 stats |
| `reference_oracle/distributions.t_1_q_1e-12` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `reference_oracle/distributions.t_1_q_1e-12` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `reference_oracle/distributions.t_1_q_1e-12` | r | 15.0 | agree | R 4.3.3 stats |
| `reference_oracle/distributions.t_2_cdf_2` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `reference_oracle/distributions.t_2_cdf_2` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `reference_oracle/distributions.t_2_cdf_2` | r | 15.0 | agree | R 4.3.3 stats |
| `reference_oracle/distributions.t_2_q_0.975` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `reference_oracle/distributions.t_2_q_0.975` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `reference_oracle/distributions.t_2_q_0.975` | r | 15.0 | agree | R 4.3.3 stats |
| `reference_oracle/distributions.weibull_2_10_cdf_5` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `reference_oracle/distributions.weibull_2_10_cdf_5` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `reference_oracle/distributions.weibull_2_10_cdf_5` | r | 15.0 | agree | R 4.3.3 stats |
| `reference_oracle/distributions.weibull_2_10_q_0.5` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `reference_oracle/distributions.weibull_2_10_q_0.5` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `reference_oracle/distributions.weibull_2_10_q_0.5` | r | 15.0 | agree | R 4.3.3 stats |
| `reference_oracle/glm_logistic.aic` | python | 15.0 | agree | statsmodels 0.15.0 GLM Binomial logit (IRLS) |
| `reference_oracle/glm_logistic.aic` | r | 14.6 | agree | R 4.3.3 glm binomial logit |
| `reference_oracle/glm_logistic.beta0` | python | 15.0 | agree | statsmodels 0.15.0 GLM Binomial logit (IRLS) |
| `reference_oracle/glm_logistic.beta0` | r | 15.0 | agree | R 4.3.3 glm binomial logit |
| `reference_oracle/glm_logistic.beta1` | python | 15.0 | agree | statsmodels 0.15.0 GLM Binomial logit (IRLS) |
| `reference_oracle/glm_logistic.beta1` | r | 14.6 | agree | R 4.3.3 glm binomial logit |
| `reference_oracle/glm_logistic.deviance` | python | 15.0 | agree | statsmodels 0.15.0 GLM Binomial logit (IRLS) |
| `reference_oracle/glm_logistic.deviance` | r | 14.5 | agree | R 4.3.3 glm binomial logit |
| `reference_oracle/glm_logistic.loglik` | python | 15.0 | agree | statsmodels 0.15.0 GLM Binomial logit (IRLS) |
| `reference_oracle/glm_logistic.loglik` | r | 15.0 | agree | R 4.3.3 glm binomial logit |
| `reference_oracle/glm_logistic.se0` | python | 9.3 | agree | statsmodels 0.15.0 GLM Binomial logit (IRLS) |
| `reference_oracle/glm_logistic.se0` | r | 9.3 | agree | R 4.3.3 glm binomial logit |
| `reference_oracle/glm_logistic.se1` | python | 8.8 | agree | statsmodels 0.15.0 GLM Binomial logit (IRLS) |
| `reference_oracle/glm_logistic.se1` | r | 8.8 | agree | R 4.3.3 glm binomial logit |
| `reference_oracle/glm_poisson.aic` | python | 15.0 | agree | statsmodels 0.15.0 GLM Poisson log (IRLS) |
| `reference_oracle/glm_poisson.aic` | r | 15.0 | agree | R 4.3.3 glm poisson log |
| `reference_oracle/glm_poisson.beta0` | python | 14.9 | agree | statsmodels 0.15.0 GLM Poisson log (IRLS) |
| `reference_oracle/glm_poisson.beta0` | r | 14.7 | agree | R 4.3.3 glm poisson log |
| `reference_oracle/glm_poisson.beta1` | python | 15.0 | agree | statsmodels 0.15.0 GLM Poisson log (IRLS) |
| `reference_oracle/glm_poisson.beta1` | r | 15.0 | agree | R 4.3.3 glm poisson log |
| `reference_oracle/glm_poisson.deviance` | python | 14.6 | agree | statsmodels 0.15.0 GLM Poisson log (IRLS) |
| `reference_oracle/glm_poisson.deviance` | r | 14.2 | agree | R 4.3.3 glm poisson log |
| `reference_oracle/glm_poisson.loglik` | python | 15.0 | agree | statsmodels 0.15.0 GLM Poisson log (IRLS) |
| `reference_oracle/glm_poisson.loglik` | r | 14.9 | agree | R 4.3.3 glm poisson log |
| `reference_oracle/glm_poisson.se0` | python | 14.4 | agree | statsmodels 0.15.0 GLM Poisson log (IRLS) |
| `reference_oracle/glm_poisson.se0` | r | 15.0 | agree | R 4.3.3 glm poisson log |
| `reference_oracle/glm_poisson.se1` | python | 14.5 | agree | statsmodels 0.15.0 GLM Poisson log (IRLS) |
| `reference_oracle/glm_poisson.se1` | r | 15.0 | agree | R 4.3.3 glm poisson log |
| `reference_oracle/goodness_of_fit.chi2` | python | 15.0 | agree | SciPy 1.18.1 chisquare |
| `reference_oracle/goodness_of_fit.chi2` | r | 15.0 | agree | R 4.3.3 chisq.test |
| `reference_oracle/goodness_of_fit.df` | python | 15.0 | agree | categories - 1 |
| `reference_oracle/goodness_of_fit.p` | python | 15.0 | agree | SciPy 1.18.1 chisquare |
| `reference_oracle/goodness_of_fit.p` | r | 15.0 | agree | R 4.3.3 chisq.test |
| `reference_oracle/hald_best_subsets.full_r2` | python | 15.0 | agree | mpmath 50 digits least squares |
| `reference_oracle/hald_best_subsets.full_r2` | r | 15.0 | agree | R 4.3.3 lm |
| `reference_oracle/hald_best_subsets.full_rss` | python | 15.0 | agree | mpmath 50 digits least squares |
| `reference_oracle/hald_best_subsets.full_rss` | r | 14.9 | agree | R 4.3.3 lm |
| `reference_oracle/hald_best_subsets.x1_x2_adj_r2` | python | 15.0 | agree | mpmath 50 digits least squares |
| `reference_oracle/hald_best_subsets.x1_x2_adj_r2` | r | 15.0 | agree | R 4.3.3 lm |
| `reference_oracle/hald_best_subsets.x1_x2_cp` | python | 15.0 | agree | mpmath 50 digits least squares |
| `reference_oracle/hald_best_subsets.x1_x2_cp` | r | 14.9 | agree | R 4.3.3 lm |
| `reference_oracle/hald_best_subsets.x1_x2_r2` | python | 15.0 | agree | mpmath 50 digits least squares |
| `reference_oracle/hald_best_subsets.x1_x2_r2` | r | 15.0 | agree | R 4.3.3 lm |
| `reference_oracle/hald_best_subsets.x1_x2_rss` | python | 15.0 | agree | mpmath 50 digits least squares |
| `reference_oracle/hald_best_subsets.x1_x2_rss` | r | 14.8 | agree | R 4.3.3 lm |
| `reference_oracle/item_analysis.cronbach_alpha` | python | 15.0 | agree | NumPy covariance-matrix form |
| `reference_oracle/item_analysis.cronbach_alpha` | r | 15.0 | agree | psych 2.4.1 |
| `reference_oracle/manova.hotelling_lawley` | python | 12.2 | agree | statsmodels 0.15.0 MANOVA |
| `reference_oracle/manova.hotelling_lawley` | r | 15.0 | agree | R 4.3.3 summary.manova |
| `reference_oracle/manova.pillai` | python | 13.5 | agree | statsmodels 0.15.0 MANOVA |
| `reference_oracle/manova.pillai` | r | 14.8 | agree | R 4.3.3 summary.manova |
| `reference_oracle/manova.roy` | python | 12.1 | agree | statsmodels 0.15.0 MANOVA |
| `reference_oracle/manova.roy` | r | 15.0 | agree | R 4.3.3 summary.manova |
| `reference_oracle/manova.wilks` | python | 12.0 | agree | statsmodels 0.15.0 MANOVA |
| `reference_oracle/manova.wilks` | r | 14.8 | agree | R 4.3.3 summary.manova |
| `reference_oracle/multivariate.partial_xy_given_z` | python | 15.0 | agree | NumPy: from the inverse correlation matrix |
| `reference_oracle/multivariate.partial_xy_given_z` | r | 14.7 | agree | R 4.3.3 solve(cor) |
| `reference_oracle/multivariate.pca_cor_eig[0]` | python | 15.0 | agree | NumPy 2.5.3 eigvalsh (LAPACK) |
| `reference_oracle/multivariate.pca_cor_eig[0]` | r | 14.8 | agree | R 4.3.3 prcomp (SVD) |
| `reference_oracle/multivariate.pca_cor_eig[1]` | python | 15.0 | agree | NumPy 2.5.3 eigvalsh (LAPACK) |
| `reference_oracle/multivariate.pca_cor_eig[1]` | r | 14.8 | agree | R 4.3.3 prcomp (SVD) |
| `reference_oracle/multivariate.pca_cor_eig[2]` | python | 12.2 | agree | NumPy 2.5.3 eigvalsh (LAPACK) |
| `reference_oracle/multivariate.pca_cor_eig[2]` | r | 12.9 | agree | R 4.3.3 prcomp (SVD) |
| `reference_oracle/multivariate.pca_cov_eig[0]` | python | 15.0 | agree | NumPy 2.5.3 eigvalsh (LAPACK) |
| `reference_oracle/multivariate.pca_cov_eig[0]` | r | 15.0 | agree | R 4.3.3 prcomp (SVD) |
| `reference_oracle/multivariate.pca_cov_eig[1]` | python | 14.8 | agree | NumPy 2.5.3 eigvalsh (LAPACK) |
| `reference_oracle/multivariate.pca_cov_eig[1]` | r | 14.3 | agree | R 4.3.3 prcomp (SVD) |
| `reference_oracle/multivariate.pca_cov_eig[2]` | python | 12.1 | agree | NumPy 2.5.3 eigvalsh (LAPACK) |
| `reference_oracle/multivariate.pca_cov_eig[2]` | r | 13.6 | agree | R 4.3.3 prcomp (SVD) |
| `reference_oracle/multivariate.r_xy` | python | 15.0 | agree | SciPy 1.18.1 pearsonr |
| `reference_oracle/multivariate.r_xy` | r | 15.0 | agree | R 4.3.3 cor |
| `reference_oracle/multivariate.r_xz` | python | 15.0 | agree | SciPy 1.18.1 pearsonr |
| `reference_oracle/multivariate.r_xz` | r | 15.0 | agree | R 4.3.3 cor |
| `reference_oracle/multivariate.r_yz` | python | 15.0 | agree | SciPy 1.18.1 pearsonr |
| `reference_oracle/multivariate.r_yz` | r | 15.0 | agree | R 4.3.3 cor |
| `reference_oracle/nist_longley.adj_r2` | python | 15.0 | agree | mpmath 50 digits Householder QR (qr_solve) |
| `reference_oracle/nist_longley.adj_r2` | r | 15.0 | agree | R 4.3.3 lm (QR) |
| `reference_oracle/nist_longley.beta[0]` | python | 15.0 | agree | mpmath 50 digits Householder QR (qr_solve) |
| `reference_oracle/nist_longley.beta[0]` | r | 15.0 | agree | R 4.3.3 lm (QR) |
| `reference_oracle/nist_longley.beta[1]` | python | 14.7 | agree | mpmath 50 digits Householder QR (qr_solve) |
| `reference_oracle/nist_longley.beta[1]` | r | 13.0 | agree | R 4.3.3 lm (QR) |
| `reference_oracle/nist_longley.beta[2]` | python | 15.0 | agree | mpmath 50 digits Householder QR (qr_solve) |
| `reference_oracle/nist_longley.beta[2]` | r | 14.0 | agree | R 4.3.3 lm (QR) |
| `reference_oracle/nist_longley.beta[3]` | python | 15.0 | agree | mpmath 50 digits Householder QR (qr_solve) |
| `reference_oracle/nist_longley.beta[3]` | r | 14.6 | agree | R 4.3.3 lm (QR) |
| `reference_oracle/nist_longley.beta[4]` | python | 15.0 | agree | mpmath 50 digits Householder QR (qr_solve) |
| `reference_oracle/nist_longley.beta[4]` | r | 14.7 | agree | R 4.3.3 lm (QR) |
| `reference_oracle/nist_longley.beta[5]` | python | 15.0 | agree | mpmath 50 digits Householder QR (qr_solve) |
| `reference_oracle/nist_longley.beta[5]` | r | 13.4 | agree | R 4.3.3 lm (QR) |
| `reference_oracle/nist_longley.beta[6]` | python | 15.0 | agree | mpmath 50 digits Householder QR (qr_solve) |
| `reference_oracle/nist_longley.beta[6]` | r | 15.0 | agree | R 4.3.3 lm (QR) |
| `reference_oracle/nist_longley.df_res` | python | 15.0 | agree | mpmath 50 digits Householder QR (qr_solve) |
| `reference_oracle/nist_longley.df_res` | r | 15.0 | agree | R 4.3.3 lm (QR) |
| `reference_oracle/nist_longley.r2` | python | 15.0 | agree | mpmath 50 digits Householder QR (qr_solve) |
| `reference_oracle/nist_longley.r2` | r | 15.0 | agree | R 4.3.3 lm (QR) |
| `reference_oracle/nist_longley.rmse` | python | 15.0 | agree | mpmath 50 digits Householder QR (qr_solve) |
| `reference_oracle/nist_longley.rmse` | r | 14.2 | agree | R 4.3.3 lm (QR) |
| `reference_oracle/nist_longley.rss` | python | 15.0 | agree | mpmath 50 digits Householder QR (qr_solve) |
| `reference_oracle/nist_longley.rss` | r | 14.0 | agree | R 4.3.3 lm (QR) |
| `reference_oracle/nist_longley.se[0]` | python | 15.0 | agree | mpmath 50 digits Householder QR (qr_solve) |
| `reference_oracle/nist_longley.se[0]` | r | 14.3 | agree | R 4.3.3 lm (QR) |
| `reference_oracle/nist_longley.se[1]` | python | 15.0 | agree | mpmath 50 digits Householder QR (qr_solve) |
| `reference_oracle/nist_longley.se[1]` | r | 14.5 | agree | R 4.3.3 lm (QR) |
| `reference_oracle/nist_longley.se[2]` | python | 15.0 | agree | mpmath 50 digits Householder QR (qr_solve) |
| `reference_oracle/nist_longley.se[2]` | r | 14.3 | agree | R 4.3.3 lm (QR) |
| `reference_oracle/nist_longley.se[3]` | python | 15.0 | agree | mpmath 50 digits Householder QR (qr_solve) |
| `reference_oracle/nist_longley.se[3]` | r | 14.2 | agree | R 4.3.3 lm (QR) |
| `reference_oracle/nist_longley.se[4]` | python | 15.0 | agree | mpmath 50 digits Householder QR (qr_solve) |
| `reference_oracle/nist_longley.se[4]` | r | 14.2 | agree | R 4.3.3 lm (QR) |
| `reference_oracle/nist_longley.se[5]` | python | 15.0 | agree | mpmath 50 digits Householder QR (qr_solve) |
| `reference_oracle/nist_longley.se[5]` | r | 14.0 | agree | R 4.3.3 lm (QR) |
| `reference_oracle/nist_longley.se[6]` | python | 15.0 | agree | mpmath 50 digits Householder QR (qr_solve) |
| `reference_oracle/nist_longley.se[6]` | r | 14.2 | agree | R 4.3.3 lm (QR) |
| `reference_oracle/nist_longley.tss` | python | 15.0 | agree | mpmath 50 digits Householder QR (qr_solve) |
| `reference_oracle/nist_longley.tss` | r | 15.0 | agree | R 4.3.3 lm (QR) |
| `reference_oracle/nist_norris.adj_r2` | python | 15.0 | agree | mpmath 50 digits Householder QR (qr_solve) |
| `reference_oracle/nist_norris.adj_r2` | r | 15.0 | agree | R 4.3.3 lm (QR) |
| `reference_oracle/nist_norris.beta[0]` | python | 14.0 | agree | mpmath 50 digits Householder QR (qr_solve) |
| `reference_oracle/nist_norris.beta[0]` | r | 12.5 | agree | R 4.3.3 lm (QR) |
| `reference_oracle/nist_norris.beta[1]` | python | 15.0 | agree | mpmath 50 digits Householder QR (qr_solve) |
| `reference_oracle/nist_norris.beta[1]` | r | 14.4 | agree | R 4.3.3 lm (QR) |
| `reference_oracle/nist_norris.df_res` | python | 15.0 | agree | mpmath 50 digits Householder QR (qr_solve) |
| `reference_oracle/nist_norris.df_res` | r | 15.0 | agree | R 4.3.3 lm (QR) |
| `reference_oracle/nist_norris.r2` | python | 15.0 | agree | mpmath 50 digits Householder QR (qr_solve) |
| `reference_oracle/nist_norris.r2` | r | 15.0 | agree | R 4.3.3 lm (QR) |
| `reference_oracle/nist_norris.rmse` | python | 14.0 | agree | mpmath 50 digits Householder QR (qr_solve) |
| `reference_oracle/nist_norris.rmse` | r | 14.1 | agree | R 4.3.3 lm (QR) |
| `reference_oracle/nist_norris.rss` | python | 13.7 | agree | mpmath 50 digits Householder QR (qr_solve) |
| `reference_oracle/nist_norris.rss` | r | 13.8 | agree | R 4.3.3 lm (QR) |
| `reference_oracle/nist_norris.se[0]` | python | 14.0 | agree | mpmath 50 digits Householder QR (qr_solve) |
| `reference_oracle/nist_norris.se[0]` | r | 14.2 | agree | R 4.3.3 lm (QR) |
| `reference_oracle/nist_norris.se[1]` | python | 14.0 | agree | mpmath 50 digits Householder QR (qr_solve) |
| `reference_oracle/nist_norris.se[1]` | r | 14.1 | agree | R 4.3.3 lm (QR) |
| `reference_oracle/nist_norris.tss` | python | 15.0 | agree | mpmath 50 digits Householder QR (qr_solve) |
| `reference_oracle/nist_norris.tss` | r | 15.0 | agree | R 4.3.3 lm (QR) |
| `reference_oracle/nist_wampler1.beta[0]` | python | 9.7 | agree | statsmodels 0.15.0 OLS (pinv) |
| `reference_oracle/nist_wampler1.beta[0]` | r | 10.0 | agree | R 4.3.3 lm (QR) |
| `reference_oracle/nist_wampler1.beta[1]` | python | 9.9 | agree | statsmodels 0.15.0 OLS (pinv) |
| `reference_oracle/nist_wampler1.beta[1]` | r | 9.8 | agree | R 4.3.3 lm (QR) |
| `reference_oracle/nist_wampler1.beta[2]` | python | 10.7 | agree | statsmodels 0.15.0 OLS (pinv) |
| `reference_oracle/nist_wampler1.beta[2]` | r | 10.2 | agree | R 4.3.3 lm (QR) |
| `reference_oracle/nist_wampler1.beta[3]` | python | 11.3 | agree | statsmodels 0.15.0 OLS (pinv) |
| `reference_oracle/nist_wampler1.beta[3]` | r | 11.1 | agree | R 4.3.3 lm (QR) |
| `reference_oracle/nist_wampler1.beta[4]` | python | 12.7 | agree | statsmodels 0.15.0 OLS (pinv) |
| `reference_oracle/nist_wampler1.beta[4]` | r | 12.4 | agree | R 4.3.3 lm (QR) |
| `reference_oracle/nist_wampler1.beta[5]` | python | 14.7 | agree | statsmodels 0.15.0 OLS (pinv) |
| `reference_oracle/nist_wampler1.beta[5]` | r | 14.0 | agree | R 4.3.3 lm (QR) |
| `reference_oracle/nist_wampler1.r2` | python | 15.0 | agree | statsmodels 0.15.0 OLS (pinv) |
| `reference_oracle/nist_wampler1.rss` | python | 15.0 | agree | statsmodels 0.15.0 OLS (pinv) |
| `reference_oracle/nist_wampler1.rss` | r | 15.0 | agree | R 4.3.3 lm (QR) |
| `reference_oracle/numacc.mean` | python | 15.0 | agree | mpmath 50 digits on the decimal data |
| `reference_oracle/numacc.n` | python | 15.0 | agree | count |
| `reference_oracle/numacc.sd` | python | 15.0 | agree | mpmath 50 digits on the decimal data |
| `reference_oracle/one_sample.ci_high` | python | 15.0 | agree | SciPy 1.18.1 ttest_1samp |
| `reference_oracle/one_sample.ci_high` | r | 14.9 | agree | R 4.3.3 t.test |
| `reference_oracle/one_sample.ci_low` | python | 15.0 | agree | SciPy 1.18.1 ttest_1samp |
| `reference_oracle/one_sample.ci_low` | r | 14.9 | agree | R 4.3.3 t.test |
| `reference_oracle/one_sample.df` | python | 15.0 | agree | SciPy 1.18.1 ttest_1samp |
| `reference_oracle/one_sample.df` | r | 15.0 | agree | R 4.3.3 t.test |
| `reference_oracle/one_sample.mean` | python | 15.0 | agree | SciPy 1.18.1 ttest_1samp |
| `reference_oracle/one_sample.mean` | r | 15.0 | agree | R 4.3.3 t.test |
| `reference_oracle/one_sample.n` | python | 15.0 | agree | SciPy 1.18.1 ttest_1samp |
| `reference_oracle/one_sample.n` | r | 15.0 | agree | R 4.3.3 t.test |
| `reference_oracle/one_sample.p_two_sided` | python | 14.4 | agree | SciPy 1.18.1 ttest_1samp |
| `reference_oracle/one_sample.p_two_sided` | r | 14.3 | agree | R 4.3.3 t.test |
| `reference_oracle/one_sample.sd` | python | 15.0 | agree | SciPy 1.18.1 ttest_1samp |
| `reference_oracle/one_sample.sd` | r | 15.0 | agree | R 4.3.3 t.test |
| `reference_oracle/one_sample.se` | python | 15.0 | agree | SciPy 1.18.1 ttest_1samp |
| `reference_oracle/one_sample.se` | r | 14.6 | agree | R 4.3.3 t.test |
| `reference_oracle/one_sample.t` | python | 15.0 | agree | SciPy 1.18.1 ttest_1samp |
| `reference_oracle/one_sample.t` | r | 15.0 | agree | R 4.3.3 t.test |
| `reference_oracle/oneway_anova.F` | python | 15.0 | agree | statsmodels 0.15.0 anova_lm; SciPy kruskal |
| `reference_oracle/oneway_anova.F` | r | 15.0 | agree | R 4.3.3 anova(lm), kruskal.test |
| `reference_oracle/oneway_anova.df_between` | python | 15.0 | agree | statsmodels 0.15.0 anova_lm; SciPy kruskal |
| `reference_oracle/oneway_anova.df_between` | r | 15.0 | agree | R 4.3.3 anova(lm), kruskal.test |
| `reference_oracle/oneway_anova.df_within` | python | 15.0 | agree | statsmodels 0.15.0 anova_lm; SciPy kruskal |
| `reference_oracle/oneway_anova.df_within` | r | 15.0 | agree | R 4.3.3 anova(lm), kruskal.test |
| `reference_oracle/oneway_anova.eta_sq` | python | 15.0 | agree | statsmodels 0.15.0 anova_lm; SciPy kruskal |
| `reference_oracle/oneway_anova.eta_sq` | r | 15.0 | agree | R 4.3.3 anova(lm), kruskal.test |
| `reference_oracle/oneway_anova.kw_H` | python | 15.0 | agree | statsmodels 0.15.0 anova_lm; SciPy kruskal |
| `reference_oracle/oneway_anova.kw_H` | r | 15.0 | agree | R 4.3.3 anova(lm), kruskal.test |
| `reference_oracle/oneway_anova.kw_p` | python | 14.8 | agree | statsmodels 0.15.0 anova_lm; SciPy kruskal |
| `reference_oracle/oneway_anova.kw_p` | r | 14.3 | agree | R 4.3.3 anova(lm), kruskal.test |
| `reference_oracle/oneway_anova.ms_between` | python | 15.0 | agree | statsmodels 0.15.0 anova_lm; SciPy kruskal |
| `reference_oracle/oneway_anova.ms_between` | r | 14.7 | agree | R 4.3.3 anova(lm), kruskal.test |
| `reference_oracle/oneway_anova.ms_within` | python | 15.0 | agree | statsmodels 0.15.0 anova_lm; SciPy kruskal |
| `reference_oracle/oneway_anova.ms_within` | r | 14.8 | agree | R 4.3.3 anova(lm), kruskal.test |
| `reference_oracle/oneway_anova.omega_sq` | python | 15.0 | agree | statsmodels 0.15.0 anova_lm; SciPy kruskal |
| `reference_oracle/oneway_anova.omega_sq` | r | 15.0 | agree | R 4.3.3 anova(lm), kruskal.test |
| `reference_oracle/oneway_anova.p` | python | 14.4 | agree | statsmodels 0.15.0 anova_lm; SciPy kruskal |
| `reference_oracle/oneway_anova.p` | r | 14.4 | agree | R 4.3.3 anova(lm), kruskal.test |
| `reference_oracle/oneway_anova.ss_between` | python | 15.0 | agree | statsmodels 0.15.0 anova_lm; SciPy kruskal |
| `reference_oracle/oneway_anova.ss_between` | r | 15.0 | agree | R 4.3.3 anova(lm), kruskal.test |
| `reference_oracle/oneway_anova.ss_within` | python | 15.0 | agree | statsmodels 0.15.0 anova_lm; SciPy kruskal |
| `reference_oracle/oneway_anova.ss_within` | r | 15.0 | agree | R 4.3.3 anova(lm), kruskal.test |
| `reference_oracle/paired.ci_high` | python | 15.0 | agree | SciPy 1.18.1 ttest_rel |
| `reference_oracle/paired.ci_high` | r | 15.0 | agree | R 4.3.3 t.test(paired = TRUE) |
| `reference_oracle/paired.ci_low` | python | 14.8 | agree | SciPy 1.18.1 ttest_rel |
| `reference_oracle/paired.ci_low` | r | 15.0 | agree | R 4.3.3 t.test(paired = TRUE) |
| `reference_oracle/paired.df` | python | 15.0 | agree | SciPy 1.18.1 ttest_rel |
| `reference_oracle/paired.df` | r | 15.0 | agree | R 4.3.3 t.test(paired = TRUE) |
| `reference_oracle/paired.mean_diff` | python | 15.0 | agree | SciPy 1.18.1 ttest_rel |
| `reference_oracle/paired.mean_diff` | r | 15.0 | agree | R 4.3.3 t.test(paired = TRUE) |
| `reference_oracle/paired.n` | python | 15.0 | agree | SciPy 1.18.1 ttest_rel |
| `reference_oracle/paired.n` | r | 15.0 | agree | R 4.3.3 t.test(paired = TRUE) |
| `reference_oracle/paired.p_two_sided` | python | 13.6 | agree | SciPy 1.18.1 ttest_rel |
| `reference_oracle/paired.p_two_sided` | r | 13.6 | agree | R 4.3.3 t.test(paired = TRUE) |
| `reference_oracle/paired.sd_diff` | python | 15.0 | agree | SciPy 1.18.1 ttest_rel |
| `reference_oracle/paired.sd_diff` | r | 14.6 | agree | R 4.3.3 t.test(paired = TRUE) |
| `reference_oracle/paired.se_diff` | python | 15.0 | agree | SciPy 1.18.1 ttest_rel |
| `reference_oracle/paired.se_diff` | r | 15.0 | agree | R 4.3.3 t.test(paired = TRUE) |
| `reference_oracle/paired.t` | python | 15.0 | agree | SciPy 1.18.1 ttest_rel |
| `reference_oracle/paired.t` | r | 15.0 | agree | R 4.3.3 t.test(paired = TRUE) |
| `reference_oracle/phase2_adversarial.n2_df` | python | 15.0 | agree | SciPy 1.18.1 ttest_1samp |
| `reference_oracle/phase2_adversarial.n2_p` | python | 15.0 | agree | SciPy 1.18.1 ttest_1samp |
| `reference_oracle/phase2_adversarial.n2_p` | r | 15.0 | agree | R 4.3.3 t.test |
| `reference_oracle/phase2_adversarial.n2_t` | python | 15.0 | agree | SciPy 1.18.1 ttest_1samp |
| `reference_oracle/phase2_adversarial.n2_t` | r | 15.0 | agree | R 4.3.3 t.test |
| `reference_oracle/phase2_adversarial.scale_1e100_mean` | python | 15.0 | agree | mpmath 50 digits |
| `reference_oracle/phase2_adversarial.scale_1e100_sd` | python | 15.0 | agree | mpmath 50 digits |
| `reference_oracle/phase2_adversarial.scale_1e_100_mean` | python | 15.0 | agree | mpmath 50 digits |
| `reference_oracle/phase2_adversarial.scale_1e_100_sd` | python | 15.0 | agree | mpmath 50 digits |
| `reference_oracle/phase2_bayesian.bf10_onesample` | python | 10.6 | agree | SciPy 1.18.1 quad over g |
| `reference_oracle/phase2_bayesian.bf10_onesample` | r | 10.6 | agree | R 4.3.3 integrate over g |
| `reference_oracle/phase2_bayesian.log_bf10_onesample` | python | 10.7 | agree | SciPy 1.18.1 quad over g |
| `reference_oracle/phase2_bayesian.log_bf10_onesample` | r | 10.7 | agree | R 4.3.3 integrate over g |
| `reference_oracle/phase2_bayesian.mean_jeffreys_ci_hi` | python | 15.0 | agree | SciPy 1.18.1 t posterior |
| `reference_oracle/phase2_bayesian.mean_jeffreys_ci_hi` | r | 14.9 | agree | R 4.3.3 qt |
| `reference_oracle/phase2_bayesian.mean_jeffreys_ci_lo` | python | 15.0 | agree | SciPy 1.18.1 t posterior |
| `reference_oracle/phase2_bayesian.mean_jeffreys_ci_lo` | r | 14.9 | agree | R 4.3.3 qt |
| `reference_oracle/phase2_bayesian.mean_jeffreys_mean` | python | 15.0 | agree | SciPy 1.18.1 t posterior |
| `reference_oracle/phase2_bayesian.prop_flat_ci_hi` | python | 15.0 | agree | SciPy 1.18.1 beta.ppf |
| `reference_oracle/phase2_bayesian.prop_flat_ci_hi` | r | 15.0 | agree | R 4.3.3 qbeta |
| `reference_oracle/phase2_bayesian.prop_flat_ci_lo` | python | 15.0 | agree | SciPy 1.18.1 beta.ppf |
| `reference_oracle/phase2_bayesian.prop_flat_ci_lo` | r | 15.0 | agree | R 4.3.3 qbeta |
| `reference_oracle/phase2_bayesian.prop_flat_mean` | python | 15.0 | agree | SciPy 1.18.1 beta |
| `reference_oracle/phase2_bayesian.prop_flat_sd` | python | 15.0 | agree | SciPy 1.18.1 beta |
| `reference_oracle/phase2_bayesian.prop_jeffreys_mean` | python | 15.0 | agree | SciPy 1.18.1 beta |
| `reference_oracle/phase2_bayesian.rate_jeffreys_mean` | python | 15.0 | agree | SciPy 1.18.1 gamma |
| `reference_oracle/phase2_bayesian.rate_jeffreys_sd` | python | 15.0 | agree | SciPy 1.18.1 gamma |
| `reference_oracle/phase2_distributions.gamma_2_3_cdf_6` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `reference_oracle/phase2_distributions.gamma_2_3_cdf_6` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `reference_oracle/phase2_distributions.gamma_2_3_cdf_6` | r | 15.0 | agree | R 4.3.3 stats |
| `reference_oracle/phase2_distributions.ncchi2_4_5_cdf_10` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `reference_oracle/phase2_distributions.ncchi2_4_5_cdf_10` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `reference_oracle/phase2_distributions.ncchi2_4_5_cdf_10` | r | 15.0 | agree | R 4.3.3 stats |
| `reference_oracle/phase2_distributions.ncf_3_12_6_cdf_3` | python | 14.8 | agree | SciPy 1.18.1 scipy.stats |
| `reference_oracle/phase2_distributions.ncf_3_12_6_cdf_3` | python:mpmath | 14.9 | agree | mpmath 50 digits |
| `reference_oracle/phase2_distributions.ncf_3_12_6_cdf_3` | r | 9.8 | agree | R 4.3.3 stats |
| `reference_oracle/phase2_distributions.nct_10_0_cdf_2` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `reference_oracle/phase2_distributions.nct_10_0_cdf_2` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `reference_oracle/phase2_distributions.nct_10_0_cdf_2` | r | 15.0 | agree | R 4.3.3 stats |
| `reference_oracle/phase2_distributions.nct_10_1.5_cdf_0` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `reference_oracle/phase2_distributions.nct_10_1.5_cdf_0` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `reference_oracle/phase2_distributions.nct_10_1.5_cdf_0` | r | 15.0 | agree | R 4.3.3 stats |
| `reference_oracle/phase2_distributions.nct_10_1.5_cdf_2` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `reference_oracle/phase2_distributions.nct_10_1.5_cdf_2` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `reference_oracle/phase2_distributions.nct_10_1.5_cdf_2` | r | 12.6 | agree | R 4.3.3 stats |
| `reference_oracle/phase2_distributions.q_2_10_cdf_3` | python | 14.6 | agree | SciPy 1.18.1 scipy.stats |
| `reference_oracle/phase2_distributions.q_2_10_cdf_3` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `reference_oracle/phase2_distributions.q_2_10_cdf_3` | r | 10.4 | agree | R 4.3.3 stats |
| `reference_oracle/phase2_distributions.q_2_10_q_0.95` | python | 14.0 | agree | SciPy 1.18.1 scipy.stats |
| `reference_oracle/phase2_distributions.q_2_10_q_0.95` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `reference_oracle/phase2_distributions.q_2_10_q_0.95` | r | 8.7 | agree | R 4.3.3 stats qtukey (secant search) |
| `reference_oracle/phase2_distributions.q_4_12_cdf_4.19866` | python | 14.4 | agree | SciPy 1.18.1 scipy.stats |
| `reference_oracle/phase2_distributions.q_4_12_cdf_4.19866` | python:mpmath | 14.8 | agree | mpmath 50 digits |
| `reference_oracle/phase2_distributions.q_4_12_cdf_4.19866` | r | 13.4 | agree | R 4.3.3 stats |
| `reference_oracle/phase2_distributions.triangular_0_10_4_cdf_4` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `reference_oracle/phase2_distributions.triangular_0_10_4_cdf_4` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `reference_oracle/phase2_distributions.uniform_2_10_cdf_5` | python | 15.0 | agree | SciPy 1.18.1 scipy.stats |
| `reference_oracle/phase2_distributions.uniform_2_10_cdf_5` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `reference_oracle/phase2_distributions.uniform_2_10_cdf_5` | r | 15.0 | agree | R 4.3.3 stats |
| `reference_oracle/phase2_mixed.oneway_icc` | python | 9.2 | agree | statsmodels 0.15.0 MixedLM REML |
| `reference_oracle/phase2_mixed.oneway_icc` | r | 8.2 | agree | lme4 1.1.35.1 lmer REML |
| `reference_oracle/phase2_mixed.oneway_intercept` | python | 15.0 | agree | statsmodels 0.15.0 MixedLM REML |
| `reference_oracle/phase2_mixed.oneway_intercept` | r | 14.1 | agree | lme4 1.1.35.1 lmer REML |
| `reference_oracle/phase2_mixed.oneway_sd_group` | python | 8.6 | agree | statsmodels 0.15.0 MixedLM REML |
| `reference_oracle/phase2_mixed.oneway_sd_group` | r | 7.7 | agree | lme4 1.1.35.1 lmer REML |
| `reference_oracle/phase2_mixed.oneway_sd_resid` | python | 9.2 | agree | statsmodels 0.15.0 MixedLM REML |
| `reference_oracle/phase2_mixed.oneway_sd_resid` | r | 8.3 | agree | lme4 1.1.35.1 lmer REML |
| `reference_oracle/phase2_mixed.oneway_se_intercept` | python | 8.6 | agree | statsmodels 0.15.0 MixedLM REML |
| `reference_oracle/phase2_mixed.oneway_se_intercept` | r | 7.7 | agree | lme4 1.1.35.1 lmer REML |
| `reference_oracle/phase2_mixed.oneway_var_group` | python | 8.3 | agree | statsmodels 0.15.0 MixedLM REML |
| `reference_oracle/phase2_mixed.oneway_var_group` | r | 7.4 | agree | lme4 1.1.35.1 lmer REML |
| `reference_oracle/phase2_mixed.oneway_var_resid` | python | 8.9 | agree | statsmodels 0.15.0 MixedLM REML |
| `reference_oracle/phase2_mixed.oneway_var_resid` | r | 8.0 | agree | lme4 1.1.35.1 lmer REML |
| `reference_oracle/phase2_mixed.paired_F_trt` | python | 6.9 | agree | statsmodels 0.15.0 MixedLM REML |
| `reference_oracle/phase2_mixed.paired_F_trt` | r | 9.9 | agree | lme4 1.1.35.1 lmer REML |
| `reference_oracle/phase2_mixed.paired_beta_trt` | python | 15.0 | agree | statsmodels 0.15.0 MixedLM REML |
| `reference_oracle/phase2_mixed.paired_beta_trt` | r | 15.0 | agree | lme4 1.1.35.1 lmer REML |
| `reference_oracle/phase2_mixed.paired_se_trt` | python | 7.2 | agree | statsmodels 0.15.0 MixedLM REML |
| `reference_oracle/phase2_mixed.paired_se_trt` | r | 10.2 | agree | lme4 1.1.35.1 lmer REML |
| `reference_oracle/phase2_mixed.paired_t_trt` | python | 7.2 | agree | statsmodels 0.15.0 MixedLM REML |
| `reference_oracle/phase2_mixed.paired_t_trt` | r | 10.2 | agree | lme4 1.1.35.1 lmer REML |
| `reference_oracle/phase2_mixed.paired_var_resid` | python | 6.9 | agree | statsmodels 0.15.0 MixedLM REML |
| `reference_oracle/phase2_mixed.paired_var_resid` | r | 9.9 | agree | lme4 1.1.35.1 lmer REML |
| `reference_oracle/phase2_mixed.paired_var_subj` | python | 6.9 | agree | statsmodels 0.15.0 MixedLM REML |
| `reference_oracle/phase2_mixed.paired_var_subj` | r | 9.9 | agree | lme4 1.1.35.1 lmer REML |
| `reference_oracle/phase2_nonlinear.exp_a` | python | 9.9 | agree | SciPy 1.18.1 curve_fit (Levenberg-Marquardt) |
| `reference_oracle/phase2_nonlinear.exp_a` | r | 8.4 | agree | R 4.3.3 nls |
| `reference_oracle/phase2_nonlinear.exp_b` | python | 10.4 | agree | SciPy 1.18.1 curve_fit (Levenberg-Marquardt) |
| `reference_oracle/phase2_nonlinear.exp_b` | r | 8.9 | agree | R 4.3.3 nls |
| `reference_oracle/phase2_nonlinear.exp_rss` | python | 13.4 | agree | SciPy 1.18.1 curve_fit (Levenberg-Marquardt) |
| `reference_oracle/phase2_nonlinear.exp_rss` | r | 12.9 | agree | R 4.3.3 nls |
| `reference_oracle/phase2_nonlinear.mm_km` | python | 8.8 | agree | SciPy 1.18.1 curve_fit (Levenberg-Marquardt) |
| `reference_oracle/phase2_nonlinear.mm_km` | r | 6.9 | agree | R 4.3.3 nls (Gauss-Newton) |
| `reference_oracle/phase2_nonlinear.mm_rss` | python | 13.9 | agree | SciPy 1.18.1 curve_fit (Levenberg-Marquardt) |
| `reference_oracle/phase2_nonlinear.mm_rss` | r | 10.9 | agree | R 4.3.3 nls (Gauss-Newton) |
| `reference_oracle/phase2_nonlinear.mm_se_km` | python | 7.3 | agree | SciPy 1.18.1 curve_fit (Levenberg-Marquardt) |
| `reference_oracle/phase2_nonlinear.mm_se_km` | r | 6.9 | agree | R 4.3.3 nls (Gauss-Newton) |
| `reference_oracle/phase2_nonlinear.mm_se_vmax` | python | 7.6 | agree | SciPy 1.18.1 curve_fit (Levenberg-Marquardt) |
| `reference_oracle/phase2_nonlinear.mm_se_vmax` | r | 7.2 | agree | R 4.3.3 nls (Gauss-Newton) |
| `reference_oracle/phase2_nonlinear.mm_vmax` | python | 9.4 | agree | SciPy 1.18.1 curve_fit (Levenberg-Marquardt) |
| `reference_oracle/phase2_nonlinear.mm_vmax` | r | 7.5 | agree | R 4.3.3 nls (Gauss-Newton) |
| `reference_oracle/phase2_ordinal_nominal.nom_aic` | python | 15.0 | agree | statsmodels 0.15.0 MNLogit |
| `reference_oracle/phase2_ordinal_nominal.nom_aic` | r | 15.0 | agree | nnet 7.3.19 multinom |
| `reference_oracle/phase2_ordinal_nominal.nom_b0_B` | python | 15.0 | agree | statsmodels 0.15.0 MNLogit |
| `reference_oracle/phase2_ordinal_nominal.nom_b0_B` | r | 8.1 | agree | nnet 7.3.19 multinom |
| `reference_oracle/phase2_ordinal_nominal.nom_b0_C` | python | 15.0 | agree | statsmodels 0.15.0 MNLogit |
| `reference_oracle/phase2_ordinal_nominal.nom_b0_C` | r | 7.6 | agree | nnet 7.3.19 multinom |
| `reference_oracle/phase2_ordinal_nominal.nom_b1_B` | python | 15.0 | agree | statsmodels 0.15.0 MNLogit |
| `reference_oracle/phase2_ordinal_nominal.nom_b1_B` | r | 8.6 | agree | nnet 7.3.19 multinom |
| `reference_oracle/phase2_ordinal_nominal.nom_b1_C` | python | 15.0 | agree | statsmodels 0.15.0 MNLogit |
| `reference_oracle/phase2_ordinal_nominal.nom_b1_C` | r | 8.3 | agree | nnet 7.3.19 multinom |
| `reference_oracle/phase2_ordinal_nominal.nom_loglik` | python | 15.0 | agree | statsmodels 0.15.0 MNLogit |
| `reference_oracle/phase2_ordinal_nominal.nom_loglik` | r | 14.5 | agree | nnet 7.3.19 multinom |
| `reference_oracle/phase2_ordinal_nominal.nom_se_b1_B` | python | 15.0 | agree | statsmodels 0.15.0 MNLogit |
| `reference_oracle/phase2_ordinal_nominal.nom_se_b1_B` | r | 8.5 | agree | nnet 7.3.19 multinom |
| `reference_oracle/phase2_ordinal_nominal.nom_se_b1_C` | python | 15.0 | agree | statsmodels 0.15.0 MNLogit |
| `reference_oracle/phase2_ordinal_nominal.nom_se_b1_C` | r | 8.1 | agree | nnet 7.3.19 multinom |
| `reference_oracle/phase2_ordinal_nominal.ord_aic` | python | 15.0 | agree | statsmodels 0.15.0 OrderedModel (logit) |
| `reference_oracle/phase2_ordinal_nominal.ord_aic` | r | 15.0 | agree | MASS 7.3.60.0.1 polr |
| `reference_oracle/phase2_ordinal_nominal.ord_alpha0` | python | 9.4 | agree | statsmodels 0.15.0 OrderedModel (logit) |
| `reference_oracle/phase2_ordinal_nominal.ord_alpha0` | r | 8.5 | agree | MASS 7.3.60.0.1 polr |
| `reference_oracle/phase2_ordinal_nominal.ord_alpha1` | python | 9.5 | agree | statsmodels 0.15.0 OrderedModel (logit) |
| `reference_oracle/phase2_ordinal_nominal.ord_alpha1` | r | 8.6 | agree | MASS 7.3.60.0.1 polr |
| `reference_oracle/phase2_ordinal_nominal.ord_beta` | python | 9.6 | agree | statsmodels 0.15.0 OrderedModel (logit) |
| `reference_oracle/phase2_ordinal_nominal.ord_beta` | python:mpmath | 9.7 | agree | mpmath 40 digits: Newton on the exact likelihood, Hessian by mp.diff |
| `reference_oracle/phase2_ordinal_nominal.ord_beta` | r | 8.6 | agree | MASS 7.3.60.0.1 polr |
| `reference_oracle/phase2_ordinal_nominal.ord_loglik` | python | 15.0 | agree | statsmodels 0.15.0 OrderedModel (logit) |
| `reference_oracle/phase2_ordinal_nominal.ord_loglik` | python:mpmath | 15.0 | agree | mpmath 40 digits |
| `reference_oracle/phase2_ordinal_nominal.ord_loglik` | r | 15.0 | agree | MASS 7.3.60.0.1 polr |
| `reference_oracle/phase2_ordinal_nominal.ord_se_beta` | python | 2.9 | corrected | statsmodels 0.15.0 OrderedModel (logit) |
| `reference_oracle/phase2_ordinal_nominal.ord_se_beta` | python:mpmath | 2.9 | corrected | mpmath 40 digits: Hessian by mp.diff |
| `reference_oracle/phase2_ordinal_nominal.ord_se_beta` | r | 2.9 | corrected | MASS 7.3.60.0.1 polr |
| `reference_oracle/phase2_timeseries.acf1` | python | 15.0 | agree | statsmodels 0.15.0 acf |
| `reference_oracle/phase2_timeseries.acf1` | r | 15.0 | agree | R 4.3.3 acf |
| `reference_oracle/phase2_timeseries.acf2` | python | 15.0 | agree | statsmodels 0.15.0 acf |
| `reference_oracle/phase2_timeseries.acf2` | r | 15.0 | agree | R 4.3.3 acf |
| `reference_oracle/phase2_timeseries.acf3` | python | 15.0 | agree | statsmodels 0.15.0 acf |
| `reference_oracle/phase2_timeseries.acf3` | r | 14.9 | agree | R 4.3.3 acf |
| `reference_oracle/phase2_timeseries.ar1_forecast_1` | python | 9.7 | agree | statsmodels 0.15.0 ARIMA(1,0,0) exact likelihood (Kalman) |
| `reference_oracle/phase2_timeseries.ar1_forecast_1` | r | 8.8 | agree | R 4.3.3 arima ML (Kalman) |
| `reference_oracle/phase2_timeseries.ar1_loglik` | python | 15.0 | agree | statsmodels 0.15.0 ARIMA(1,0,0) exact likelihood (Kalman) |
| `reference_oracle/phase2_timeseries.ar1_loglik` | r | 13.4 | agree | R 4.3.3 arima ML (Kalman) |
| `reference_oracle/phase2_timeseries.ar1_mu` | python | 9.7 | agree | statsmodels 0.15.0 ARIMA(1,0,0) exact likelihood (Kalman) |
| `reference_oracle/phase2_timeseries.ar1_mu` | r | 10.7 | agree | R 4.3.3 arima ML (Kalman) |
| `reference_oracle/phase2_timeseries.ar1_phi` | python | 7.6 | agree | statsmodels 0.15.0 ARIMA(1,0,0) exact likelihood (Kalman) |
| `reference_oracle/phase2_timeseries.ar1_phi` | r | 6.6 | agree | R 4.3.3 arima ML (Kalman) |
| `reference_oracle/phase2_timeseries.ar1_sigma2` | python | 7.8 | agree | statsmodels 0.15.0 ARIMA(1,0,0) exact likelihood (Kalman) |
| `reference_oracle/phase2_timeseries.ar1_sigma2` | r | 7.9 | agree | R 4.3.3 arima ML (Kalman) |
| `reference_oracle/phase2_timeseries.decomp_seasonal[0]` | python | 15.0 | agree | statsmodels 0.15.0 seasonal_decompose (classical additive) |
| `reference_oracle/phase2_timeseries.decomp_seasonal[0]` | r | 15.0 | agree | R 4.3.3 decompose |
| `reference_oracle/phase2_timeseries.decomp_seasonal[1]` | python | 15.0 | agree | statsmodels 0.15.0 seasonal_decompose (classical additive) |
| `reference_oracle/phase2_timeseries.decomp_seasonal[1]` | r | 15.0 | agree | R 4.3.3 decompose |
| `reference_oracle/phase2_timeseries.decomp_seasonal[2]` | python | 15.0 | agree | statsmodels 0.15.0 seasonal_decompose (classical additive) |
| `reference_oracle/phase2_timeseries.decomp_seasonal[2]` | r | 15.0 | agree | R 4.3.3 decompose |
| `reference_oracle/phase2_timeseries.decomp_seasonal[3]` | python | 15.0 | agree | statsmodels 0.15.0 seasonal_decompose (classical additive) |
| `reference_oracle/phase2_timeseries.decomp_seasonal[3]` | r | 15.0 | agree | R 4.3.3 decompose |
| `reference_oracle/phase2_timeseries.ljung_box_q4` | python | 15.0 | agree | statsmodels 0.15.0 acorr_ljungbox |
| `reference_oracle/phase2_timeseries.ljung_box_q4` | r | 15.0 | agree | R 4.3.3 Box.test |
| `reference_oracle/power.one_sample_z_n_for_80pct` | python | 15.0 | agree | statsmodels 0.15.0 NormalIndPower.solve_power |
| `reference_oracle/power.one_sample_z_power_n32` | python | 15.0 | agree | statsmodels 0.15.0 NormalIndPower(ratio=0) |
| `reference_oracle/power.one_sample_z_power_n32` | r | 15.0 | agree | R 4.3.3 pnorm |
| `reference_oracle/quality.cpk_rbar` | python | 11.4 | agree | NumPy; d2 by SciPy quadrature |
| `reference_oracle/quality.cpk_rbar` | r | 11.4 | agree | R 4.3.3 d2 by integrate |
| `reference_oracle/quality.pp` | python | 15.0 | agree | NumPy |
| `reference_oracle/quality.pp` | r | 15.0 | agree | R 4.3.3 |
| `reference_oracle/quality.ppk` | python | 13.7 | agree | NumPy |
| `reference_oracle/quality.ppk` | r | 14.9 | agree | R 4.3.3 |
| `reference_oracle/quality.xbar_center` | python | 15.0 | agree | NumPy |
| `reference_oracle/quality.xbar_center` | r | 15.0 | agree | R 4.3.3 |
| `reference_oracle/quality.xbar_ucl` | python | 13.8 | agree | NumPy; d2 by SciPy quadrature |
| `reference_oracle/quality.xbar_ucl` | r | 13.8 | agree | R 4.3.3 d2 by integrate |
| `reference_oracle/quantiles.type_1.q25` | python | 15.0 | agree | NumPy 2.5.3 quantile method=inverted_cdf |
| `reference_oracle/quantiles.type_1.q25` | r | 15.0 | agree | R 4.3.3 quantile type 1 |
| `reference_oracle/quantiles.type_1.q50` | python | 15.0 | agree | NumPy 2.5.3 quantile method=inverted_cdf |
| `reference_oracle/quantiles.type_1.q50` | r | 15.0 | agree | R 4.3.3 quantile type 1 |
| `reference_oracle/quantiles.type_1.q75` | python | 15.0 | agree | NumPy 2.5.3 quantile method=inverted_cdf |
| `reference_oracle/quantiles.type_1.q75` | r | 15.0 | agree | R 4.3.3 quantile type 1 |
| `reference_oracle/quantiles.type_2.q25` | python | 15.0 | agree | NumPy 2.5.3 quantile method=averaged_inverted_cdf |
| `reference_oracle/quantiles.type_2.q25` | r | 15.0 | agree | R 4.3.3 quantile type 2 |
| `reference_oracle/quantiles.type_2.q50` | python | 15.0 | agree | NumPy 2.5.3 quantile method=averaged_inverted_cdf |
| `reference_oracle/quantiles.type_2.q50` | r | 15.0 | agree | R 4.3.3 quantile type 2 |
| `reference_oracle/quantiles.type_2.q75` | python | 15.0 | agree | NumPy 2.5.3 quantile method=averaged_inverted_cdf |
| `reference_oracle/quantiles.type_2.q75` | r | 15.0 | agree | R 4.3.3 quantile type 2 |
| `reference_oracle/quantiles.type_3.q25` | python | 15.0 | agree | NumPy 2.5.3 quantile method=closest_observation |
| `reference_oracle/quantiles.type_3.q25` | r | 15.0 | agree | R 4.3.3 quantile type 3 |
| `reference_oracle/quantiles.type_3.q50` | python | 15.0 | agree | NumPy 2.5.3 quantile method=closest_observation |
| `reference_oracle/quantiles.type_3.q50` | r | 15.0 | agree | R 4.3.3 quantile type 3 |
| `reference_oracle/quantiles.type_3.q75` | python | 15.0 | agree | NumPy 2.5.3 quantile method=closest_observation |
| `reference_oracle/quantiles.type_3.q75` | r | 15.0 | agree | R 4.3.3 quantile type 3 |
| `reference_oracle/quantiles.type_4.q25` | python | 15.0 | agree | NumPy 2.5.3 quantile method=interpolated_inverted_cdf |
| `reference_oracle/quantiles.type_4.q25` | r | 15.0 | agree | R 4.3.3 quantile type 4 |
| `reference_oracle/quantiles.type_4.q50` | python | 15.0 | agree | NumPy 2.5.3 quantile method=interpolated_inverted_cdf |
| `reference_oracle/quantiles.type_4.q50` | r | 15.0 | agree | R 4.3.3 quantile type 4 |
| `reference_oracle/quantiles.type_4.q75` | python | 15.0 | agree | NumPy 2.5.3 quantile method=interpolated_inverted_cdf |
| `reference_oracle/quantiles.type_4.q75` | r | 15.0 | agree | R 4.3.3 quantile type 4 |
| `reference_oracle/quantiles.type_5.q25` | python | 15.0 | agree | NumPy 2.5.3 quantile method=hazen |
| `reference_oracle/quantiles.type_5.q25` | r | 15.0 | agree | R 4.3.3 quantile type 5 |
| `reference_oracle/quantiles.type_5.q50` | python | 15.0 | agree | NumPy 2.5.3 quantile method=hazen |
| `reference_oracle/quantiles.type_5.q50` | r | 15.0 | agree | R 4.3.3 quantile type 5 |
| `reference_oracle/quantiles.type_5.q75` | python | 15.0 | agree | NumPy 2.5.3 quantile method=hazen |
| `reference_oracle/quantiles.type_5.q75` | r | 15.0 | agree | R 4.3.3 quantile type 5 |
| `reference_oracle/quantiles.type_6.q25` | python | 15.0 | agree | NumPy 2.5.3 quantile method=weibull |
| `reference_oracle/quantiles.type_6.q25` | r | 15.0 | agree | R 4.3.3 quantile type 6 |
| `reference_oracle/quantiles.type_6.q50` | python | 15.0 | agree | NumPy 2.5.3 quantile method=weibull |
| `reference_oracle/quantiles.type_6.q50` | r | 15.0 | agree | R 4.3.3 quantile type 6 |
| `reference_oracle/quantiles.type_6.q75` | python | 15.0 | agree | NumPy 2.5.3 quantile method=weibull |
| `reference_oracle/quantiles.type_6.q75` | r | 15.0 | agree | R 4.3.3 quantile type 6 |
| `reference_oracle/quantiles.type_7.q25` | python | 15.0 | agree | NumPy 2.5.3 quantile method=linear |
| `reference_oracle/quantiles.type_7.q25` | r | 15.0 | agree | R 4.3.3 quantile type 7 |
| `reference_oracle/quantiles.type_7.q50` | python | 15.0 | agree | NumPy 2.5.3 quantile method=linear |
| `reference_oracle/quantiles.type_7.q50` | r | 15.0 | agree | R 4.3.3 quantile type 7 |
| `reference_oracle/quantiles.type_7.q75` | python | 15.0 | agree | NumPy 2.5.3 quantile method=linear |
| `reference_oracle/quantiles.type_7.q75` | r | 15.0 | agree | R 4.3.3 quantile type 7 |
| `reference_oracle/quantiles.type_8.q25` | python | 15.0 | agree | NumPy 2.5.3 quantile method=median_unbiased |
| `reference_oracle/quantiles.type_8.q25` | r | 14.9 | agree | R 4.3.3 quantile type 8 |
| `reference_oracle/quantiles.type_8.q50` | python | 15.0 | agree | NumPy 2.5.3 quantile method=median_unbiased |
| `reference_oracle/quantiles.type_8.q50` | r | 15.0 | agree | R 4.3.3 quantile type 8 |
| `reference_oracle/quantiles.type_8.q75` | python | 15.0 | agree | NumPy 2.5.3 quantile method=median_unbiased |
| `reference_oracle/quantiles.type_8.q75` | r | 15.0 | agree | R 4.3.3 quantile type 8 |
| `reference_oracle/quantiles.type_9.q25` | python | 15.0 | agree | NumPy 2.5.3 quantile method=normal_unbiased |
| `reference_oracle/quantiles.type_9.q25` | r | 15.0 | agree | R 4.3.3 quantile type 9 |
| `reference_oracle/quantiles.type_9.q50` | python | 15.0 | agree | NumPy 2.5.3 quantile method=normal_unbiased |
| `reference_oracle/quantiles.type_9.q50` | r | 15.0 | agree | R 4.3.3 quantile type 9 |
| `reference_oracle/quantiles.type_9.q75` | python | 15.0 | agree | NumPy 2.5.3 quantile method=normal_unbiased |
| `reference_oracle/quantiles.type_9.q75` | r | 15.0 | agree | R 4.3.3 quantile type 9 |
| `reference_oracle/runs.expected` | python | 15.0 | agree | enumeration of all 252 arrangements |
| `reference_oracle/runs.p_fewer_exact` | python | 15.0 | agree | enumeration of all 252 arrangements |
| `reference_oracle/runs.p_two_sided_exact` | python | 15.0 | agree | enumeration of all 252 arrangements |
| `reference_oracle/runs.runs` | python | 15.0 | agree | enumeration of all 252 arrangements |
| `reference_oracle/stratified_cmh.cmh_chi2_corr` | python | 15.0 | agree | statsmodels 0.15.0 StratifiedTable |
| `reference_oracle/stratified_cmh.cmh_chi2_corr` | r | 15.0 | agree | R 4.3.3 mantelhaen.test |
| `reference_oracle/stratified_cmh.cmh_chi2_nocorr` | python | 15.0 | agree | statsmodels 0.15.0 StratifiedTable |
| `reference_oracle/stratified_cmh.cmh_chi2_nocorr` | r | 15.0 | agree | R 4.3.3 mantelhaen.test |
| `reference_oracle/stratified_cmh.mh_odds_ratio` | python | 15.0 | agree | statsmodels 0.15.0 StratifiedTable |
| `reference_oracle/stratified_cmh.mh_odds_ratio` | r | 15.0 | agree | R 4.3.3 mantelhaen.test |
| `reference_oracle/survival.cox_breslow_beta` | python | 15.0 | agree | statsmodels 0.15.0 PHReg ties=breslow |
| `reference_oracle/survival.cox_breslow_beta` | r | 15.0 | agree | survival 3.5.8 coxph breslow |
| `reference_oracle/survival.cox_breslow_hr` | python | 15.0 | agree | statsmodels 0.15.0 PHReg ties=breslow |
| `reference_oracle/survival.cox_breslow_hr` | r | 15.0 | agree | survival 3.5.8 coxph breslow |
| `reference_oracle/survival.cox_breslow_se` | python | 15.0 | agree | statsmodels 0.15.0 PHReg ties=breslow |
| `reference_oracle/survival.cox_breslow_se` | r | 15.0 | agree | survival 3.5.8 coxph breslow |
| `reference_oracle/survival.cox_efron_beta` | python | 15.0 | agree | statsmodels 0.15.0 PHReg ties=efron |
| `reference_oracle/survival.cox_efron_beta` | python:lifelines | 6.8 | agree | lifelines 0.30.3 CoxPHFitter (Efron) |
| `reference_oracle/survival.cox_efron_beta` | r | 14.7 | agree | survival 3.5.8 coxph efron |
| `reference_oracle/survival.cox_efron_hr` | python | 15.0 | agree | statsmodels 0.15.0 PHReg ties=efron |
| `reference_oracle/survival.cox_efron_hr` | r | 14.9 | agree | survival 3.5.8 coxph efron |
| `reference_oracle/survival.cox_efron_se` | python | 15.0 | agree | statsmodels 0.15.0 PHReg ties=efron |
| `reference_oracle/survival.cox_efron_se` | python:lifelines | 7.3 | agree | lifelines 0.30.3 CoxPHFitter (Efron) |
| `reference_oracle/survival.cox_efron_se` | r | 14.9 | agree | survival 3.5.8 coxph efron |
| `reference_oracle/survival.km_placebo_median` | python | 15.0 | agree | lifelines 0.30.3 KaplanMeierFitter |
| `reference_oracle/survival.km_placebo_median` | r | 15.0 | agree | survival 3.5.8 survfit |
| `reference_oracle/survival.logrank_chi2` | python | 15.0 | agree | lifelines 0.30.3 logrank_test |
| `reference_oracle/survival.logrank_chi2` | r | 14.6 | agree | survival 3.5.8 survdiff |
| `reference_oracle/survival.logrank_p` | python | 11.9 | agree | lifelines 0.30.3 logrank_test |
| `reference_oracle/survival.logrank_p` | r | 11.9 | agree | survival 3.5.8 survdiff |
| `reference_oracle/survival.weibull_placebo_scale` | python | 6.1 | agree | SciPy 1.18.1 weibull_min.fit(floc=0) (optimizer stops near 1e-6) |
| `reference_oracle/survival.weibull_placebo_scale` | python:lifelines | 5.3 | agree | lifelines 0.30.3 WeibullFitter (optimizer stops near 1e-6) |
| `reference_oracle/survival.weibull_placebo_scale` | python:mpmath | 15.0 | agree | mpmath 50 digits |
| `reference_oracle/survival.weibull_placebo_scale` | r | 15.0 | agree | survival 3.5.8 survreg weibull |
| `reference_oracle/survival.weibull_placebo_shape` | python | 5.3 | agree | SciPy 1.18.1 weibull_min.fit(floc=0) (optimizer stops near 1e-6) |
| `reference_oracle/survival.weibull_placebo_shape` | python:lifelines | 5.5 | agree | lifelines 0.30.3 WeibullFitter (optimizer stops near 1e-6) |
| `reference_oracle/survival.weibull_placebo_shape` | python:mpmath | 15.0 | agree | mpmath 50 digits root of the Weibull shape likelihood equation |
| `reference_oracle/survival.weibull_placebo_shape` | r | 14.6 | agree | survival 3.5.8 survreg weibull |
| `reference_oracle/two_sample.diff_a_minus_b` | python | 15.0 | agree | SciPy 1.18.1 ttest_ind |
| `reference_oracle/two_sample.diff_a_minus_b` | r | 15.0 | agree | R 4.3.3 t.test |
| `reference_oracle/two_sample.mean_a` | python | 15.0 | agree | SciPy 1.18.1 ttest_ind |
| `reference_oracle/two_sample.mean_a` | r | 15.0 | agree | R 4.3.3 t.test |
| `reference_oracle/two_sample.mean_b` | python | 15.0 | agree | SciPy 1.18.1 ttest_ind |
| `reference_oracle/two_sample.mean_b` | r | 15.0 | agree | R 4.3.3 t.test |
| `reference_oracle/two_sample.sd_a` | python | 15.0 | agree | SciPy 1.18.1 ttest_ind |
| `reference_oracle/two_sample.sd_a` | r | 15.0 | agree | R 4.3.3 t.test |
| `reference_oracle/two_sample.sd_b` | python | 15.0 | agree | SciPy 1.18.1 ttest_ind |
| `reference_oracle/two_sample.sd_b` | r | 15.0 | agree | R 4.3.3 t.test |
| `reference_oracle/two_sample.student_df` | python | 15.0 | agree | SciPy 1.18.1 ttest_ind |
| `reference_oracle/two_sample.student_df` | r | 15.0 | agree | R 4.3.3 t.test |
| `reference_oracle/two_sample.student_p` | python | 14.1 | agree | SciPy 1.18.1 ttest_ind |
| `reference_oracle/two_sample.student_p` | r | 14.1 | agree | R 4.3.3 t.test |
| `reference_oracle/two_sample.student_t` | python | 15.0 | agree | SciPy 1.18.1 ttest_ind |
| `reference_oracle/two_sample.student_t` | r | 15.0 | agree | R 4.3.3 t.test |
| `reference_oracle/two_sample.welch_df` | python | 15.0 | agree | SciPy 1.18.1 ttest_ind |
| `reference_oracle/two_sample.welch_df` | r | 14.5 | agree | R 4.3.3 t.test |
| `reference_oracle/two_sample.welch_p` | python | 12.7 | agree | SciPy 1.18.1 ttest_ind |
| `reference_oracle/two_sample.welch_p` | r | 12.7 | agree | R 4.3.3 t.test |
| `reference_oracle/two_sample.welch_t` | python | 15.0 | agree | SciPy 1.18.1 ttest_ind |
| `reference_oracle/two_sample.welch_t` | r | 15.0 | agree | R 4.3.3 t.test |
| `reference_oracle_complete/anom.df` | python | 15.0 | agree | statsmodels 0.15.0 OLS |
| `reference_oracle_complete/anom.df` | r | 15.0 | agree | R 4.3.3 lm |
| `reference_oracle_complete/anom.overall_mean` | python | 15.0 | agree | pandas |
| `reference_oracle_complete/anom.overall_mean` | r | 15.0 | agree | R 4.3.3 |
| `reference_oracle_complete/anom.rmse` | python | 15.0 | agree | statsmodels 0.15.0 OLS |
| `reference_oracle_complete/anom.rmse` | r | 15.0 | agree | R 4.3.3 lm |
| `reference_oracle_complete/attr_c_chart.center` | python | 15.0 | agree | NumPy |
| `reference_oracle_complete/attr_c_chart.lcl` | python | 15.0 | agree | NumPy |
| `reference_oracle_complete/attr_c_chart.ucl` | python | 15.0 | agree | NumPy |
| `reference_oracle_complete/attribute_capability.cp_hi_pct` | python | 13.3 | agree | statsmodels 0.15.0 proportion_confint(beta) |
| `reference_oracle_complete/attribute_capability.cp_hi_pct` | r | 13.4 | agree | R 4.3.3 binom.test |
| `reference_oracle_complete/attribute_capability.cp_lo_pct` | python | 13.8 | agree | statsmodels 0.15.0 proportion_confint(beta) |
| `reference_oracle_complete/attribute_capability.cp_lo_pct` | r | 13.8 | agree | R 4.3.3 binom.test |
| `reference_oracle_complete/attribute_capability.pct_defective` | python | 15.0 | agree | count |
| `reference_oracle_complete/bayes_two_prop.diff_flat_mean` | python | 15.0 | agree | SciPy 1.18.1 beta |
| `reference_oracle_complete/clustering.cluster1_n` | python | 15.0 | agree | count |
| `reference_oracle_complete/clustering.cluster1_wss` | python | 15.0 | agree | scikit-learn 1.10.0 KMeans(1) |
| `reference_oracle_complete/clustering.cluster1_wss` | r | 15.0 | agree | R 4.3.3 kmeans |
| `reference_oracle_complete/curve_calculus.max_central_slope` | python | 15.0 | agree | NumPy gradient |
| `reference_oracle_complete/ewma_cusum.cusum_H` | python | 15.0 | agree | NumPy; d2(2) by SciPy quadrature |
| `reference_oracle_complete/ewma_cusum.cusum_H` | r | 14.6 | agree | R 4.3.3 |
| `reference_oracle_complete/ewma_cusum.cusum_K` | python | 15.0 | agree | NumPy; d2(2) by SciPy quadrature |
| `reference_oracle_complete/ewma_cusum.cusum_K` | r | 14.6 | agree | R 4.3.3 |
| `reference_oracle_complete/ewma_cusum.mean` | python | 15.0 | agree | NumPy |
| `reference_oracle_complete/ewma_cusum.mean` | r | 15.0 | agree | R 4.3.3 |
| `reference_oracle_complete/ewma_cusum.sigma_mr` | python | 15.0 | agree | NumPy; d2(2) by SciPy quadrature |
| `reference_oracle_complete/ewma_cusum.sigma_mr` | r | 14.9 | agree | R 4.3.3 d2 by integrate |
| `reference_oracle_complete/fieller.ratio_a_over_b` | python | 15.0 | agree | NumPy |
| `reference_oracle_complete/fieller.ratio_a_over_b` | r | 15.0 | agree | R 4.3.3 |
| `reference_oracle_complete/fieller.ratio_b_over_a` | python | 15.0 | agree | NumPy |
| `reference_oracle_complete/fieller.ratio_b_over_a` | r | 15.0 | agree | R 4.3.3 |
| `reference_oracle_complete/glm_gamma_log.beta0` | python | 15.0 | agree | statsmodels 0.15.0 GLM Gamma log |
| `reference_oracle_complete/glm_gamma_log.beta0` | r | 12.2 | agree | R 4.3.3 glm Gamma log |
| `reference_oracle_complete/glm_gamma_log.beta1` | python | 15.0 | agree | statsmodels 0.15.0 GLM Gamma log |
| `reference_oracle_complete/glm_gamma_log.beta1` | r | 11.9 | agree | R 4.3.3 glm Gamma log |
| `reference_oracle_complete/glm_probit.beta0` | python | 9.1 | agree | statsmodels 0.15.0 GLM Binomial probit |
| `reference_oracle_complete/glm_probit.beta0` | r | 7.8 | agree | R 4.3.3 glm binomial probit |
| `reference_oracle_complete/glm_probit.beta1` | python | 9.4 | agree | statsmodels 0.15.0 GLM Binomial probit |
| `reference_oracle_complete/glm_probit.beta1` | r | 8.1 | agree | R 4.3.3 glm binomial probit |
| `reference_oracle_complete/power_t1.power_n20` | python | 14.6 | agree | statsmodels 0.15.0 TTestPower (noncentral t) |
| `reference_oracle_complete/power_t1.power_n20` | r | 13.0 | agree | R 4.3.3 power.t.test(strict = TRUE) |
| `reference_oracle_complete/suite27.euclid_0_34` | python | 15.0 | agree | SciPy 1.18.1 spatial.distance |
| `reference_oracle_complete/suite27.manhattan_0_34` | python | 15.0 | agree | SciPy 1.18.1 spatial.distance |
| `reference_oracle_complete/surv_reg_exp.beta0` | python | 8.0 | agree | SciPy 1.18.1 minimize exponential log-likelihood |
| `reference_oracle_complete/surv_reg_exp.beta0` | r | 15.0 | agree | survival 3.5.8 survreg exponential |
| `reference_oracle_complete/surv_reg_exp.beta1` | python | 8.7 | agree | SciPy 1.18.1 minimize exponential log-likelihood |
| `reference_oracle_complete/surv_reg_exp.beta1` | r | 15.0 | agree | survival 3.5.8 survreg exponential |
| `reference_oracle_complete/surv_reg_exp.time_ratio` | python | 9.0 | agree | SciPy 1.18.1 minimize exponential log-likelihood |
| `reference_oracle_complete/surv_reg_exp.time_ratio` | r | 15.0 | agree | survival 3.5.8 survreg exponential |
| `reference_oracle_p3/acceptance_sampling.pa_at_0.02` | python | 15.0 | agree | SciPy 1.18.1 binom.cdf |
| `reference_oracle_p3/acceptance_sampling.pa_at_0.02` | r | 15.0 | agree | R 4.3.3 pbinom |
| `reference_oracle_p3/attribute_agreement.kappa` | python | 15.0 | agree | scikit-learn 1.10.0 cohen_kappa_score |
| `reference_oracle_p3/attribute_agreement.kappa` | r | 15.0 | agree | psych 2.4.1 cohen.kappa |
| `reference_oracle_p3/attribute_agreement.po` | python | 15.0 | agree | NumPy |
| `reference_oracle_p3/attribute_chart.p_ucl` | python | 15.0 | agree | NumPy |
| `reference_oracle_p3/attribute_chart.pbar` | python | 15.0 | agree | NumPy |
| `reference_oracle_p3/auc.net_area` | python | 15.0 | agree | SciPy 1.18.1 trapezoid |
| `reference_oracle_p3/competing_risks.cif1_at_14` | python | 15.0 | agree | lifelines 0.30.3 AalenJohansenFitter |
| `reference_oracle_p3/competing_risks.cif1_at_14` | r | 15.0 | agree | survival 3.5.8 survfit multi-state (Aalen-Johansen) |
| `reference_oracle_p3/correspondence.chi2` | python | 15.0 | agree | SciPy 1.18.1 chi2_contingency |
| `reference_oracle_p3/correspondence.chi2` | r | 15.0 | agree | R 4.3.3 chisq.test |
| `reference_oracle_p3/correspondence.total_inertia` | python | 15.0 | agree | NumPy SVD of standardized residuals |
| `reference_oracle_p3/correspondence.total_inertia` | r | 15.0 | agree | R 4.3.3 chisq.test |
| `reference_oracle_p3/crossover.ci90_hi` | python | 14.9 | agree | statsmodels 0.15.0 OLS log y ~ subject + period + treatment |
| `reference_oracle_p3/crossover.ci90_hi` | r | 14.9 | agree | R 4.3.3 lm log y ~ subject + period + treatment |
| `reference_oracle_p3/crossover.ci90_lo` | python | 15.0 | agree | statsmodels 0.15.0 OLS log y ~ subject + period + treatment |
| `reference_oracle_p3/crossover.ci90_lo` | r | 15.0 | agree | R 4.3.3 lm log y ~ subject + period + treatment |
| `reference_oracle_p3/crossover.df` | python | 15.0 | agree | statsmodels 0.15.0 OLS log y ~ subject + period + treatment |
| `reference_oracle_p3/crossover.df` | r | 15.0 | agree | R 4.3.3 lm log y ~ subject + period + treatment |
| `reference_oracle_p3/crossover.diff_log` | python | 12.9 | agree | statsmodels 0.15.0 OLS log y ~ subject + period + treatment |
| `reference_oracle_p3/crossover.diff_log` | r | 13.1 | agree | R 4.3.3 lm log y ~ subject + period + treatment |
| `reference_oracle_p3/crossover.gmr` | python | 15.0 | agree | statsmodels 0.15.0 OLS log y ~ subject + period + treatment |
| `reference_oracle_p3/crossover.gmr` | r | 14.9 | agree | R 4.3.3 lm log y ~ subject + period + treatment |
| `reference_oracle_p3/crossover.se_diff` | python | 15.0 | agree | statsmodels 0.15.0 OLS log y ~ subject + period + treatment |
| `reference_oracle_p3/crossover.se_diff` | r | 13.9 | agree | R 4.3.3 lm log y ~ subject + period + treatment |
| `reference_oracle_p3/direct_p3.noise_level_mad3` | python | 5.8 | corrected | SciPy 1.18.1 median_abs_deviation(scale=normal) |
| `reference_oracle_p3/direct_p3.noise_level_mad3` | r | 5.8 | corrected | R 4.3.3 mad |
| `reference_oracle_p3/direct_p3.perm_p_exact` | python | 15.0 | agree | SciPy 1.18.1 permutation_test (exact) |
| `reference_oracle_p3/direct_p3.q_pi0` | python | 15.0 | agree | NumPy (Storey lambda = 0.5) |
| `reference_oracle_p3/direct_p3.q_val_0` | python | 15.0 | agree | statsmodels 0.15.0 multipletests(fdr_bh) times pi0 |
| `reference_oracle_p3/direct_p3.q_val_0` | r | 15.0 | agree | R 4.3.3 p.adjust(BH) times pi0 |
| `reference_oracle_p3/direct_p3.up_down_runs` | python | 15.0 | agree | NumPy sign changes |
| `reference_oracle_p3/doe.fact_eff_A` | python | 14.8 | agree | statsmodels 0.15.0 OLS, effect = 2 x coefficient |
| `reference_oracle_p3/doe.fact_eff_A` | r | 15.0 | agree | R 4.3.3 lm, effect = 2 x coefficient |
| `reference_oracle_p3/doe.fact_eff_AB` | python | 15.0 | agree | statsmodels 0.15.0 OLS, effect = 2 x coefficient |
| `reference_oracle_p3/doe.fact_eff_AB` | r | 15.0 | agree | R 4.3.3 lm, effect = 2 x coefficient |
| `reference_oracle_p3/doe.fact_eff_B` | python | 15.0 | agree | statsmodels 0.15.0 OLS, effect = 2 x coefficient |
| `reference_oracle_p3/doe.fact_eff_B` | r | 15.0 | agree | R 4.3.3 lm, effect = 2 x coefficient |
| `reference_oracle_p3/doe.fact_eff_C` | python | 15.0 | agree | statsmodels 0.15.0 OLS, effect = 2 x coefficient |
| `reference_oracle_p3/doe.fact_eff_C` | r | 15.0 | agree | R 4.3.3 lm, effect = 2 x coefficient |
| `reference_oracle_p3/doe.mix_b1` | python | 15.0 | agree | statsmodels 0.15.0 OLS Scheffe quadratic (no intercept) |
| `reference_oracle_p3/doe.mix_b1` | r | 15.0 | agree | R 4.3.3 lm Scheffe quadratic |
| `reference_oracle_p3/doe.mix_b12` | python | 14.8 | agree | statsmodels 0.15.0 OLS Scheffe quadratic (no intercept) |
| `reference_oracle_p3/doe.mix_b12` | r | 15.0 | agree | R 4.3.3 lm Scheffe quadratic |
| `reference_oracle_p3/doe.mix_b2` | python | 15.0 | agree | statsmodels 0.15.0 OLS Scheffe quadratic (no intercept) |
| `reference_oracle_p3/doe.mix_b2` | r | 15.0 | agree | R 4.3.3 lm Scheffe quadratic |
| `reference_oracle_p3/doe.mix_b3` | python | 15.0 | agree | statsmodels 0.15.0 OLS Scheffe quadratic (no intercept) |
| `reference_oracle_p3/doe.mix_b3` | r | 15.0 | agree | R 4.3.3 lm Scheffe quadratic |
| `reference_oracle_p3/doe.rsm_opt_x1` | python | 14.8 | agree | statsmodels 0.15.0 OLS quadratic, stationary point |
| `reference_oracle_p3/doe.rsm_opt_x1` | r | 14.7 | agree | R 4.3.3 lm quadratic, stationary point |
| `reference_oracle_p3/doe.rsm_opt_x2` | python | 15.0 | agree | statsmodels 0.15.0 OLS quadratic, stationary point |
| `reference_oracle_p3/doe.rsm_opt_x2` | r | 14.7 | agree | R 4.3.3 lm quadratic, stationary point |
| `reference_oracle_p3/doe.rsm_opt_y` | python | 15.0 | agree | statsmodels 0.15.0 OLS quadratic |
| `reference_oracle_p3/doe.rsm_opt_y` | r | 15.0 | agree | R 4.3.3 lm quadratic |
| `reference_oracle_p3/doe.taguchi_sn_larger` | python | 15.0 | agree | NumPy |
| `reference_oracle_p3/dose_response.ed50` | python | 15.0 | agree | statsmodels 0.15.0 GLM Binomial probit |
| `reference_oracle_p3/dose_response.ed50` | r | 15.0 | agree | R 4.3.3 glm binomial probit |
| `reference_oracle_p3/dose_response.probit_intercept` | python | 11.6 | agree | statsmodels 0.15.0 GLM Binomial probit |
| `reference_oracle_p3/dose_response.probit_intercept` | r | 14.8 | agree | R 4.3.3 glm binomial probit |
| `reference_oracle_p3/dose_response.probit_slope` | python | 11.6 | agree | statsmodels 0.15.0 GLM Binomial probit |
| `reference_oracle_p3/dose_response.probit_slope` | r | 15.0 | agree | R 4.3.3 glm binomial probit |
| `reference_oracle_p3/fatigue.basquin_intercept` | python | 15.0 | agree | SciPy 1.18.1 linregress on logs |
| `reference_oracle_p3/fatigue.basquin_intercept` | r | 15.0 | agree | R 4.3.3 lm on logs |
| `reference_oracle_p3/fatigue.basquin_slope` | python | 15.0 | agree | SciPy 1.18.1 linregress on logs |
| `reference_oracle_p3/fatigue.basquin_slope` | r | 15.0 | agree | R 4.3.3 lm on logs |
| `reference_oracle_p3/gauge_linearity.avg_bias` | python | 15.0 | agree | NumPy |
| `reference_oracle_p3/gauge_linearity.intercept` | python | 15.0 | agree | SciPy 1.18.1 linregress |
| `reference_oracle_p3/gauge_linearity.intercept` | r | 15.0 | agree | R 4.3.3 lm |
| `reference_oracle_p3/gauge_linearity.slope` | python | 15.0 | agree | SciPy 1.18.1 linregress |
| `reference_oracle_p3/gauge_linearity.slope` | r | 15.0 | agree | R 4.3.3 lm |
| `reference_oracle_p3/gauge_repeatability.cg` | python | 15.0 | agree | NumPy |
| `reference_oracle_p3/gauge_repeatability.cgk` | python | 15.0 | agree | NumPy |
| `reference_oracle_p3/gauge_repeatability.mean` | python | 15.0 | agree | NumPy |
| `reference_oracle_p3/gauge_repeatability.sd` | python | 15.0 | agree | NumPy |
| `reference_oracle_p3/gauge_rr.var_op_pooled` | python | 13.6 | agree | statsmodels 0.15.0 anova_lm, additive model |
| `reference_oracle_p3/gauge_rr.var_op_pooled` | r | 14.4 | agree | R 4.3.3 anova, additive model |
| `reference_oracle_p3/gauge_rr.var_op_unpooled` | python | 13.5 | agree | statsmodels 0.15.0 anova_lm, expected mean squares |
| `reference_oracle_p3/gauge_rr.var_op_unpooled` | r | 14.4 | agree | R 4.3.3 anova, expected mean squares |
| `reference_oracle_p3/gauge_rr.var_part_pooled` | python | 15.0 | agree | statsmodels 0.15.0 anova_lm, additive model |
| `reference_oracle_p3/gauge_rr.var_part_pooled` | r | 15.0 | agree | R 4.3.3 anova, additive model |
| `reference_oracle_p3/gauge_rr.var_part_unpooled` | python | 15.0 | agree | statsmodels 0.15.0 anova_lm, expected mean squares |
| `reference_oracle_p3/gauge_rr.var_part_unpooled` | r | 15.0 | agree | R 4.3.3 anova, expected mean squares |
| `reference_oracle_p3/gauge_rr.var_repeat_pooled` | python | 14.8 | agree | statsmodels 0.15.0 anova_lm, additive model |
| `reference_oracle_p3/gauge_rr.var_repeat_pooled` | r | 14.1 | agree | R 4.3.3 anova, additive model |
| `reference_oracle_p3/gauge_rr.var_repeat_unpooled` | python | 15.0 | agree | statsmodels 0.15.0 anova_lm, expected mean squares |
| `reference_oracle_p3/gauge_rr.var_repeat_unpooled` | r | 13.9 | agree | R 4.3.3 anova, expected mean squares |
| `reference_oracle_p3/icc.icc_21` | python | 15.0 | agree | statsmodels 0.15.0 anova_lm; Shrout-Fleiss ICC(2,1) |
| `reference_oracle_p3/icc.icc_21` | r | 15.0 | agree | psych 2.4.1 ICC |
| `reference_oracle_p3/icc.icc_31` | python | 15.0 | agree | statsmodels 0.15.0 anova_lm; Shrout-Fleiss ICC(3,1) |
| `reference_oracle_p3/icc.icc_31` | r | 15.0 | agree | psych 2.4.1 ICC |
| `reference_oracle_p3/method_comparison.deming_intercept` | python | 6.8 | agree | SciPy 1.18.1 odr (orthogonal regression = Deming, lambda 1) |
| `reference_oracle_p3/method_comparison.deming_slope` | python | 8.7 | agree | SciPy 1.18.1 odr (orthogonal regression = Deming, lambda 1) |
| `reference_oracle_p3/nested.F_group` | python | 15.0 | agree | statsmodels 0.15.0 anova_lm of nested models, subject within group as error |
| `reference_oracle_p3/nested.F_group` | r | 14.4 | agree | R 4.3.3 aov with Error(subject) |
| `reference_oracle_p3/nested.F_subj` | python | 15.0 | agree | statsmodels 0.15.0 anova_lm of nested models |
| `reference_oracle_p3/nested.F_subj` | r | 14.5 | agree | R 4.3.3 anova(lm(y ~ g/s)) |
| `reference_oracle_p3/nested.p_group` | python | 15.0 | agree | statsmodels 0.15.0 anova_lm of nested models |
| `reference_oracle_p3/nested.p_group` | r | 14.1 | agree | R 4.3.3 aov with Error(subject) |
| `reference_oracle_p3/outlier_distances.mahal_row10` | python | 15.0 | agree | SciPy 1.18.1 spatial.distance.mahalanobis |
| `reference_oracle_p3/outlier_distances.mahal_row10` | r | 15.0 | agree | R 4.3.3 mahalanobis |
| `reference_oracle_p3/pk.auc_inf_lin` | python | 2.1 | corrected | SciPy 1.18.1 trapezoid + NumPy polyfit |
| `reference_oracle_p3/pk.auc_inf_lin` | r | 2.1 | corrected | R 4.3.3 lm |
| `reference_oracle_p3/pk.auc_last_lin` | python | 15.0 | agree | SciPy 1.18.1 trapezoid |
| `reference_oracle_p3/pk.auc_last_lin` | r | 15.0 | agree | R 4.3.3 |
| `reference_oracle_p3/pk.cl_lin` | python | 2.1 | corrected | SciPy 1.18.1 trapezoid + NumPy polyfit |
| `reference_oracle_p3/pk.cl_lin` | r | 2.1 | corrected | R 4.3.3 lm |
| `reference_oracle_p3/pk.cmax` | python | 15.0 | agree | NumPy |
| `reference_oracle_p3/pk.lambda_z` | python | 0.6 | corrected | NumPy polyfit of log concentration, last 4 points |
| `reference_oracle_p3/pk.lambda_z` | r | 0.6 | corrected | R 4.3.3 lm of log concentration |
| `reference_oracle_p3/pk.t_half` | python | 0.7 | corrected | NumPy polyfit |
| `reference_oracle_p3/pk.t_half` | r | 0.7 | corrected | R 4.3.3 lm |
| `reference_oracle_p3/pk.tmax` | python | 15.0 | agree | NumPy |
| `reference_oracle_p3/proportions.binom_p_2s` | python | 15.0 | agree | SciPy 1.18.1 binomtest |
| `reference_oracle_p3/proportions.binom_p_2s` | r | 14.7 | agree | R 4.3.3 binom.test |
| `reference_oracle_p3/proportions.cp_hi` | python | 15.0 | agree | statsmodels 0.15.0 proportion_confint(beta) |
| `reference_oracle_p3/proportions.cp_hi` | r | 15.0 | agree | R 4.3.3 binom.test |
| `reference_oracle_p3/proportions.cp_lo` | python | 15.0 | agree | statsmodels 0.15.0 proportion_confint(beta) |
| `reference_oracle_p3/proportions.cp_lo` | r | 15.0 | agree | R 4.3.3 binom.test |
| `reference_oracle_p3/proportions.p_hat` | python | 15.0 | agree | ratio |
| `reference_oracle_p3/proportions.wilson_hi` | python | 15.0 | agree | statsmodels 0.15.0 proportion_confint(wilson) |
| `reference_oracle_p3/proportions.wilson_hi` | r | 15.0 | agree | R 4.3.3 prop.test (Wilson score) |
| `reference_oracle_p3/proportions.wilson_lo` | python | 15.0 | agree | statsmodels 0.15.0 proportion_confint(wilson) |
| `reference_oracle_p3/proportions.wilson_lo` | r | 15.0 | agree | R 4.3.3 prop.test (Wilson score) |
| `reference_oracle_p3/rates.garwood_hi` | python | 15.0 | agree | SciPy 1.18.1 gamma.ppf (exact Poisson limits) |
| `reference_oracle_p3/rates.garwood_hi` | r | 15.0 | agree | R 4.3.3 poisson.test |
| `reference_oracle_p3/rates.garwood_lo` | python | 15.0 | agree | SciPy 1.18.1 gamma.ppf (exact Poisson limits) |
| `reference_oracle_p3/rates.garwood_lo` | r | 14.8 | agree | R 4.3.3 poisson.test |
| `reference_oracle_p3/rates.rate_hat` | python | 15.0 | agree | ratio |
| `reference_oracle_p3/reliability_growth.beta_mle` | python | 15.0 | agree | mpmath 50 digits root of the power-law profile score (start from SciPy minimize_scalar) |
| `reference_oracle_p3/reliability_growth.beta_unbiased` | python | 15.0 | agree | (n-2)/n times the mpmath MLE |
| `reference_oracle_p3/reliability_growth.lambda_mle` | python | 15.0 | agree | mpmath 50 digits |
| `reference_oracle_p3/reliability_growth.lambda_unbiased` | python | 15.0 | agree | (n-2)/n times the mpmath MLE |
| `reference_oracle_p3/reliability_test_plan.demo_units_c0` | python | 15.0 | agree | SciPy 1.18.1 binom.cdf search |
| `reference_oracle_p3/repeated_measures.F` | python | 15.0 | agree | statsmodels 0.15.0 AnovaRM |
| `reference_oracle_p3/repeated_measures.F` | r | 14.7 | agree | R 4.3.3 aov with Error() |
| `reference_oracle_p3/repeated_measures.gg_eps` | python | 14.8 | agree | NumPy orthonormal-contrast form |
| `reference_oracle_p3/repeated_measures.gg_eps` | r | 14.7 | agree | R 4.3.3 contr.poly contrasts of cov() |
| `reference_oracle_p3/repeated_measures.p` | python | 14.4 | agree | statsmodels 0.15.0 AnovaRM |
| `reference_oracle_p3/repeated_measures.p` | r | 14.6 | agree | R 4.3.3 aov with Error() |
| `reference_oracle_p3/survival_regression.b0` | python | 8.4 | agree | lifelines 0.30.3 WeibullAFTFitter |
| `reference_oracle_p3/survival_regression.b0` | r | 10.4 | agree | survival 3.5.8 survreg weibull |
| `reference_oracle_p3/survival_regression.b1` | python | 7.0 | agree | lifelines 0.30.3 WeibullAFTFitter |
| `reference_oracle_p3/survival_regression.b1` | r | 9.8 | agree | survival 3.5.8 survreg weibull |
| `reference_oracle_p3/survival_regression.sigma` | python | 6.4 | agree | lifelines 0.30.3 WeibullAFTFitter |
| `reference_oracle_p3/survival_regression.sigma` | r | 10.4 | agree | survival 3.5.8 survreg weibull |
| `reference_oracle_p3/survival_regression.time_ratio` | python | 7.3 | agree | lifelines 0.30.3 WeibullAFTFitter |
| `reference_oracle_p3/survival_regression.time_ratio` | r | 10.1 | agree | survival 3.5.8 survreg weibull |

## First-reference values without a second reference

`direct/convolve_full_2`, `direct/convolve_full_4`, `direct/deriv_x2_at_2`, `direct/esd_count`, `direct/fft_ifft_roundtrip_n8`, `direct/fft_parseval_prime7`, `direct/fn_autocorr_lag0`, `direct/fn_baseline_flat`, `direct/fn_circ_conv_0`, `direct/fn_circ_conv_1`, `direct/fn_compare_dsd`, `direct/fn_deconvolve_id`, `direct/fn_design_filter_dc`, `direct/fn_filter_dc_pass`, `direct/fn_find_peaks_h`, `direct/fn_find_peaks_idx`, `direct/fn_fit_peaks_ctr`, `direct/fn_fit_peaks_fwhm`, `direct/fn_hilbert_env`, `direct/fn_q_values_pi0`, `direct/fn_random_repro`, `direct/fn_smooth_ma`, `direct/fn_spectrogram_segs`, `direct/fn_spectrum_peak_hz`, `direct/fn_wavelet_perfect_rt`, `direct/fn_welch_peak_hz`, `direct/fn_xcorr_lag`, `direct/formula_arith_sqrt`, `direct/formula_item_count`, `direct/formula_pct_range`, `direct/formula_pred_roundtrip`, `direct/gen_dsd_rows`, `direct/gen_scr_rows`, `direct/gen_spd_rows`, `direct/integral_simp_x3`, `direct/integral_trap_x3`, `direct/interp_linear`, `direct/interp_spline`, `direct/mi_stacked_rows`, `direct/normal_extreme_neg`, `direct/normal_extreme_pos`, `direct/ranks_avg_40`, `direct/ranks_avg_tie`, `direct/ranks_dense_40`, `direct/ranks_first_tie`, `direct/ranks_max_tie`, `direct/ranks_min_tie`, `direct/row_exclude_mean`, `direct/row_filter_mean`, `direct/rt_ncchi2`, `direct/rt_ncf`, `direct/rt_nct`, `direct/rt_q`, `direct/tab_combine_rows`, `direct/tab_dist_euclid`, `direct/tab_dist_manhattan`, `direct/tab_join_inner`, `direct/tab_remove_dups`, `direct/tab_sort_desc`, `direct/tab_stack_rows`, `direct/tab_summarize_groups`, `direct/tab_unstack_rows`, `reference_oracle/phase2_mixed.paired_df_trt`, `reference_oracle_complete/degradation.pft_u1`, `reference_oracle_complete/degradation.pft_u2`, `reference_oracle_complete/degradation.pft_u3`, `reference_oracle_complete/degradation.pft_u4`, `reference_oracle_complete/suite27.excluded_outlier_mean`, `reference_oracle_complete/suite27.excluded_outlier_sd`, `reference_oracle_p3/auc.bailer_se`, `reference_oracle_p3/direct_p3.trend_intercept`, `reference_oracle_p3/direct_p3.trend_slope`, `reference_oracle_p3/method_comparison.pb_intercept`, `reference_oracle_p3/method_comparison.pb_slope`
