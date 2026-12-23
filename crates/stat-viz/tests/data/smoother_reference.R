# R part of smoother_reference.py: loess, bw.nrd0 and lm bands on the same
# data. Writes smoother_reference_r.json, which smoother_reference.py merges.
library(jsonlite)
args <- commandArgs(trailingOnly = FALSE)
here <- dirname(normalizePath(sub("^--file=", "", args[grep("^--file=", args)])))
ref <- fromJSON(file.path(here, "smoother_reference.json"), simplifyVector = TRUE)
x <- ref$x; y <- ref$y
lo <- lapply(seq_len(nrow(ref$loess)), function(i) {
  span <- ref$loess$span[i]; degree <- ref$loess$degree[i]; grid <- ref$loess$grid[[i]]
  f <- loess(y ~ x, span = span, degree = degree, family = "gaussian",
             control = loess.control(surface = "direct", statistics = "exact"))
  p <- predict(f, data.frame(x = grid), se = TRUE)
  # se.fit = residual.scale * sqrt(sum(l^2)): recover sqrt(sum l^2) at each grid point
  list(fit = as.numeric(p$fit), l_norm = as.numeric(p$se.fit / p$residual.scale),
       trace = f$trace.hat, rss = sum(residuals(f)^2))
})
pd <- ref$poly_data
po <- lapply(seq_len(nrow(ref$poly)), function(i) {
  degree <- ref$poly$degree[i]; weighted <- ref$poly$weighted[i]; level <- ref$poly$level[i]; grid <- ref$poly$grid[[i]]
  reps <- if (weighted) pd$freq else rep(1, length(pd$x))
  d <- data.frame(x = rep(pd$x, reps), y = rep(pd$y, reps), w = if (weighted) rep(pd$weight, reps) else 1)
  f <- lm(y ~ poly(x, degree, raw = TRUE), d, weights = w)
  nd <- data.frame(x = grid)
  cm <- predict(f, nd, interval = "confidence", level = level)
  pm <- predict(f, nd, interval = "prediction", level = level, weights = 1)
  s <- summary(f)
  list(fit = cm[, "fit"], mean_lo = cm[, "lwr"], mean_hi = cm[, "upr"], obs_lo = pm[, "lwr"], obs_hi = pm[, "upr"],
       r2 = s$r.squared, rmse = s$sigma, p = pf(s$fstatistic[1], s$fstatistic[2], s$fstatistic[3], lower.tail = FALSE))
})
writeLines(toJSON(list(R = as.character(getRversion()), loess = lo, poly = po, bw_nrd0 = bw.nrd0(ref$kde$values),
                       bw_nrd0_2d = c(bw.nrd0(ref$kde$x2), bw.nrd0(ref$kde$y2))),
                  auto_unbox = TRUE, digits = I(17)), file.path(here, "smoother_reference_r.json"))
