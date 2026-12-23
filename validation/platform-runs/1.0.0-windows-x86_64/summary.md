# Validation run summary

Version 1.0.0, commit `d2ad2078`, windows-x86_64, rustc 1.97.0 (2d8144b78 2026-07-07), run 2026-12-22.

**197815 recorded checks: 197815 pass, 0 fail.** Minimum LRE 0.0, median 13.97. LRE is the log relative error (about the number of matching significant digits, capped at 15); the margin is the achieved LRE less the LRE the test requires. Tests that compare a whole vector or matrix on one common scale (spectra, curves, loadings) accept elements near zero with no relative digits, so their minimum LRE can be 0 while every element is within its tolerance.

## By evidence layer

| Layer | Checks | Pass | Fail | Min LRE | Median LRE | Min margin |
|---|---:|---:|---:|---:|---:|---:|
| direct | 143 | 143 | 0 | 9.0 | 15.0 | – |
| reference agreement | 1009 | 1009 | 0 | 0.0 | 15.0 | 0.0 |
| report (display-rounded) | 254 | 254 | 0 | 0.87 | 6.49 | 0.16 |
| report (full precision) | 254 | 254 | 0 | 2.17 | 15.0 | 0.87 |
| unit and integration tests | 196155 | 196155 | 0 | 0.0 | 13.96 | 0.0 |

## By area of the validation record

A check counts in every area whose routines cite its test file.

| Area | Checks | Pass | Fail | Min LRE | Median LRE | Min margin |
|---|---:|---:|---:|---:|---:|---:|
| Additions of 2026-10-19 (roadmap §23–30 and fixes) | 86518 | 86518 | 0 | 0.0 | 13.96 | 0.0 |
| Bayesian analysis (`stat-bayes`) | 345 | 345 | 0 | 0.99 | 15.0 | 0.0 |
| Compare | 136 | 136 | 0 | 1.45 | 15.0 | 0.0 |
| Count, proportion, cost, rare-event, quantile and robust regression (Model menu, `regression-model`) | 5808 | 5808 | 0 | 3.59 | 8.02 | 0.05 |
| Describe | 76 | 76 | 0 | 3.27 | 13.0 | 0.12 |
| Design of experiments | 54 | 54 | 0 | 1.39 | 15.0 | 0.09 |
| Graph builder statistics (`stat-viz`) | 2880 | 2880 | 0 | 0.97 | 15.0 | 0.07 |
| Images (Series and Signals ▸ Images) | 46988 | 46988 | 0 | 0.0 | 13.43 | 0.0 |
| Independent black-box validation | 651 | 651 | 0 | 0.87 | 15.0 | 0.16 |
| Model | 5976 | 5976 | 0 | 3.27 | 15.0 | 0.0 |
| Model explanations (`stat_predictive::explain`, `app_model::model_explanation`) | 1214 | 1214 | 0 | 13.75 | 15.0 | 3.04 |
| Multivariate | 19115 | 19115 | 0 | 0.0 | 15.0 | 0.0 |
| NIST Statistical Reference Datasets | 976 | 976 | 0 | 3.14 | 11.12 | 0.12 |
| Probability distributions and numerical kernels (`stat-core`) | 1623 | 1623 | 0 | 11.82 | 15.0 | 0.0 |
| Quality | 766 | 766 | 0 | 3.0 | 14.53 | 0.0 |
| Statistics file import (`app_model::foreign_data`; File ▸ Open) | 757 | 757 | 0 | 7.4 | 15.0 | 0.0 |
| Text analysis | 1294 | 1294 | 0 | 0.0 | 15.0 | 0.0 |
| Time Series | 26197 | 26197 | 0 | 2.35 | 14.56 | 0.0 |

## By test file

