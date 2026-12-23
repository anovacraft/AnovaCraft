# Second reference for the black-box oracles, computed with R.
#
# The same quantities as blackbox_python.py, from R's own implementations, on
# the oracle inputs that blackbox_python.py exports to blackbox_inputs.json.
# Writes validation/second-reference/blackbox_r.json; compare.py then checks
# every oracle value against both second references.
#
# Run from the repository root:
#   Rscript validation/second-reference/blackbox_r.R
# Needs R >= 4.3 and the packages jsonlite, survival, MASS, nnet, lme4, psych
# (all on CRAN; mcr is optional and adds Passing-Bablok and Deming):
#   install.packages(c("jsonlite", "survival", "MASS", "nnet", "lme4", "psych", "mcr"))

suppressPackageStartupMessages({
  library(jsonlite); library(survival); library(MASS); library(nnet); library(lme4); library(psych)
})

args <- commandArgs(trailingOnly = FALSE)
script <- sub("^--file=", "", args[grep("^--file=", args)])
here <- if (length(script)) dirname(normalizePath(script)) else "validation/second-reference"
inp <- fromJSON(file.path(here, "blackbox_inputs.json"), simplifyVector = TRUE)
V <- function(name) inp[[name]]

OUT <- list()
put <- function(file, section, key, value, via) {
  value <- as.numeric(value)
  entry <- list(value = if (length(value) == 1) value else as.list(value), via = via)
  if (is.null(OUT[[file]])) OUT[[file]] <<- list()
  if (is.null(OUT[[file]][[section]])) OUT[[file]][[section]] <<- list()
  OUT[[file]][[section]][[key]] <<- entry
}
O1 <- "reference_oracle"; OC <- "reference_oracle_complete"; O3 <- "reference_oracle_p3"; D <- "direct"
RV <- paste("R", getRversion())
pv <- function(p) paste(p, packageVersion(p))

# ---------------------------------------------------------------------------
# Distributions
# ---------------------------------------------------------------------------
dist <- list(
  "normal_0_1_pdf_0" = dnorm(0), "normal_0_1_pdf_1.96" = dnorm(1.96), "normal_0_1_cdf_1.96" = pnorm(1.96),
  "normal_0_1_cdf_-6" = pnorm(-6), "normal_0_1_q_0.975" = qnorm(0.975), "normal_0_1_q_1e-12" = qnorm(1e-12),
  "normal_100_15_cdf_130" = pnorm(130, 100, 15), "normal_100_15_q_0.975" = qnorm(0.975, 100, 15),
  "t_1_pdf_2" = dt(2, 1), "t_1_cdf_1" = pt(1, 1), "t_1_q_1e-12" = qt(1e-12, 1), "t_2_cdf_2" = pt(2, 2),
  "t_2_q_0.975" = qt(0.975, 2), "t_10_pdf_1.5" = dt(1.5, 10), "t_10_cdf_2.228138851986274" = pt(2.228138851986274, 10),
  "t_10_q_0.975" = qt(0.975, 10), "chi2_1_q_0.95" = qchisq(0.95, 1), "chi2_2_cdf_4" = pchisq(4, 2),
  "chi2_2_q_0.95" = qchisq(0.95, 2), "chi2_10_q_0.95" = qchisq(0.95, 10), "f_2_2_cdf_3" = pf(3, 2, 2),
  "f_2_2_q_0.95" = qf(0.95, 2, 2), "f_4_12_cdf_3.2591667269012454" = pf(3.2591667269012454, 4, 12),
  "f_4_12_q_0.95" = qf(0.95, 4, 12), "weibull_2_10_cdf_5" = pweibull(5, 2, 10), "weibull_2_10_q_0.5" = qweibull(0.5, 2, 10),
  "beta_2_3_pdf_0.4" = dbeta(0.4, 2, 3), "beta_2_3_cdf_0.4" = pbeta(0.4, 2, 3),
  "lognormal_1_0.5_cdf_3" = plnorm(3, 1, 0.5), "lognormal_1_0.5_q_0.5" = qlnorm(0.5, 1, 0.5),
  "logistic_2_3_cdf_5" = plogis(5, 2, 3), "binom_10_0.3_pmf_3" = dbinom(3, 10, 0.3), "binom_10_0.3_cdf_3" = pbinom(3, 10, 0.3),
  "pois_4.5_pmf_4" = dpois(4, 4.5), "pois_4.5_cdf_4" = ppois(4, 4.5),
  "hyper_20_7_5_pmf_2" = dhyper(2, 7, 13, 5), "hyper_20_7_5_cdf_2" = phyper(2, 7, 13, 5))
short <- c("t_10_cdf_2.228138851986274" = "t_10_cdf_2.228", "f_4_12_cdf_3.2591667269012454" = "f_4_12_cdf_3.259")
for (k in names(dist)) {
  put(O1, "distributions", k, dist[[k]], paste(RV, "stats"))
  put(D, "01", if (k %in% names(short)) short[[k]] else k, dist[[k]], paste(RV, "stats"))
}
ph2 <- list(
  "nct_10_1.5_cdf_0" = pt(0, 10, 1.5), "nct_10_1.5_cdf_2" = pt(2, 10, 1.5), "nct_10_0_cdf_2" = pt(2, 10),
  "ncchi2_4_5_cdf_10" = pchisq(10, 4, 5), "ncf_3_12_6_cdf_3" = pf(3, 3, 12, 6), "q_2_10_cdf_3" = ptukey(3, 2, 10),
  "q_2_10_q_0.95" = qtukey(0.95, 2, 10), "q_4_12_cdf_4.19866" = ptukey(4.19866, 4, 12),
  "gamma_2_3_cdf_6" = pgamma(6, 2, scale = 3), "uniform_2_10_cdf_5" = punif(5, 2, 10), "triangular_0_10_4_cdf_4" = 0.4)
for (k in names(ph2)) {
  if (k == "triangular_0_10_4_cdf_4") next  # base R has no triangular distribution
  via <- paste(RV, if (k == "q_2_10_q_0.95") "stats qtukey (secant search)" else "stats")
  put(O1, "phase2_distributions", k, ph2[[k]], via)
  put(D, "12", k, ph2[[k]], via)
}

