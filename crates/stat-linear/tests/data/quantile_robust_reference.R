# Reference values for quantile regression (quantreg 5.97: rq with the
# Barrodale-Roberts simplex, summary.rq with se = "nid") and robust
# M-estimation (MASS 7.3: rlm with Huber and bisquare psi, summary.rlm),
# R 4.3.3. Run from this folder: Rscript quantile_robust_reference.R
suppressMessages({ library(jsonlite); library(quantreg); library(MASS) })
num <- function(v) unname(as.numeric(v))
rho <- function(u, tau) u * (tau - (u < 0))
out <- list()
data(engel)
qcase <- function(name, x, y, taus) {
  lapply(taus, function(tau) {
    m <- rq(y ~ x, tau = tau, method = "br")
    s <- summary(m, se = "nid")
    list(name = name, tau = tau, coef = num(coef(m)), se = num(s$coefficients[, 2]),
         t = num(s$coefficients[, 3]), p = num(s$coefficients[, 4]),
         objective = sum(rho(resid(m), tau)),
         null_objective = sum(rho(resid(rq(y ~ 1, tau = tau)), tau)))
  })
}
out$engel <- list(x = engel$income, y = engel$foodexp)
out$quantile <- c(qcase("engel", engel$income, engel$foodexp, c(0.1, 0.25, 0.5, 0.75, 0.9)))
sx <- as.matrix(stackloss[, 1:3])
out$stackloss <- list(x = unname(sx), y = stackloss$stack.loss)
# stackloss has many ties; keep quantiles with unique solutions.
out$quantile_stackloss <- qcase("stackloss", sx, stackloss$stack.loss, c(0.25, 0.75))
set.seed(5)
n <- 400
q1 <- round(rnorm(n), 4); q2 <- round(runif(n), 4)
qy <- round(1 + 2 * q1 - q2 + (1 + q2) * rnorm(n), 5)
out$simulated <- list(x = cbind(q1, q2), y = qy)
out$quantile_simulated <- qcase("simulated", cbind(q1, q2), qy, c(0.05, 0.5, 0.95))
# Robust regression.
rcase <- function(name, x, y, psi, init = "ls") {
  m <- rlm(x, y, psi = psi, acc = 1e-13, maxit = 1000, init = init)
  s <- summary(m)
  list(name = name, coef = num(coef(m)), se = num(s$coefficients[, 2]), scale = m$s, weights = num(m$w))
}
X1 <- cbind(1, sx)
h1 <- rlm(X1, stackloss$stack.loss, psi = psi.huber, acc = 1e-13, maxit = 1000)
out$robust <- list(
  rcase("stackloss huber", X1, stackloss$stack.loss, psi.huber),
  rcase("stackloss bisquare", X1, stackloss$stack.loss, psi.bisquare, init = coef(h1)))
data(phones)
X2 <- cbind(1, phones$year)
h2 <- rlm(X2, phones$calls, psi = psi.huber, acc = 1e-13, maxit = 1000)
out$phones <- list(x = phones$year, y = phones$calls)
out$robust <- c(out$robust, list(
  rcase("phones huber", X2, phones$calls, psi.huber),
  rcase("phones bisquare", X2, phones$calls, psi.bisquare, init = coef(h2))))
write_json(out, "quantile_robust_reference.json", digits = NA, auto_unbox = TRUE)
cat("written\n")
