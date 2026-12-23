# Reference values for the zero-inflated and hurdle count models, beta
# regression, Tweedie regression and Firth logistic regression
# (stat-discrete), produced with R 4.3.3 and pscl, betareg, statmod,
# tweedie and logistf. Run from this folder:
#   Rscript regression_models_reference.R
# Writes regression_models_reference.json (data and results together).
suppressMessages({
  library(jsonlite); library(pscl); library(betareg); library(statmod)
  library(tweedie); library(logistf); library(MASS)
})
out <- list()
num <- function(v) unname(as.numeric(v))

## Zero-inflated and hurdle counts --------------------------------------
set.seed(20261218)
n <- 300
x1 <- round(runif(n, -1, 2), 3)
x2 <- rbinom(n, 1, 0.5)
mu <- exp(0.4 + 0.5 * x1 - 0.6 * x2)
pz <- plogis(-0.8 + 0.9 * x1)
y <- ifelse(runif(n) < pz, 0, rnbinom(n, size = 1.6, mu = mu))
d <- data.frame(y, x1, x2)
count_case <- function(name, data, fcount, fzero, model, dist) {
  form <- as.formula(paste(fcount, "|", fzero))
  if (model == "inflated") {
    m <- zeroinfl(form, data = data, dist = dist,
                  control = zeroinfl.control(reltol = 1e-14, maxit = 20000))
  } else {
    m <- hurdle(form, data = data, dist = dist, zero.dist = "binomial",
                control = hurdle.control(reltol = 1e-14, maxit = 20000))
  }
  s <- summary(m)$coefficients
  r <- list(name = name, model = model, dist = dist,
            count = num(s$count[, 1]), count_se = num(s$count[, 2]),
            zero = num(s$zero[, 1]), zero_se = num(s$zero[, 2]),
            loglik = as.numeric(logLik(m)), fitted = num(fitted(m)))
  if (dist == "negbin") { r$theta <- m$theta; r$se_logtheta <- m$SE.logtheta
    # Remove Log(theta) row from count table if present
    k <- length(coef(m, "count")); r$count <- r$count[1:k]; r$count_se <- r$count_se[1:k] }
  r
}
cnt <- list()
for (model in c("inflated", "hurdle")) for (dist in c("poisson", "negbin")) {
  cnt[[length(cnt) + 1]] <- count_case(paste("simulated", model, dist), d, "y ~ x1 + x2", "x1", model, dist)
}
data(bioChemists)
bc <- bioChemists
bc$fem <- as.numeric(bc$fem == "Women"); bc$mar <- as.numeric(bc$mar == "Married")
for (model in c("inflated", "hurdle")) for (dist in c("poisson", "negbin")) {
  cnt[[length(cnt) + 1]] <- count_case(paste("bioChemists", model, dist), bc,
                                       "art ~ fem + mar + kid5 + phd + ment", "fem + mar + kid5 + phd + ment", model, dist)
}
out$count_data <- list(simulated = list(y = y, x1 = x1, x2 = x2),
                       bioChemists = list(y = bc$art, x = as.matrix(bc[, c("fem", "mar", "kid5", "phd", "ment")])))
out$count <- cnt

## Beta regression ------------------------------------------------------
data(GasolineYield)
gy <- GasolineYield
bmat <- model.matrix(~ batch + temp, gy)[, -1]
beta_case <- function(name, m) {
  s <- summary(m)$coefficients
  list(name = name, mean = num(s$mean[, 1]), mean_se = num(s$mean[, 2]),
       precision = num(s$precision[, 1]), precision_se = num(s$precision[, 2]),
       loglik = as.numeric(logLik(m)), pseudo_r2 = m$pseudo.r.squared, fitted = num(fitted(m)))
}
ctl <- betareg.control(fstol = 1e-12, fsmaxit = 1000)
bt <- list()
bt[[1]] <- beta_case("GasolineYield constant", betareg(yield ~ batch + temp, data = gy, control = ctl))
bt[[2]] <- beta_case("GasolineYield variable", betareg(yield ~ batch + temp | temp, data = gy, control = ctl))
set.seed(7)
nb <- 120
bx <- round(rnorm(nb), 3)
bmu <- pnorm(-0.3 + 0.6 * bx)
by <- rbeta(nb, bmu * 15, (1 - bmu) * 15)
bt[[3]] <- beta_case("simulated probit", betareg(by ~ bx, link = "probit", control = ctl))
bt[[4]] <- beta_case("simulated cloglog", betareg(by ~ bx, link = "cloglog", control = ctl))
out$beta_data <- list(gasoline = list(y = gy$yield, x = unname(bmat), z = gy$temp),
                      simulated = list(y = by, x = bx))
out$beta <- bt