# ---------------------------------------------------------------------------
# Descriptive, tests, ANOVA
# ---------------------------------------------------------------------------
xq <- V("oracle.x_q")
for (t in 1:9) for (p in c(0.25, 0.5, 0.75)) {
  key <- sprintf("type_%d.q%d", t, round(100 * p))
  put(O1, "quantiles", key, quantile(xq, p, type = t, names = FALSE), paste(RV, "quantile type", t))
}
x1 <- V("oracle.x_one")
tt <- t.test(x1, mu = 10)
for (k in list(c("n", length(x1)), c("mean", mean(x1)), c("sd", sd(x1)), c("se", sd(x1) / sqrt(length(x1))),
               c("t", tt$statistic), c("df", tt$parameter), c("p_two_sided", tt$p.value),
               c("ci_low", tt$conf.int[1]), c("ci_high", tt$conf.int[2])))
  put(O1, "one_sample", k[1], as.numeric(k[2]), paste(RV, "t.test"))
ga <- V("oracle.g_a"); gb <- V("oracle.g_b")
ts_ <- t.test(ga, gb, var.equal = TRUE); tw <- t.test(ga, gb)
vals <- list(mean_a = mean(ga), mean_b = mean(gb), diff_a_minus_b = mean(ga) - mean(gb), sd_a = sd(ga), sd_b = sd(gb),
             student_t = ts_$statistic, student_df = ts_$parameter, student_p = ts_$p.value,
             welch_t = tw$statistic, welch_df = tw$parameter, welch_p = tw$p.value)
for (k in names(vals)) put(O1, "two_sample", k, vals[[k]], paste(RV, "t.test"))
d1 <- V("oracle.d1"); d2 <- V("oracle.d2"); dd <- d2 - d1
tp <- t.test(d2, d1, paired = TRUE)
vals <- list(n = length(dd), mean_diff = mean(dd), sd_diff = sd(dd), se_diff = sd(dd) / sqrt(length(dd)),
             t = tp$statistic, df = tp$parameter, p_two_sided = tp$p.value, ci_low = tp$conf.int[1], ci_high = tp$conf.int[2])
for (k in names(vals)) put(O1, "paired", k, vals[[k]], paste(RV, "t.test(paired = TRUE)"))
ag <- V("oracle.anova_g")
adf <- data.frame(g = factor(rep(names(ag), lengths(ag))), y = unlist(ag))
av <- anova(lm(y ~ g, adf)); kw <- kruskal.test(y ~ g, adf)
ssb <- av$`Sum Sq`[1]; ssw <- av$`Sum Sq`[2]; msw <- av$`Mean Sq`[2]
vals <- list(ss_between = ssb, ss_within = ssw, df_between = av$Df[1], df_within = av$Df[2], ms_between = av$`Mean Sq`[1],
             ms_within = msw, F = av$`F value`[1], p = av$`Pr(>F)`[1], eta_sq = ssb / (ssb + ssw),
             omega_sq = (ssb - 2 * msw) / (ssb + ssw + msw), kw_H = kw$statistic, kw_p = kw$p.value)
for (k in names(vals)) put(O1, "oneway_anova", k, vals[[k]], paste(RV, "anova(lm), kruskal.test"))

put_lm <- function(file, section, fit, via) {
  s <- summary(fit); rss <- sum(residuals(fit)^2); y <- model.response(model.frame(fit))
  b <- coef(fit); se <- s$coefficients[, 2]
  for (i in seq_along(b)) { put(file, section, sprintf("beta[%d]", i - 1), b[i], via); put(file, section, sprintf("se[%d]", i - 1), se[i], via) }
  put(file, section, "rss", rss, via); put(file, section, "tss", sum((y - mean(y))^2), via)
  put(file, section, "rmse", s$sigma, via); put(file, section, "r2", s$r.squared, via)
  put(file, section, "adj_r2", s$adj.r.squared, via); put(file, section, "df_res", fit$df.residual, via)
}
put_lm(O1, "nist_norris", lm(V("oracle.norris_y") ~ V("oracle.norris_x")), paste(RV, "lm (QR)"))
LX <- V("oracle.longley_X")
put_lm(O1, "nist_longley", lm(V("oracle.longley_y") ~ LX[, -1]), paste(RV, "lm (QR)"))
hd <- data.frame(y = V("oracle.hald_y"), x1 = V("oracle.hald_x1"), x2 = V("oracle.hald_x2"), x3 = V("oracle.hald_x3"), x4 = V("oracle.hald_x4"))
hf <- lm(y ~ ., hd); hs <- lm(y ~ x1 + x2, hd)
rssf <- sum(residuals(hf)^2); rsss <- sum(residuals(hs)^2)
vals <- list(full_rss = rssf, full_r2 = summary(hf)$r.squared, x1_x2_rss = rsss, x1_x2_r2 = summary(hs)$r.squared,
             x1_x2_adj_r2 = summary(hs)$adj.r.squared, x1_x2_cp = rsss / (rssf / hf$df.residual) - (13 - 2 * 3))
for (k in names(vals)) put(O1, "hald_best_subsets", k, vals[[k]], paste(RV, "lm"))
wx <- 0:20; wy <- 1 + wx + wx^2 + wx^3 + wx^4 + wx^5
wf <- lm(wy ~ wx + I(wx^2) + I(wx^3) + I(wx^4) + I(wx^5))
for (i in 1:6) put(O1, "nist_wampler1", sprintf("beta[%d]", i - 1), coef(wf)[i], paste(RV, "lm (QR)"))
put(O1, "nist_wampler1", "rss", sum(residuals(wf)^2), paste(RV, "lm (QR)"))

