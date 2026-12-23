# R references for method comparison and shelf life, on the data of
# method_stability_reference.json (written by method_stability_reference.py):
#   * shelf life: lm, anova of nested models (equal slopes, equal
#     intercepts at alpha 0.25), predict(interval = "confidence", level =
#     0.90) for the one-sided 95% bound, and uniroot for its crossing of 95;
#   * Deming (jackknife) and Passing-Bablok with the mcr package, when it is
#     installed (install.packages("mcr"); not available in the cloud
#     containers, whose network cannot reach CRAN).
# Writes method_stability_reference_r.json beside this script:
#   Rscript crates/stat-linear/tests/data/method_stability_reference.R
library(jsonlite)
args <- commandArgs(trailingOnly = FALSE)
here <- dirname(normalizePath(sub("^--file=", "", args[grep("^--file=", args)])))
ref <- fromJSON(file.path(here, "method_stability_reference.json"), simplifyVector = TRUE)
out <- list(R = as.character(getRversion()))

st <- ref$stability
cases <- list()
for (i in seq_len(nrow(st$cases))) {
  d <- data.frame(y = st$cases$assay[[i]], time = st$time, batch = factor(st$batch))
  separate <- lm(y ~ batch * time, d)
  common <- lm(y ~ batch + time, d)
  pooled <- lm(y ~ time, d)
  a1 <- anova(common, separate)
  res <- list(slope_test = list(f = a1$F[2], p = a1$`Pr(>F)`[2], df = c(a1$Df[2], a1$Res.Df[2])))
  if (a1$`Pr(>F)`[2] < 0.25) {
    model <- separate; name <- "separate"
  } else {
    a2 <- anova(pooled, common)
    res$intercept_test <- list(f = a2$F[2], p = a2$`Pr(>F)`[2], df = c(a2$Df[2], a2$Res.Df[2]))
    if (a2$`Pr(>F)`[2] < 0.25) { model <- common; name <- "common_slope" } else { model <- pooled; name <- "pooled" }
  }
  res$model <- name
  res$df_error <- df.residual(model)
  res$rmse <- summary(model)$sigma
  lines <- list()
  for (b in c("A", "B", "C")) {
    at <- function(t) predict(model, data.frame(time = t, batch = factor(b, levels = levels(d$batch))))
    bound <- function(t) predict(model, data.frame(time = t, batch = factor(b, levels = levels(d$batch))),
                                 interval = "confidence", level = 0.90)[, "lwr"] - 95
    life <- if (bound(400) < 0) uniroot(bound, c(0, 400), tol = 1e-13)$root else NULL
    lines[[length(lines) + 1]] <- list(batch = b, intercept = unname(at(0)), slope = unname(at(1) - at(0)),
                                       shelf_life = life)
  }
  res$lines <- lines
  cases[[st$cases$name[i]]] <- res
}
out$stability <- cases

if (requireNamespace("mcr", quietly = TRUE)) {
  mc <- ref$method_comparison
  out$mcr <- as.character(packageVersion("mcr"))
  dem <- list()
  for (lam in c(1, 1.5625)) {
    # mcr's error.ratio is Var(x errors)/Var(y errors), the reciprocal of lambda.
    fit <- mcr::mcreg(mc$x, mc$y, method.reg = "Deming", error.ratio = 1 / lam, method.ci = "jackknife",
                      mref.name = "x", mtest.name = "y")
    p <- mcr::getCoefficients(fit)
    dem[[length(dem) + 1]] <- list(lambda = lam, intercept = p[1, "EST"], slope = p[2, "EST"],
                                   intercept_se = p[1, "SE"], slope_se = p[2, "SE"],
                                   intercept_limits = c(p[1, "LCI"], p[1, "UCI"]),
                                   slope_limits = c(p[2, "LCI"], p[2, "UCI"]))
  }
  out$deming <- dem
  fit <- mcr::mcreg(mc$x, mc$y, method.reg = "PaBa", method.ci = "analytical", mref.name = "x", mtest.name = "y")
  p <- mcr::getCoefficients(fit)
  out$passing_bablok <- list(intercept = p[1, "EST"], slope = p[2, "EST"],
                             intercept_limits = c(p[1, "LCI"], p[1, "UCI"]), slope_limits = c(p[2, "LCI"], p[2, "UCI"]))
}
writeLines(toJSON(out, auto_unbox = TRUE, digits = I(17), null = "null"),
           file.path(here, "method_stability_reference_r.json"))