| Test file | Checks | Pass | Fail | Min LRE | Median LRE | Min margin |
|---|---:|---:|---:|---:|---:|---:|
| blackbox-validation/01_distributions | 39 | 39 | 0 | 14.28 | 15.0 | – |
| blackbox-validation/07_direct_functions | 35 | 35 | 0 | 12.88 | 15.0 | – |
| blackbox-validation/11_signal_numerical | 11 | 11 | 0 | 15.0 | 15.0 | – |
| blackbox-validation/12_p2_noncentral_dists | 15 | 15 | 0 | 13.32 | 15.0 | – |
| blackbox-validation/24_doe | 3 | 3 | 0 | 15.0 | 15.0 | – |
| blackbox-validation/25_resamp_sig_img | 23 | 23 | 0 | 9.0 | 15.0 | – |
| blackbox-validation/26_subvariants | 1 | 1 | 0 | 15.0 | 15.0 | – |
| blackbox-validation/27_data_formulas_mi | 16 | 16 | 0 | 15.0 | 15.0 | – |
| blackbox-validation/acceptance_sampling | 2 | 2 | 0 | 4.52 | 9.76 | 2.01 |
| blackbox-validation/adaptive_splines_mars | 2 | 2 | 0 | 15.0 | 15.0 | 13.0 |
| blackbox-validation/adv_n2_onesample | 4 | 4 | 0 | 15.0 | 15.0 | 12.0 |
| blackbox-validation/adv_scale_1e100 | 4 | 4 | 0 | 6.13 | 15.0 | 3.13 |
| blackbox-validation/adv_scale_1e_100 | 4 | 4 | 0 | 6.13 | 15.0 | 3.13 |
| blackbox-validation/anom_means | 4 | 4 | 0 | 6.02 | 15.0 | 3.03 |
| blackbox-validation/anova_shifted_1e8 | 4 | 4 | 0 | 5.65 | 15.0 | 2.65 |
| blackbox-validation/anova_unbalanced_biv | 2 | 2 | 0 | 6.13 | 10.56 | 3.43 |
| blackbox-validation/anova_unbalanced_lm | 6 | 6 | 0 | 0.87 | 15.0 | 0.22 |
| blackbox-validation/attr_chart_c | 4 | 4 | 0 | 15.0 | 15.0 | 11.0 |
| blackbox-validation/attribute_agreement | 2 | 2 | 0 | 15.0 | 15.0 | 12.3 |
| blackbox-validation/attribute_capability | 4 | 4 | 0 | 4.88 | 14.42 | 1.89 |
| blackbox-validation/attribute_chart_p | 4 | 4 | 0 | 15.0 | 15.0 | 12.3 |
| blackbox-validation/attribute_gauge | 2 | 2 | 0 | 15.0 | 15.0 | 11.0 |
| blackbox-validation/auc_bailer | 4 | 4 | 0 | 4.64 | 15.0 | 1.95 |
| blackbox-validation/bayes_mean_jeffreys | 2 | 2 | 0 | 15.0 | 15.0 | 12.0 |
| blackbox-validation/bayes_prop_flat | 6 | 6 | 0 | 5.45 | 10.32 | 2.88 |
| blackbox-validation/bayes_prop_jeffreys | 2 | 2 | 0 | 5.26 | 10.13 | 2.56 |
| blackbox-validation/bayes_rate_jeffreys | 2 | 2 | 0 | 15.0 | 15.0 | 12.3 |
| blackbox-validation/bayes_two_prop_diff | 2 | 2 | 0 | 5.0 | 10.0 | 2.3 |
| blackbox-validation/bayesian_linear_model | 2 | 2 | 0 | 4.84 | 9.92 | 1.84 |
| blackbox-validation/bayesian_model_hmc | 4 | 4 | 0 | 2.47 | 2.9 | 1.37 |
| blackbox-validation/bf_onesample_jzs | 4 | 4 | 0 | 4.02 | 7.66 | 1.73 |
| blackbox-validation/bootstrap_dist | 2 | 2 | 0 | 15.0 | 15.0 | 11.0 |
| blackbox-validation/clustering_hier | 2 | 2 | 0 | 15.0 | 15.0 | 9.0 |
| blackbox-validation/clustering_kmeans | 2 | 2 | 0 | 15.0 | 15.0 | 12.0 |
| blackbox-validation/cmp_fieller | 2 | 2 | 0 | 5.73 | 10.36 | 3.03 |
| blackbox-validation/competing_risks | 2 | 2 | 0 | 5.33 | 10.16 | 2.63 |
| blackbox-validation/contingency_2x2_biv | 4 | 4 | 0 | 6.31 | 10.66 | 3.61 |
| blackbox-validation/contingency_2x2_exact | 2 | 2 | 0 | 2.85 | 8.61 | 0.16 |
| blackbox-validation/control_chart_xbar_r | 4 | 4 | 0 | 13.32 | 14.16 | 10.62 |
| blackbox-validation/correlations_3var | 4 | 4 | 0 | 4.32 | 9.71 | 1.44 |
| blackbox-validation/cox_ph_breslow | 2 | 2 | 0 | 5.24 | 10.12 | 2.55 |
| blackbox-validation/cox_ph_efron | 4 | 4 | 0 | 4.77 | 9.9 | 2.1 |
| blackbox-validation/crossover_bioeq | 6 | 6 | 0 | 4.5 | 10.57 | 1.9 |
| blackbox-validation/curve_calculus_rep | 2 | 2 | 0 | 4.73 | 9.48 | 1.74 |
| blackbox-validation/cusum_chart | 4 | 4 | 0 | 5.08 | 10.04 | 2.1 |
| blackbox-validation/design_evaluation | 2 | 2 | 0 | 15.0 | 15.0 | 9.0 |
| blackbox-validation/dose_response_probit | 4 | 4 | 0 | 5.82 | 14.78 | 3.12 |
| blackbox-validation/edge_constant | 4 | 4 | 0 | 15.0 | 15.0 | 9.0 |
| blackbox-validation/edge_missing | 4 | 4 | 0 | 15.0 | 15.0 | 9.0 |
| blackbox-validation/embedding_mds | 2 | 2 | 0 | 15.0 | 15.0 | 12.0 |
| blackbox-validation/ewma_chart | 4 | 4 | 0 | 5.08 | 15.0 | 2.09 |
| blackbox-validation/factorial_rm | 4 | 4 | 0 | 4.64 | 9.76 | 1.94 |
| blackbox-validation/gauge_linearity | 4 | 4 | 0 | 15.0 | 15.0 | 12.3 |
| blackbox-validation/gauge_repeatability | 4 | 4 | 0 | 3.88 | 9.79 | 1.21 |
| blackbox-validation/gauge_study_crossed | 4 | 4 | 0 | 14.76 | 15.0 | 12.27 |
| blackbox-validation/glm_gamma_log | 4 | 4 | 0 | 6.35 | 10.71 | 3.65 |
| blackbox-validation/glm_logistic | 10 | 10 | 0 | 5.53 | 10.63 | 2.83 |
| blackbox-validation/glm_poisson | 10 | 10 | 0 | 5.72 | 10.49 | 3.02 |
| blackbox-validation/glm_probit | 4 | 4 | 0 | 5.63 | 9.57 | 2.93 |
| blackbox-validation/goodness_of_fit_mendel | 2 | 2 | 0 | 5.07 | 10.04 | 2.38 |
| blackbox-validation/hald_best_subsets | 4 | 4 | 0 | 14.7 | 14.85 | 8.7 |
| blackbox-validation/hf_quantile_type_1 | 6 | 6 | 0 | 15.0 | 15.0 | 12.0 |
| blackbox-validation/hf_quantile_type_2 | 6 | 6 | 0 | 15.0 | 15.0 | 12.0 |
| blackbox-validation/hf_quantile_type_3 | 6 | 6 | 0 | 15.0 | 15.0 | 12.0 |
| blackbox-validation/hf_quantile_type_4 | 6 | 6 | 0 | 15.0 | 15.0 | 12.0 |
| blackbox-validation/hf_quantile_type_5 | 6 | 6 | 0 | 15.0 | 15.0 | 12.0 |
| blackbox-validation/hf_quantile_type_6 | 6 | 6 | 0 | 15.0 | 15.0 | 12.0 |
| blackbox-validation/hf_quantile_type_7 | 6 | 6 | 0 | 15.0 | 15.0 | 12.0 |
| blackbox-validation/hf_quantile_type_8 | 6 | 6 | 0 | 5.93 | 15.0 | 2.93 |
| blackbox-validation/hf_quantile_type_9 | 6 | 6 | 0 | 15.0 | 15.0 | 12.0 |
| blackbox-validation/imputation_em | 2 | 2 | 0 | 4.49 | 4.49 | 1.79 |
| blackbox-validation/intraclass_corr | 4 | 4 | 0 | 4.86 | 9.97 | 2.34 |
| blackbox-validation/item_analysis_alpha | 2 | 2 | 0 | 4.32 | 9.66 | 1.63 |
| blackbox-validation/manova_oneway | 8 | 8 | 0 | 4.72 | 10.19 | 2.03 |
| blackbox-validation/many_tests_welch | 2 | 2 | 0 | 15.0 | 15.0 | 9.0 |
| blackbox-validation/method_comparison | 8 | 8 | 0 | 5.65 | 15.0 | 2.95 |
| blackbox-validation/mi_pooled_lm | 2 | 2 | 0 | 2.17 | 2.17 | 0.87 |
| blackbox-validation/mixed_oneway_reml | 8 | 8 | 0 | 6.21 | 8.7 | 3.51 |
| blackbox-validation/mixed_paired_reml | 10 | 10 | 0 | 6.04 | 7.39 | 3.34 |
| blackbox-validation/mixture_model_quad | 8 | 8 | 0 | 15.0 | 15.0 | 12.0 |
| blackbox-validation/model_comparison | 2 | 2 | 0 | 14.42 | 14.71 | 10.42 |
| blackbox-validation/multi_vari | 4 | 4 | 0 | 15.0 | 15.0 | 9.0 |
| blackbox-validation/multiple_response | 4 | 4 | 0 | 4.0 | 5.15 | 1.06 |
| blackbox-validation/multiway_table | 2 | 2 | 0 | 15.0 | 15.0 | 9.0 |
| blackbox-validation/nested_comparison | 4 | 4 | 0 | 15.0 | 15.0 | 12.3 |
| blackbox-validation/nist_longley | 18 | 18 | 0 | 5.52 | 11.53 | 2.82 |
| blackbox-validation/nist_norris | 10 | 10 | 0 | 5.5 | 10.29 | 1.52 |
| blackbox-validation/nist_numacc_dist | 4 | 4 | 0 | 7.7 | 11.63 | 0.88 |
| blackbox-validation/nist_wampler1 | 12 | 12 | 0 | 15.0 | 15.0 | 12.0 |
| blackbox-validation/nl_exponential | 4 | 4 | 0 | 5.71 | 9.42 | 3.02 |
| blackbox-validation/nl_michaelis_menten | 4 | 4 | 0 | 5.86 | 8.55 | 3.17 |
| blackbox-validation/nominal_logistic | 6 | 6 | 0 | 5.97 | 11.04 | 3.27 |
| blackbox-validation/one_sample_t | 4 | 4 | 0 | 2.55 | 9.77 | 0.26 |
| blackbox-validation/ordinal_logistic | 6 | 6 | 0 | 5.87 | 8.17 | 3.17 |
| blackbox-validation/outlier_distances | 2 | 2 | 0 | 4.87 | 9.94 | 2.21 |
| blackbox-validation/paired_sleep | 6 | 6 | 0 | 1.94 | 14.31 | 0.23 |
| blackbox-validation/paired_sleep_stacked | 6 | 6 | 0 | 1.94 | 14.31 | 0.23 |
| blackbox-validation/pareto_chart | 4 | 4 | 0 | 15.0 | 15.0 | 9.0 |
| blackbox-validation/pca_cor_3var | 2 | 2 | 0 | 5.39 | 10.19 | 2.69 |
| blackbox-validation/pca_cov_3var | 2 | 2 | 0 | 5.93 | 10.46 | 3.23 |
| blackbox-validation/permutation_test_exact | 2 | 2 | 0 | 15.0 | 15.0 | 12.0 |
| blackbox-validation/pk_nca_linear | 10 | 10 | 0 | 4.53 | 15.0 | 1.84 |
| blackbox-validation/power_one_sample_z | 2 | 2 | 0 | 4.42 | 9.71 | 1.74 |
| blackbox-validation/power_one_sample_z_n | 2 | 2 | 0 | 15.0 | 15.0 | 9.0 |
| blackbox-validation/power_t1 | 2 | 2 | 0 | 5.11 | 10.05 | 2.43 |
| blackbox-validation/principal_coords | 2 | 2 | 0 | 15.0 | 15.0 | 9.0 |
| blackbox-validation/process_capability | 6 | 6 | 0 | 3.45 | 7.46 | 0.83 |
| blackbox-validation/proportions_one_sample | 2 | 2 | 0 | 15.0 | 15.0 | 12.3 |
| blackbox-validation/rates_one_sample | 2 | 2 | 0 | 15.0 | 15.0 | 12.3 |
| blackbox-validation/reliability_growth | 4 | 4 | 0 | 5.04 | 10.26 | 2.35 |
| blackbox-validation/reliability_test_plan | 2 | 2 | 0 | 15.0 | 15.0 | 9.0 |
| blackbox-validation/repairable_systems | 2 | 2 | 0 | 4.7 | 9.85 | 1.71 |
| blackbox-validation/report | 2 | 2 | 0 | 5.72 | 10.36 | – |
| blackbox-validation/response_surface | 2 | 2 | 0 | 15.0 | 15.0 | 11.0 |
| blackbox-validation/screening_linear | 2 | 2 | 0 | 15.0 | 15.0 | 9.0 |
| blackbox-validation/sentiment_analysis | 2 | 2 | 0 | 15.0 | 15.0 | 9.0 |
| blackbox-validation/several_responses | 2 | 2 | 0 | 15.0 | 15.0 | 11.0 |
| blackbox-validation/signal_to_noise | 2 | 2 | 0 | 4.8 | 9.9 | 2.11 |
| blackbox-validation/spectrum_peaks_rep | 2 | 2 | 0 | 15.0 | 15.0 | 9.0 |
| blackbox-validation/stratified_cmh | 6 | 6 | 0 | 5.48 | 10.49 | 2.78 |
| blackbox-validation/surv_reg_exp | 4 | 4 | 0 | 5.46 | 10.59 | 2.76 |
| blackbox-validation/survival_km_logrank | 4 | 4 | 0 | 5.45 | 15.0 | 2.76 |
| blackbox-validation/survival_regression_weib | 4 | 4 | 0 | 5.19 | 7.58 | 2.49 |
| blackbox-validation/treatment_effects_dr | 2 | 2 | 0 | 3.3 | 3.3 | 1.3 |
| blackbox-validation/trend_models_lin | 2 | 2 | 0 | 15.0 | 15.0 | 12.0 |
| blackbox-validation/ts_arima_100 | 6 | 6 | 0 | 4.34 | 6.99 | 2.04 |
| blackbox-validation/ts_decomp_add | 4 | 4 | 0 | 15.0 | 15.0 | 12.0 |
| blackbox-validation/ts_series_desc | 4 | 4 | 0 | 4.25 | 10.0 | 1.56 |
| blackbox-validation/two_sample_bivariate | 6 | 6 | 0 | 4.08 | 10.22 | 1.13 |
| blackbox-validation/two_sample_compare | 6 | 6 | 0 | 5.45 | 10.58 | 2.6 |
| blackbox-validation/warranty_returns | 2 | 2 | 0 | 15.0 | 15.0 | 11.0 |
| blackbox-validation/weibull_mle_placebo | 4 | 4 | 0 | 5.36 | 8.92 | 2.66 |
| crates/app-model/tests/foreign_files.rs | 757 | 757 | 0 | 7.4 | 15.0 | 0.0 |
| crates/app-model/tests/model_comparisons.rs | 73 | 73 | 0 | 1.37 | 6.61 | 0.43 |
| crates/app-model/tests/screening.rs | 88 | 88 | 0 | 6.89 | 14.51 | 1.16 |
| crates/stat-bayes/tests/bayes_factor_reference.rs | 28 | 28 | 0 | 2.49 | 12.75 | 0.06 |
| crates/stat-bayes/tests/nuts_simulation.rs | 317 | 317 | 0 | 0.99 | 15.0 | 0.0 |
| crates/stat-core/tests/distribution_sweep.rs | 1623 | 1623 | 0 | 11.82 | 15.0 | 0.0 |
| crates/stat-discrete/tests/negative_binomial_reference.rs | 16 | 16 | 0 | 5.92 | 7.47 | 1.94 |
| crates/stat-discrete/tests/probit_reference.rs | 232 | 232 | 0 | 5.49 | 11.39 | 1.49 |
| crates/stat-discrete/tests/regression_models_reference.rs | 5594 | 5594 | 0 | 3.59 | 7.98 | 0.05 |
| crates/stat-discrete/tests/stratified_reference.rs | 49 | 49 | 0 | 12.85 | 15.0 | 3.0 |
| crates/stat-discrete/tests/treatment_effects_reference.rs | 2192 | 2192 | 0 | 2.76 | 15.0 | 1.25 |
| crates/stat-doe/tests/published_optimal_designs.rs | 54 | 54 | 0 | 1.39 | 15.0 | 0.09 |
| crates/stat-functional/tests/reference.rs | 17888 | 17888 | 0 | 0.0 | 15.0 | 0.0 |
| crates/stat-inference/tests/bootstrap_simulation.rs | 23 | 23 | 0 | 1.45 | 15.0 | 0.0 |
| crates/stat-inference/tests/nca_reference.rs | 951 | 951 | 0 | 13.36 | 15.0 | 3.36 |
| crates/stat-inference/tests/resampling.rs | 64 | 64 | 0 | 13.45 | 15.0 | 3.0 |
| crates/stat-linear/tests/curve_fitting_reference.rs | 41 | 41 | 0 | 6.69 | 9.12 | 0.01 |
| crates/stat-linear/tests/marginal_reference.rs | 203 | 203 | 0 | 1.98 | 14.61 | 1.2 |
| crates/stat-linear/tests/method_stability_reference.rs | 66 | 66 | 0 | 3.92 | 13.51 | 0.15 |
| crates/stat-linear/tests/nonlinear_reference.rs | 183 | 183 | 0 | 8.02 | 10.45 | 0.58 |
| crates/stat-linear/tests/quantile_robust_reference.rs | 214 | 214 | 0 | 7.06 | 14.72 | 2.77 |
| crates/stat-linear/tests/spline_reference.rs | 127 | 127 | 0 | 13.14 | 15.0 | 1.04 |
| crates/stat-mixed/tests/extensions.rs | 96 | 96 | 0 | 2.48 | 7.0 | 0.14 |
| crates/stat-mixed/tests/reference.rs | 16 | 16 | 0 | 6.52 | 7.68 | 1.08 |
| crates/stat-multivariate/src/multiple_imputation/tests.rs | 646 | 646 | 0 | 1.65 | 15.0 | 0.0 |
| crates/stat-multivariate/tests/imputation_reference.rs | 468 | 468 | 0 | 9.93 | 15.0 | 2.48 |
| crates/stat-multivariate/tests/kmeans_reference.rs | 113 | 113 | 0 | 14.07 | 15.0 | 3.0 |
| crates/stat-predictive/tests/explain_reference.rs | 1214 | 1214 | 0 | 13.75 | 15.0 | 3.04 |
| crates/stat-predictive/tests/gaussian_process_reference.rs | 71 | 71 | 0 | 8.37 | 13.27 | 1.66 |
| crates/stat-predictive/tests/neural_reference.rs | 946 | 946 | 0 | 10.17 | 15.0 | 2.0 |
| crates/stat-predictive/tests/seeded_reproducibility.rs | 2462 | 2462 | 0 | 15.0 | 15.0 | 0.0 |
| crates/stat-predictive/tests/sklearn_reference.rs | 1812 | 1812 | 0 | 5.16 | 15.0 | 0.0 |
| crates/stat-quality/tests/attribute_agreement_reference.rs | 248 | 248 | 0 | 3.0 | 15.0 | 0.0 |
| crates/stat-quality/tests/gauge_reference.rs | 77 | 77 | 0 | 4.61 | 7.16 | 1.61 |
| crates/stat-quality/tests/monitoring_limits_reference.rs | 27 | 27 | 0 | 4.17 | 9.21 | 0.17 |
| crates/stat-quality/tests/pca_chart_reference.rs | 414 | 414 | 0 | 10.89 | 14.28 | 1.89 |
| crates/stat-signal/tests/curves_reference.rs | 6065 | 6065 | 0 | 0.0 | 15.0 | 0.0 |
| crates/stat-signal/tests/image2d_reference.rs | 46988 | 46988 | 0 | 0.0 | 13.43 | 0.0 |
| crates/stat-signal/tests/reference.rs | 72362 | 72362 | 0 | 0.0 | 13.84 | 0.0 |
| crates/stat-strd/tests/anova_certified.rs | 55 | 55 | 0 | 3.27 | 10.59 | 0.9 |
| crates/stat-strd/tests/nls_certified.rs | 680 | 680 | 0 | 3.14 | 10.93 | 0.64 |
| crates/stat-strd/tests/ols_certified.rs | 163 | 163 | 0 | 7.63 | 14.92 | 0.63 |
| crates/stat-strd/tests/summarize_certified.rs | 14 | 14 | 0 | 8.25 | 15.0 | 0.12 |
| crates/stat-strd/tests/univariate_certified.rs | 21 | 21 | 0 | 8.25 | 15.0 | 0.12 |
| crates/stat-strd/tests/wilkinson_quiz.rs | 43 | 43 | 0 | 15.0 | 15.0 | 3.0 |
| crates/stat-text/tests/semantic_reference.rs | 755 | 755 | 0 | 0.0 | 15.0 | 0.0 |
| crates/stat-text/tests/topic_model_reference.rs | 539 | 539 | 0 | 15.0 | 15.0 | 3.0 |
| crates/stat-timeseries/tests/arima_reference.rs | 1887 | 1887 | 0 | 2.35 | 13.31 | 0.03 |
| crates/stat-timeseries/tests/decompose_reference.rs | 12934 | 12934 | 0 | 4.05 | 11.75 | 0.0 |
| crates/stat-timeseries/tests/smoothing_reference.rs | 3899 | 3899 | 0 | 10.24 | 15.0 | 3.51 |
| crates/stat-timeseries/tests/spectral_reference.rs | 4846 | 4846 | 0 | 12.51 | 15.0 | 1.4 |
| crates/stat-timeseries/tests/transfer_reference.rs | 675 | 675 | 0 | 4.9 | 14.62 | 1.35 |
| crates/stat-timeseries/tests/trend_reference.rs | 1163 | 1163 | 0 | 6.3 | 15.0 | 1.3 |
| crates/stat-timeseries/tests/unit_root_reference.rs | 793 | 793 | 0 | 11.8 | 15.0 | 2.47 |
| crates/stat-viz/tests/smoother_reference.rs | 2880 | 2880 | 0 | 0.97 | 15.0 | 0.07 |
| validation/second-reference/python | 595 | 595 | 0 | 0.0 | 15.0 | 0.0 |
| validation/second-reference/r | 414 | 414 | 0 | 0.0 | 15.0 | 0.0 |

## Coverage of the validation record

142 of 536 routines in `docs/validation.md` cite a test file that recorded checks in this run.

| Reference kind | Routines |
|---|---:|
| Certified | 12 |
| Exact | 146 |
| Independent software | 214 |
| Property | 65 |
| Published | 48 |
| not stated | 51 |

Test files that recorded checks but are not cited in `docs/validation.md`:

- `validation/second-reference/python`
- `validation/second-reference/r`