# ---------------------------------------------------------------------------
# GLMs and tables
# ---------------------------------------------------------------------------
gctl <- glm.control(epsilon = 1e-14, maxit = 100)
put_glm <- function(file, section, fit, via, ll = TRUE) {
  s <- summary(fit)$coefficients
  put(file, section, "beta0", s[1, 1], via); put(file, section, "beta1", s[2, 1], via)
  if (ll) {
    put(file, section, "se0", s[1, 2], via); put(file, section, "se1", s[2, 2], via)
    put(file, section, "loglik", as.numeric(logLik(fit)), via); put(file, section, "deviance", deviance(fit), via)
    put(file, section, "aic", AIC(fit), via)
  }
}
put_glm(O1, "glm_logistic", glm(V("oracle.log_y") ~ V("oracle.log_x"), binomial, control = gctl), paste(RV, "glm binomial logit"))
put_glm(O1, "glm_poisson", glm(V("oracle.pois_y") ~ V("oracle.pois_x"), poisson, control = gctl), paste(RV, "glm poisson log"))
put_glm(OC, "glm_gamma_log", glm(V("oracle_complete.gam_y") ~ V("oracle_complete.gam_x"), Gamma("log"), control = gctl), paste(RV, "glm Gamma log"), FALSE)
put_glm(OC, "glm_probit", glm(V("oracle.log_y") ~ V("oracle.log_x"), binomial("probit"), control = gctl), paste(RV, "glm binomial probit"), FALSE)

t22 <- matrix(c(12, 4, 5, 14), 2)
cs <- suppressWarnings(chisq.test(t22, correct = FALSE))
put(O1, "contingency_2x2", "pearson_chi2", cs$statistic, paste(RV, "chisq.test"))
put(O1, "contingency_2x2", "pearson_p", cs$p.value, paste(RV, "chisq.test"))
g2 <- 2 * sum(t22 * log(t22 / cs$expected))
put(O1, "contingency_2x2", "lr_g2", g2, paste(RV, "G2 from chisq.test expected counts"))
put(O1, "contingency_2x2", "lr_p", pchisq(g2, 1, lower.tail = FALSE), paste(RV, "pchisq"))
put(O1, "contingency_2x2", "fisher_p", fisher.test(t22)$p.value, paste(RV, "fisher.test"))
gof <- chisq.test(V("oracle.mendel_obs"), p = V("oracle.mendel_p"))
put(O1, "goodness_of_fit", "chi2", gof$statistic, paste(RV, "chisq.test"))
put(O1, "goodness_of_fit", "p", gof$p.value, paste(RV, "chisq.test"))
st_ <- V("oracle.strata")
arr <- array(0, c(2, 2, nrow(st_)))
for (i in seq_len(nrow(st_))) arr[, , i] <- matrix(st_[i, ], 2, byrow = TRUE)
put(O1, "stratified_cmh", "mh_odds_ratio", mantelhaen.test(arr)$estimate, paste(RV, "mantelhaen.test"))
put(O1, "stratified_cmh", "cmh_chi2_nocorr", mantelhaen.test(arr, correct = FALSE)$statistic, paste(RV, "mantelhaen.test"))
put(O1, "stratified_cmh", "cmh_chi2_corr", mantelhaen.test(arr, correct = TRUE)$statistic, paste(RV, "mantelhaen.test"))

# ---------------------------------------------------------------------------
# Multivariate
# ---------------------------------------------------------------------------
M <- cbind(V("oracle.c_x"), V("oracle.c_y"), V("oracle.c_z"))
R <- cor(M); Pi <- solve(R)
put(O1, "multivariate", "r_xy", R[1, 2], paste(RV, "cor")); put(O1, "multivariate", "r_xz", R[1, 3], paste(RV, "cor"))
put(O1, "multivariate", "r_yz", R[2, 3], paste(RV, "cor"))
put(O1, "multivariate", "partial_xy_given_z", -Pi[1, 2] / sqrt(Pi[1, 1] * Pi[2, 2]), paste(RV, "solve(cor)"))
ec <- prcomp(M, scale. = TRUE)$sdev^2; ev <- prcomp(M)$sdev^2
for (i in 1:3) { put(O1, "multivariate", sprintf("pca_cor_eig[%d]", i - 1), ec[i], paste(RV, "prcomp (SVD)"))
                 put(O1, "multivariate", sprintf("pca_cov_eig[%d]", i - 1), ev[i], paste(RV, "prcomp (SVD)")) }
it <- t(V("oracle.items"))
put(O1, "item_analysis", "cronbach_alpha", suppressMessages(psych::alpha(as.data.frame(it), warnings = FALSE))$total$raw_alpha, pv("psych"))
md <- V("oracle.manova_data")
Y <- do.call(rbind, md); grp <- factor(rep(names(md), sapply(md, nrow)))
mf <- manova(Y ~ grp)
for (k in list(c("pillai", "Pillai"), c("wilks", "Wilks"), c("hotelling_lawley", "Hotelling-Lawley"), c("roy", "Roy")))
  put(O1, "manova", k[1], summary(mf, test = k[2])$stats[1, 2], paste(RV, "summary.manova"))