## Tweedie ----------------------------------------------------------------
set.seed(11)
nt <- 200
t1 <- round(runif(nt, 0, 2), 3); t2 <- rbinom(nt, 1, 0.4)
tmu <- exp(0.2 + 0.7 * t1 - 0.5 * t2)
ty <- round(rtweedie(nt, mu = tmu, phi = 1.4, power = 1.45), 6)
tw <- list()
for (p in c(1.3, 1.5, 1.7)) {
  m <- glm(ty ~ t1 + t2, family = tweedie(var.power = p, link.power = 0),
           control = glm.control(epsilon = 1e-14, maxit = 200))
  s <- summary(m)
  phi_ml <- optimize(function(lp) -sum(log(dtweedie(ty, mu = fitted(m), phi = exp(lp), power = p))),
                     c(-5, 5), tol = 1e-12)
  # Each term dropped: F = (D_reduced − D_full) / φ̂ (Pearson, full model).
  drop_f <- sapply(c("t1", "t2"), function(v) {
    r <- glm(as.formula(paste("ty ~", setdiff(c("t1", "t2"), v))), family = tweedie(var.power = p, link.power = 0),
             control = glm.control(epsilon = 1e-14, maxit = 200))
    (r$deviance - m$deviance) / s$dispersion
  })
  tw[[length(tw) + 1]] <- list(power = p, coef = num(coef(m)), se = num(s$coefficients[, 2]),
    dispersion = s$dispersion, deviance = m$deviance, null_deviance = m$null.deviance,
    phi_ml = exp(phi_ml$minimum), loglik = -phi_ml$objective,
    drop_f = num(drop_f), drop_p = num(pf(drop_f, 1, m$df.residual, lower.tail = FALSE)))
}
# Profile likelihood over the power.
prof <- function(p) {
  m <- glm(ty ~ t1 + t2, family = tweedie(var.power = p, link.power = 0),
           control = glm.control(epsilon = 1e-14, maxit = 200))
  -optimize(function(lp) -sum(log(dtweedie(ty, mu = fitted(m), phi = exp(lp), power = p))),
            c(-5, 5), tol = 1e-12)$objective
}
pbest <- optimize(prof, c(1.05, 1.95), maximum = TRUE, tol = 1e-8)
dens <- expand.grid(y = c(0, 0.01, 0.5, 1, 3, 10), mu = c(0.5, 2, 8), phi = c(0.3, 1.5), power = c(1.1, 1.5, 1.9))
dens$logd <- mapply(function(y, mu, phi, power) log(dtweedie(y, mu = mu, phi = phi, power = power)),
                    dens$y, dens$mu, dens$phi, dens$power)
out$tweedie_data <- list(y = ty, x1 = t1, x2 = t2)
out$tweedie <- tw
out$tweedie_profile <- list(power = pbest$maximum, loglik = pbest$objective)
out$tweedie_density <- dens

## Firth logistic -----------------------------------------------------------
data(sex2)
fl <- list()
firth_case <- function(name, m, x, y) {
  list(name = name, x = unname(x), y = y, coef = num(coef(m)), se = num(sqrt(diag(vcov(m)))),
       lower = num(m$ci.lower), upper = num(m$ci.upper), p = num(m$prob),
       loglik_pen = unname(m$loglik["full"]))
}
xs <- as.matrix(sex2[, c("age", "oc", "vic", "vicl", "vis", "dia")])
m <- logistf(case ~ age + oc + vic + vicl + vis + dia, data = sex2,
             control = logistf.control(maxit = 500, xconv = 1e-12, gconv = 1e-12),
             plcontrol = logistpl.control(maxit = 500, xconv = 1e-12))
fl[[1]] <- firth_case("sex2", m, xs, sex2$case)
# Complete separation and a three-level factor tested as a term.
set.seed(3)
nf <- 40
f1 <- round(rnorm(nf), 3)
grp <- factor(sample(c("a", "b", "c"), nf, TRUE))
fy <- as.numeric(f1 + 0.8 * (grp == "c") + rnorm(nf, 0, 1.2) > 0.2)
fy[grp == "b"] <- 0  # level b never has the event (quasi-separation)
fx <- cbind(f1, gb = as.numeric(grp == "b"), gc = as.numeric(grp == "c"))
mf <- logistf(fy ~ f1 + gb + gc, data = data.frame(fy, fx),
              control = logistf.control(maxit = 500, xconv = 1e-12, gconv = 1e-12),
              plcontrol = logistpl.control(maxit = 500, xconv = 1e-12))
fl[[2]] <- firth_case("separated", mf, fx, fy)
# Joint test of the two group columns: drop1 refits with the factor's
# coefficients fixed at zero (penalized likelihood ratio, 2 df).
mfac <- logistf(fy ~ f1 + grp, data = data.frame(fy, f1, grp),
                control = logistf.control(maxit = 500, xconv = 1e-12, gconv = 1e-12), pl = FALSE)
dt <- drop1(mfac)
print(dt)
fl[[2]]$group_chisq <- dt["grp", "ChiSq"]
fl[[2]]$group_p <- dt["grp", "P-value"]
out$firth <- fl

write_json(out, "regression_models_reference.json", digits = NA, auto_unbox = TRUE, pretty = FALSE)
cat("written\n")
