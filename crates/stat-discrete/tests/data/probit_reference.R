# Dose-response (probit, logit, complementary log-log) references from R:
# glm(binomial) for the fit, MASS::dose.p for effective doses with their
# delta-method standard errors, and Fieller's fiducial limits found as the
# roots of (a + b x - xi)^2 - t^2 (v11 + 2 x v12 + x^2 v22) by uniroot
# (a different route from the engine's closed-form quadratic). Writes
# probit_reference_r.json, which probit_reference.py merges. Run by
# probit_reference.py, or alone:
#   Rscript crates/stat-discrete/tests/data/probit_reference.R
library(jsonlite)
library(MASS)
args <- commandArgs(trailingOnly = FALSE)
here <- dirname(normalizePath(sub("^--file=", "", args[grep("^--file=", args)])))
# Martin's (1942) rotenone sprays, Finney (1971) ch. 3-4 (zero-dose control
# left out on the log scale), and a heterogeneous series on the same doses.
dose <- c(10.2, 7.7, 5.1, 3.8, 2.6)
cases <- list(
  list(name = "rotenone_probit", link = "probit", r = c(44, 42, 24, 16, 6)),
  list(name = "rotenone_logit", link = "logit", r = c(44, 42, 24, 16, 6)),
  list(name = "rotenone_cloglog", link = "cloglog", r = c(44, 42, 24, 16, 6)),
  list(name = "heterogeneous_probit", link = "probit", r = c(44, 30, 34, 10, 8))
)
n <- c(50, 49, 46, 48, 50)
x <- log10(dose)
out <- list()
for (cs in cases) {
  fit <- glm(cbind(cs$r, n - cs$r) ~ x, family = binomial(link = cs$link),
             control = glm.control(epsilon = 1e-13, maxit = 200))
  p_hat <- fitted(fit)
  chi2 <- sum((cs$r - n * p_hat)^2 / (n * p_hat * (1 - p_hat)))
  df <- length(dose) - 2
  het <- pchisq(chi2, df, lower.tail = FALSE) < 0.05
  h <- if (het) chi2 / df else 1
  crit <- if (het) qt(0.975, df) else qnorm(0.975)
  v <- vcov(fit) * h
  a <- coef(fit)[[1]]; b <- coef(fit)[[2]]
  eds <- list()
  for (p in c(0.1, 0.5, 0.9)) {
    dp <- dose.p(fit, p = p)
    m <- as.numeric(dp)
    se <- as.numeric(attr(dp, "SE")) * sqrt(h)
    xi <- binomial(link = cs$link)$linkfun(p)
    f <- function(z) (a + b * z - xi)^2 - crit^2 * (v[1, 1] + 2 * z * v[1, 2] + z^2 * v[2, 2])
    lo <- uniroot(f, c(m - 50, m), tol = 1e-15)$root
    hi <- uniroot(f, c(m, m + 50), tol = 1e-15)$root
    eds[[length(eds) + 1]] <- list(p = p, x = m, dose = 10^m, se = se, fiducial = c(10^lo, 10^hi),
                                   delta = c(10^(m - crit * se), 10^(m + crit * se)))
  }
  out[[cs$name]] <- list(alpha = a, beta = b, se_alpha = sqrt(vcov(fit)[1, 1]), se_beta = sqrt(vcov(fit)[2, 2]),
                         deviance = deviance(fit), chi_square = chi2, heterogeneity_applied = het, critical = crit,
                         g = crit^2 * v[2, 2] / b^2, effective_doses = eds)
}
writeLines(toJSON(list(R = as.character(getRversion()), MASS = as.character(packageVersion("MASS")), cases = out),
                  auto_unbox = TRUE, digits = I(17)), file.path(here, "probit_reference_r.json"))