# ---------------------------------------------------------------------------
# Survival
# ---------------------------------------------------------------------------
SV <- pv("survival")
mpt <- V("oracle.mp_t"); mpc <- V("oracle.mp_c"); plt <- V("oracle.pl_t")
sd_ <- data.frame(time = c(mpt, plt), event = c(1 - mpc, rep(1, length(plt))), g = c(rep(1, length(mpt)), rep(0, length(plt))))
sdf <- survdiff(Surv(time, event) ~ g, sd_)
put(O1, "survival", "logrank_chi2", sdf$chisq, paste(SV, "survdiff"))
put(O1, "survival", "logrank_p", pchisq(sdf$chisq, 1, lower.tail = FALSE), paste(SV, "survdiff"))
put(O1, "survival", "km_placebo_median", summary(survfit(Surv(plt, rep(1, length(plt))) ~ 1))$table["median"], paste(SV, "survfit"))
for (ties in c("efron", "breslow")) {
  cf <- coxph(Surv(time, event) ~ g, sd_, ties = ties, control = coxph.control(eps = 1e-12, toler.chol = 1e-15, iter.max = 100))
  put(O1, "survival", sprintf("cox_%s_beta", ties), coef(cf), paste(SV, "coxph", ties))
  put(O1, "survival", sprintf("cox_%s_hr", ties), exp(coef(cf)), paste(SV, "coxph", ties))
  put(O1, "survival", sprintf("cox_%s_se", ties), sqrt(vcov(cf)[1, 1]), paste(SV, "coxph", ties))
}
wb <- survreg(Surv(plt, rep(1, length(plt))) ~ 1, dist = "weibull", control = survreg.control(rel.tolerance = 1e-14, maxiter = 100))
put(O1, "survival", "weibull_placebo_shape", 1 / wb$scale, paste(SV, "survreg weibull"))
put(O1, "survival", "weibull_placebo_scale", exp(coef(wb)[1]), paste(SV, "survreg weibull"))
srx <- V("oracle_complete.sr_x"); srt <- V("oracle_complete.sr_t")
ex <- survreg(Surv(srt, rep(1, length(srt))) ~ srx, dist = "exponential", control = survreg.control(rel.tolerance = 1e-14))
put(OC, "surv_reg_exp", "beta0", coef(ex)[1], paste(SV, "survreg exponential"))
put(OC, "surv_reg_exp", "beta1", coef(ex)[2], paste(SV, "survreg exponential"))
put(OC, "surv_reg_exp", "time_ratio", exp(coef(ex)[2]), paste(SV, "survreg exponential"))
srx3 <- V("oracle_complete.sr_x"); srt3 <- V("oracle_complete.sr_t")
wr <- survreg(Surv(srt3, rep(1, length(srt3))) ~ srx3, dist = "weibull", control = survreg.control(rel.tolerance = 1e-14))
put(O3, "survival_regression", "b0", coef(wr)[1], paste(SV, "survreg weibull"))
put(O3, "survival_regression", "b1", coef(wr)[2], paste(SV, "survreg weibull"))
put(O3, "survival_regression", "sigma", wr$scale, paste(SV, "survreg weibull"))
put(O3, "survival_regression", "time_ratio", exp(coef(wr)[2]), paste(SV, "survreg weibull"))
crt <- c(2, 4, 5, 6, 8, 10, 12, 14, 16, 20); cre <- factor(c(0, 1, 0, 0, 0, 1, 0, 0, 1, 0) + 2 * c(0, 1, 0, 0, 0, 1, 0, 0, 1, 0) * 0, levels = 0:2)
cre <- factor(c(1, 2, 1, 0, 1, 2, 0, 1, 2, 0), levels = 0:2, labels = c("censor", "c1", "c2"))
aj <- survfit(Surv(crt, cre) ~ 1)
put(O3, "competing_risks", "cif1_at_14", summary(aj, times = 14)$pstate[, which(aj$states == "c1")], paste(SV, "survfit multi-state (Aalen-Johansen)"))

# ---------------------------------------------------------------------------
# Quality, power, Bayesian closed forms
# ---------------------------------------------------------------------------
d2n <- function(n) integrate(function(x) 1 - pnorm(x)^n - pnorm(x, lower.tail = FALSE)^n, -Inf, Inf, rel.tol = 1e-13)$value
sg <- V("oracle.spc_subgroups")
xbb <- mean(rowMeans(sg)); rbar <- mean(apply(sg, 1, function(r) diff(range(r)))); sdall <- sd(as.vector(sg))
put(O1, "quality", "xbar_center", xbb, RV)
put(O1, "quality", "xbar_ucl", xbb + 3 * rbar / (d2n(5) * sqrt(5)), paste(RV, "d2 by integrate"))
put(O1, "quality", "pp", 0.2 / (6 * sdall), RV); put(O1, "quality", "ppk", min(10.1 - xbb, xbb - 9.9) / (3 * sdall), RV)
put(O1, "quality", "cpk_rbar", min(10.1 - xbb, xbb - 9.9) / (3 * rbar / d2n(5)), paste(RV, "d2 by integrate"))
zc <- qnorm(0.975); ncp <- 0.5 * sqrt(32)
put(O1, "power", "one_sample_z_power_n32", pnorm(ncp - zc) + pnorm(-ncp - zc), paste(RV, "pnorm"))
put(OC, "power_t1", "power_n20", power.t.test(n = 20, delta = 0.5, sd = 1, type = "one.sample", strict = TRUE)$power, paste(RV, "power.t.test(strict = TRUE)"))
tq <- V("oracle_complete.tq_x"); smr <- mean(abs(diff(tq))) / d2n(2)
put(OC, "ewma_cusum", "mean", mean(tq), RV); put(OC, "ewma_cusum", "sigma_mr", smr, paste(RV, "d2 by integrate"))
put(OC, "ewma_cusum", "cusum_K", smr / 2, RV); put(OC, "ewma_cusum", "cusum_H", 5 * smr, RV)
bt <- binom.test(40, 1000)
put(OC, "attribute_capability", "cp_lo_pct", 100 * bt$conf.int[1], paste(RV, "binom.test"))
put(OC, "attribute_capability", "cp_hi_pct", 100 * bt$conf.int[2], paste(RV, "binom.test"))
ag2 <- V("oracle_complete.anom_g"); adf2 <- data.frame(g = factor(rep(seq_len(nrow(ag2)), each = ncol(ag2))), y = as.vector(t(ag2)))
af <- lm(y ~ g, adf2)
put(OC, "anom", "overall_mean", mean(adf2$y), RV); put(OC, "anom", "rmse", summary(af)$sigma, paste(RV, "lm"))
put(OC, "anom", "df", af$df.residual, paste(RV, "lm"))
c1 <- V("oracle_complete.c1_pts")
put(OC, "clustering", "cluster1_wss", kmeans(c1, matrix(colMeans(c1), 1))$tot.withinss, paste(RV, "kmeans"))
put(OC, "fieller", "ratio_a_over_b", mean(ga) / mean(gb), RV); put(OC, "fieller", "ratio_b_over_a", mean(gb) / mean(ga), RV)
put(O1, "phase2_bayesian", "prop_flat_ci_lo", qbeta(0.025, 15, 7), paste(RV, "qbeta"))
put(O1, "phase2_bayesian", "prop_flat_ci_hi", qbeta(0.975, 15, 7), paste(RV, "qbeta"))
put(O1, "phase2_bayesian", "mean_jeffreys_ci_lo", mean(x1) + qt(0.025, 9) * sd(x1) / sqrt(10), paste(RV, "qt"))
put(O1, "phase2_bayesian", "mean_jeffreys_ci_hi", mean(x1) + qt(0.975, 9) * sd(x1) / sqrt(10), paste(RV, "qt"))
jzs <- function(t, n, r) {
  v <- n - 1
  f <- function(g) (1 + n * g)^-0.5 * (1 + t^2 / ((1 + n * g) * v))^(-(v + 1) / 2) * r / sqrt(2 * pi) * g^-1.5 * exp(-r^2 / (2 * g))
  (integrate(f, 0, 1, rel.tol = 1e-13)$value + integrate(f, 1, Inf, rel.tol = 1e-13)$value) / (1 + t^2 / v)^(-(v + 1) / 2)
}
bf <- jzs(tt$statistic, 10, sqrt(0.5))
put(O1, "phase2_bayesian", "bf10_onesample", bf, paste(RV, "integrate over g"))
put(O1, "phase2_bayesian", "log_bf10_onesample", log(bf), paste(RV, "integrate over g"))
t2 <- t.test(c(10, 12), mu = 10)
put(O1, "phase2_adversarial", "n2_t", t2$statistic, paste(RV, "t.test")); put(O1, "phase2_adversarial", "n2_p", t2$p.value, paste(RV, "t.test"))

# ---------------------------------------------------------------------------
# Mixed models, nonlinear, ordinal and nominal, time series
# ---------------------------------------------------------------------------
LM4 <- pv("lme4")
mg <- V("oracle.mm_groups"); mdf <- data.frame(g = factor(rep(names(mg), lengths(mg))), y = unlist(mg))
lf <- lmer(y ~ 1 + (1 | g), mdf, REML = TRUE, control = lmerControl(optCtrl = list(xtol_abs = 1e-14, ftol_abs = 1e-14)))
vc <- as.data.frame(VarCorr(lf)); vu <- vc$vcov[1]; ve <- vc$vcov[2]
vals <- list(oneway_intercept = fixef(lf)[1], oneway_se_intercept = sqrt(vcov(lf)[1, 1]), oneway_var_group = vu,
             oneway_sd_group = sqrt(vu), oneway_var_resid = ve, oneway_sd_resid = sqrt(ve), oneway_icc = vu / (vu + ve))
for (k in names(vals)) put(O1, "phase2_mixed", k, vals[[k]], paste(LM4, "lmer REML"))
s1 <- V("oracle.sub_t1"); s2 <- V("oracle.sub_t2")
pdf_ <- data.frame(s = factor(rep(seq_along(s1), 2)), trt = factor(rep(c("T1", "T2"), each = length(s1))), y = c(s1, s2))
lp <- lmer(y ~ trt + (1 | s), pdf_, REML = TRUE, control = lmerControl(optCtrl = list(xtol_abs = 1e-14, ftol_abs = 1e-14)))
vc <- as.data.frame(VarCorr(lp)); b <- fixef(lp)[2]; se <- sqrt(vcov(lp)[2, 2])
vals <- list(paired_beta_trt = b, paired_se_trt = se, paired_t_trt = b / se, paired_F_trt = (b / se)^2,
             paired_var_subj = vc$vcov[1], paired_var_resid = vc$vcov[2])
for (k in names(vals)) put(O1, "phase2_mixed", k, vals[[k]], paste(LM4, "lmer REML"))

nctl <- nls.control(maxiter = 200)
mx <- V("oracle.mm_x"); my <- V("oracle.mm_y")
nm <- nls(my ~ v * mx / (k + mx), start = list(v = 120, k = 3), control = nctl)
sn <- summary(nm)$coefficients
vals <- list(mm_vmax = sn[1, 1], mm_km = sn[2, 1], mm_se_vmax = sn[1, 2], mm_se_km = sn[2, 2], mm_rss = deviance(nm))
for (k in names(vals)) put(O1, "phase2_nonlinear", k, vals[[k]], paste(RV, "nls (Gauss-Newton)"))
exx <- V("oracle.exp_x"); exy <- V("oracle.exp_y")
ne <- nls(exy ~ a * exp(b * exx), start = list(a = 2, b = 0.4), control = nctl)
put(O1, "phase2_nonlinear", "exp_a", coef(ne)[1], paste(RV, "nls")); put(O1, "phase2_nonlinear", "exp_b", coef(ne)[2], paste(RV, "nls"))
put(O1, "phase2_nonlinear", "exp_rss", deviance(ne), paste(RV, "nls"))

ox <- V("oracle.ord_x"); oy <- V("oracle.ord_y")
po <- polr(factor(oy, ordered = TRUE) ~ ox, method = "logistic", Hess = TRUE, control = list(reltol = 1e-15, maxit = 1000))
put(O1, "phase2_ordinal_nominal", "ord_alpha0", po$zeta[1], paste(pv("MASS"), "polr"))
put(O1, "phase2_ordinal_nominal", "ord_alpha1", po$zeta[2], paste(pv("MASS"), "polr"))
put(O1, "phase2_ordinal_nominal", "ord_beta", coef(po)[1], paste(pv("MASS"), "polr"))
put(O1, "phase2_ordinal_nominal", "ord_se_beta", sqrt(vcov(po)[1, 1]), paste(pv("MASS"), "polr"))
put(O1, "phase2_ordinal_nominal", "ord_loglik", as.numeric(logLik(po)), paste(pv("MASS"), "polr"))
put(O1, "phase2_ordinal_nominal", "ord_aic", AIC(po), paste(pv("MASS"), "polr"))
mn <- multinom(factor(oy) ~ ox, trace = FALSE, reltol = 1e-15, maxit = 1000, Hess = TRUE)
cm <- coef(mn); sem <- sqrt(diag(solve(mn$Hessian)))
put(O1, "phase2_ordinal_nominal", "nom_b0_B", cm[1, 1], paste(pv("nnet"), "multinom")); put(O1, "phase2_ordinal_nominal", "nom_b1_B", cm[1, 2], paste(pv("nnet"), "multinom"))
put(O1, "phase2_ordinal_nominal", "nom_b0_C", cm[2, 1], paste(pv("nnet"), "multinom")); put(O1, "phase2_ordinal_nominal", "nom_b1_C", cm[2, 2], paste(pv("nnet"), "multinom"))
put(O1, "phase2_ordinal_nominal", "nom_se_b1_B", sem[2], paste(pv("nnet"), "multinom")); put(O1, "phase2_ordinal_nominal", "nom_se_b1_C", sem[4], paste(pv("nnet"), "multinom"))
put(O1, "phase2_ordinal_nominal", "nom_loglik", as.numeric(logLik(mn)), paste(pv("nnet"), "multinom"))
put(O1, "phase2_ordinal_nominal", "nom_aic", AIC(mn), paste(pv("nnet"), "multinom"))

ts_ <- V("oracle.ts_ar")
ac <- acf(ts_, lag.max = 4, plot = FALSE)$acf
for (i in 1:3) put(O1, "phase2_timeseries", sprintf("acf%d", i), ac[i + 1], paste(RV, "acf"))
put(O1, "phase2_timeseries", "ljung_box_q4", Box.test(ts_, 4, "Ljung-Box")$statistic, paste(RV, "Box.test"))
ar1 <- arima(ts_, c(1, 0, 0), method = "ML", optim.control = list(reltol = 1e-15, maxit = 1000))
put(O1, "phase2_timeseries", "ar1_phi", coef(ar1)[1], paste(RV, "arima ML (Kalman)"))
put(O1, "phase2_timeseries", "ar1_mu", coef(ar1)[2], paste(RV, "arima ML (Kalman)"))
put(O1, "phase2_timeseries", "ar1_sigma2", ar1$sigma2, paste(RV, "arima ML (Kalman)"))
put(O1, "phase2_timeseries", "ar1_loglik", ar1$loglik, paste(RV, "arima ML (Kalman)"))
put(O1, "phase2_timeseries", "ar1_forecast_1", predict(ar1, 1)$pred[1], paste(RV, "arima ML (Kalman)"))
yd <- 10 + 0.5 * (0:15) + rep(c(-2, 1, 3, -2), 4)
put(O1, "phase2_timeseries", "decomp_seasonal", decompose(ts(yd, frequency = 4))$figure, paste(RV, "decompose"))

# ---------------------------------------------------------------------------
# reference_oracle_p3
# ---------------------------------------------------------------------------
bp <- binom.test(14, 20)
put(O3, "proportions", "binom_p_2s", bp$p.value, paste(RV, "binom.test"))
put(O3, "proportions", "cp_lo", bp$conf.int[1], paste(RV, "binom.test")); put(O3, "proportions", "cp_hi", bp$conf.int[2], paste(RV, "binom.test"))
wl <- prop.test(14, 20, correct = FALSE)$conf.int
put(O3, "proportions", "wilson_lo", wl[1], paste(RV, "prop.test (Wilson score)")); put(O3, "proportions", "wilson_hi", wl[2], paste(RV, "prop.test (Wilson score)"))
pt_ <- poisson.test(25, 10)$conf.int
put(O3, "rates", "garwood_lo", pt_[1], paste(RV, "poisson.test")); put(O3, "rates", "garwood_hi", pt_[2], paste(RV, "poisson.test"))
rt <- V("oracle_p3.seq_rt"); tr <- V("oracle_p3.seq_tr")
cdf_ <- data.frame(subj = factor(c(rep(paste0("rt", 1:6), 2), rep(paste0("tr", 1:6), 2))),
                   per = factor(c(rep(1, 6), rep(2, 6), rep(1, 6), rep(2, 6))),
                   trt = factor(c(rep("R", 6), rep("T", 6), rep("T", 6), rep("R", 6)), levels = c("R", "T")),
                   y = c(rt[, 1], rt[, 2], tr[, 1], tr[, 2]))
cf <- lm(log(y) ~ subj + per + trt, cdf_); est <- coef(cf)["trtT"]; se <- summary(cf)$coefficients["trtT", 2]
q90 <- qt(0.95, cf$df.residual)
vals <- list(gmr = exp(est), diff_log = est, se_diff = se, df = cf$df.residual, ci90_lo = exp(est - q90 * se), ci90_hi = exp(est + q90 * se))
for (k in names(vals)) put(O3, "crossover", k, vals[[k]], paste(RV, "lm log y ~ subject + period + treatment"))
rm_ <- V("oracle_p3.rm_mat")
rdf <- data.frame(s = factor(rep(1:8, 3)), c = factor(rep(1:3, each = 8)), y = as.vector(rm_))
ra <- summary(aov(y ~ c + Error(s / c), rdf))[["Error: s:c"]][[1]]
put(O3, "repeated_measures", "F", ra$`F value`[1], paste(RV, "aov with Error()"))
put(O3, "repeated_measures", "p", ra$`Pr(>F)`[1], paste(RV, "aov with Error()"))
# Greenhouse-Geisser epsilon from orthonormal polynomial contrasts (Box 1954)
Cp <- contr.poly(3); Sc <- t(Cp) %*% cov(rm_) %*% Cp
put(O3, "repeated_measures", "gg_eps", sum(diag(Sc))^2 / (2 * sum(Sc * Sc)), paste(RV, "contr.poly contrasts of cov()"))
ns_ <- V("oracle_p3.nest")
ndf <- data.frame(g = factor(rep(names(ns_), each = 9)), s = factor(rep(1:6, each = 3)),
                  y = unlist(lapply(ns_, function(m) as.vector(t(m)))))
na <- summary(aov(y ~ g + Error(s), ndf))
put(O3, "nested", "F_group", na[["Error: s"]][[1]]$`F value`[1], paste(RV, "aov with Error(subject)"))
put(O3, "nested", "p_group", na[["Error: s"]][[1]]$`Pr(>F)`[1], paste(RV, "aov with Error(subject)"))
nf <- anova(lm(y ~ g / s, ndf))
put(O3, "nested", "F_subj", nf$`F value`[2], paste(RV, "anova(lm(y ~ g/s))"))
if (requireNamespace("mcr", quietly = TRUE)) {
  mcx <- V("oracle_p3.mc_x"); mcy <- V("oracle_p3.mc_y")
  dm <- mcr::mcreg(mcx, mcy, method.reg = "Deming", error.ratio = 1, method.ci = "analytical")
  pb <- mcr::mcreg(mcx, mcy, method.reg = "PaBa", method.ci = "analytical")
  put(O3, "method_comparison", "deming_slope", dm@para["Slope", "EST"], paste(pv("mcr"), "mcreg Deming"))
  put(O3, "method_comparison", "deming_intercept", dm@para["Intercept", "EST"], paste(pv("mcr"), "mcreg Deming"))
  put(O3, "method_comparison", "pb_slope", pb@para["Slope", "EST"], paste(pv("mcr"), "mcreg Passing-Bablok"))
  put(O3, "method_comparison", "pb_intercept", pb@para["Intercept", "EST"], paste(pv("mcr"), "mcreg Passing-Bablok"))
}
dr <- data.frame(x = log10(V("oracle_p3.dr_dose")), r = V("oracle_p3.dr_r"), n = V("oracle_p3.dr_n"))
pg <- glm(cbind(r, n - r) ~ x, binomial("probit"), dr, control = gctl)
put(O3, "dose_response", "probit_intercept", coef(pg)[1], paste(RV, "glm binomial probit"))
put(O3, "dose_response", "probit_slope", coef(pg)[2], paste(RV, "glm binomial probit"))
put(O3, "dose_response", "ed50", 10^(-coef(pg)[1] / coef(pg)[2]), paste(RV, "glm binomial probit"))
pkt <- V("oracle_p3.pk_t"); pkc <- V("oracle_p3.pk_c"); auc <- sum(diff(pkt) * (head(pkc, -1) + tail(pkc, -1)) / 2)
lz <- -coef(lm(log(pkc[5:8]) ~ pkt[5:8]))[2]
put(O3, "pk", "auc_last_lin", auc, RV); put(O3, "pk", "lambda_z", lz, paste(RV, "lm of log concentration"))
put(O3, "pk", "t_half", log(2) / lz, paste(RV, "lm")); put(O3, "pk", "auc_inf_lin", auc + pkc[8] / lz, paste(RV, "lm"))
put(O3, "pk", "cl_lin", 100 / (auc + pkc[8] / lz), paste(RV, "lm"))
put(O3, "acceptance_sampling", "pa_at_0.02", pbinom(2, 50, 0.02), paste(RV, "pbinom"))
grr <- V("oracle_p3.grr_data")  # [operator][part][replicate]
gdf <- expand.grid(rep = 1:2, part = 1:5, op = 1:2)
gdf$y <- mapply(function(r, p, o) grr[o, p, r], gdf$rep, gdf$part, gdf$op)
gdf$part <- factor(gdf$part); gdf$op <- factor(gdf$op)
ga_ <- anova(lm(y ~ part * op, gdf)); ms <- setNames(ga_$`Mean Sq`, rownames(ga_))
put(O3, "gauge_rr", "var_repeat_unpooled", ms["Residuals"], paste(RV, "anova, expected mean squares"))
put(O3, "gauge_rr", "var_op_unpooled", max(0, (ms["op"] - ms["part:op"]) / 10), paste(RV, "anova, expected mean squares"))
put(O3, "gauge_rr", "var_part_unpooled", max(0, (ms["part"] - ms["part:op"]) / 4), paste(RV, "anova, expected mean squares"))
gb_ <- anova(lm(y ~ part + op, gdf)); ms2 <- setNames(gb_$`Mean Sq`, rownames(gb_))
put(O3, "gauge_rr", "var_repeat_pooled", ms2["Residuals"], paste(RV, "anova, additive model"))
put(O3, "gauge_rr", "var_op_pooled", max(0, (ms2["op"] - ms2["Residuals"]) / 10), paste(RV, "anova, additive model"))
put(O3, "gauge_rr", "var_part_pooled", max(0, (ms2["part"] - ms2["Residuals"]) / 4), paste(RV, "anova, additive model"))
gl <- lm(V("oracle_p3.gl_bias") ~ V("oracle_p3.gl_ref"))
put(O3, "gauge_linearity", "slope", coef(gl)[2], paste(RV, "lm")); put(O3, "gauge_linearity", "intercept", coef(gl)[1], paste(RV, "lm"))
ck <- psych::cohen.kappa(matrix(c(9, 2, 1, 8), 2))
put(O3, "attribute_agreement", "kappa", ck$kappa, paste(pv("psych"), "cohen.kappa"))
ic <- psych::ICC(V("oracle_p3.icc_mat"), lmer = FALSE)$results
put(O3, "icc", "icc_21", ic$ICC[ic$type == "ICC2"], paste(pv("psych"), "ICC"))
put(O3, "icc", "icc_31", ic$ICC[ic$type == "ICC3"], paste(pv("psych"), "ICC"))
fl <- lm(log(V("oracle_p3.fat_n")) ~ log(V("oracle_p3.fat_s")))
put(O3, "fatigue", "basquin_intercept", coef(fl)[1], paste(RV, "lm on logs")); put(O3, "fatigue", "basquin_slope", coef(fl)[2], paste(RV, "lm on logs"))
ca <- suppressWarnings(chisq.test(V("oracle_p3.ca_tab"), correct = FALSE))
put(O3, "correspondence", "chi2", ca$statistic, paste(RV, "chisq.test"))
put(O3, "correspondence", "total_inertia", ca$statistic / sum(V("oracle_p3.ca_tab")), paste(RV, "chisq.test"))
od <- cbind(V("oracle_p3.od_x"), V("oracle_p3.od_y"))
put(O3, "outlier_distances", "mahal_row10", sqrt(mahalanobis(od, colMeans(od), cov(od))[10]), paste(RV, "mahalanobis"))
x1r <- c(-1, 1, -1, 1, -1.5, 1.5, 0, 0, 0, 0, 0); x2r <- c(-1, -1, 1, 1, 0, 0, -1.5, 1.5, 0, 0, 0)
yr <- 10 - (x1r - 1)^2 - 2 * (x2r + 0.5)^2
rf <- lm(yr ~ x1r + x2r + I(x1r^2) + I(x2r^2) + x1r:x2r); bq <- coef(rf)
Bm <- matrix(c(bq[4], bq[6] / 2, bq[6] / 2, bq[5]), 2); xs <- solve(-2 * Bm, bq[2:3])
put(O3, "doe", "rsm_opt_x1", xs[1], paste(RV, "lm quadratic, stationary point")); put(O3, "doe", "rsm_opt_x2", xs[2], paste(RV, "lm quadratic, stationary point"))
put(O3, "doe", "rsm_opt_y", predict(rf, data.frame(x1r = xs[1], x2r = xs[2])), paste(RV, "lm quadratic"))
m1 <- c(1, 0, 0, .5, .5, 0, 1/3, .6, .2, .2); m2 <- c(0, 1, 0, .5, 0, .5, 1/3, .2, .6, .2); m3 <- c(0, 0, 1, 0, .5, .5, 1/3, .2, .2, .6)
mfit <- lm(I(10 * m1 + 20 * m2 + 30 * m3 + 12 * m1 * m2) ~ 0 + m1 + m2 + m3 + m1:m2 + m1:m3 + m2:m3)
for (k in list(c("mix_b1", 1), c("mix_b2", 2), c("mix_b3", 3), c("mix_b12", 4)))
  put(O3, "doe", k[1], coef(mfit)[as.integer(k[2])], paste(RV, "lm Scheffe quadratic"))
fa <- rep(c(-1, 1), 4); fb <- rep(c(-1, -1, 1, 1), 2); fc <- rep(c(-1, 1), each = 4)
ff <- lm(I(20 + 2 * fa - 3 * fb + fc + 1.5 * fa * fb) ~ fa * fb * fc)
put(O3, "doe", "fact_eff_A", 2 * coef(ff)["fa"], paste(RV, "lm, effect = 2 x coefficient"))
put(O3, "doe", "fact_eff_B", 2 * coef(ff)["fb"], paste(RV, "lm, effect = 2 x coefficient"))
put(O3, "doe", "fact_eff_C", 2 * coef(ff)["fc"], paste(RV, "lm, effect = 2 x coefficient"))
put(O3, "doe", "fact_eff_AB", 2 * coef(ff)["fa:fb"], paste(RV, "lm, effect = 2 x coefficient"))
ppv <- c(0.001, 0.01, 0.04, 0.20, 0.60, 0.80, 0.90, 0.95)
put(O3, "direct_p3", "q_val_0", p.adjust(ppv, "BH")[1] * mean(ppv > 0.5) / 0.5, paste(RV, "p.adjust(BH) times pi0"))
put(O3, "direct_p3", "noise_level_mad3", mad(diff(c(0, 1, 0, 2, 0, 3, 0, 4, 0, 5)), constant = 1 / qnorm(0.75)) / sqrt(2), paste(RV, "mad"))

# Expected values typed into the black-box script
pvv <- c(0.001, 0.01, 0.04, 0.05, 0.20, 0.80)
put(D, "07", "padj_bonf_0", p.adjust(pvv, "bonferroni")[1], paste(RV, "p.adjust")); put(D, "07", "padj_bonf_4", p.adjust(pvv, "bonferroni")[5], paste(RV, "p.adjust"))
put(D, "07", "padj_holm_1", p.adjust(pvv, "holm")[2], paste(RV, "p.adjust")); put(D, "07", "padj_hoch_2", p.adjust(pvv, "hochberg")[3], paste(RV, "p.adjust"))
put(D, "07", "padj_bh_2", p.adjust(pvv, "BH")[3], paste(RV, "p.adjust")); put(D, "07", "padj_by_0", p.adjust(pvv, "BY")[1], paste(RV, "p.adjust"))
fs <- -2 * sum(log(pvv))
put(D, "07", "combine_fisher_stat", fs, RV); put(D, "07", "combine_fisher_p", pchisq(fs, 12, lower.tail = FALSE), paste(RV, "pchisq"))
w <- c(1, 2, 1, 1, 2, 1); z <- sum(w * qnorm(pvv, lower.tail = FALSE)) / sqrt(sum(w^2))
put(D, "07", "combine_stouffer_z", z, paste(RV, "qnorm")); put(D, "07", "combine_stouffer_p", pnorm(z, lower.tail = FALSE), paste(RV, "pnorm"))
xo <- c(10.1, 10.3, 10.2, 10.4, 10.0, 10.2, 10.3, 10.1, 10.2, 14.5); n <- length(xo)
G <- max(abs(xo - mean(xo))) / sd(xo); tg <- sqrt(n * (n - 2) * G^2 / ((n - 1)^2 - n * G^2))
put(D, "07", "grubbs_G", G, RV); put(D, "07", "grubbs_p", min(1, 2 * n * pt(tg, n - 2, lower.tail = FALSE)), paste(RV, "pt (Bonferroni form)"))
put(D, "07", "tol_df_conf", pbeta(0.90, 29, 2, lower.tail = FALSE), paste(RV, "pbeta (Wilks)"))
mtab <- table(c(rep("A", 4), rep("B", 5), rep("C", 6)), c(c(12, 14, 13, 15), c(18, 20, 19, 21, 17), c(14, 16, 15, 17, 15, 13)) > 15)
put(D, "07", "median_test_chi2", suppressWarnings(chisq.test(mtab, correct = FALSE))$statistic, paste(RV, "chisq.test on above/at-or-below median"))
fx <- 2 * cos(2 * pi * 2 * (0:7) / 8) / 2
put(D, "11", "fft_cos_k2_re", Re(fft(fx))[3], paste(RV, "fft"))

tools <- list(R = as.character(getRversion()))
for (p in c("survival", "MASS", "nnet", "lme4", "psych", "jsonlite", "mcr")) if (requireNamespace(p, quietly = TRUE)) tools[[p]] <- as.character(packageVersion(p))
writeLines(toJSON(list(tools = tools, values = OUT), auto_unbox = TRUE, digits = NA, pretty = TRUE), file.path(here, "blackbox_r.json"))
cat("Wrote", file.path(here, "blackbox_r.json"), "\n")
