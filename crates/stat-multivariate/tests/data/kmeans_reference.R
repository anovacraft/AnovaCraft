# R's kmeans (Lloyd) on the cases of kmeans_reference.py; writes
# kmeans_reference_r.json, which kmeans_reference.py merges. Run by
# kmeans_reference.py, or alone:
#   Rscript crates/stat-multivariate/tests/data/kmeans_reference.R
library(jsonlite)
args <- commandArgs(trailingOnly = FALSE)
here <- dirname(normalizePath(sub("^--file=", "", args[grep("^--file=", args)])))
path <- file.path(here, "kmeans_reference.json")
ref <- fromJSON(path, simplifyVector = FALSE)
for (i in seq_along(ref$cases)) {
  cs <- ref$cases[[i]]
  x <- do.call(rbind, lapply(cs$points, unlist))
  rows <- unlist(cs$start_rows) + 1
  km <- kmeans(x, x[rows, , drop = FALSE], iter.max = 1000, algorithm = "Lloyd")
  ref$cases[[i]]$r <- list(centers = unname(split(km$centers, row(km$centers))), labels = as.integer(km$cluster - 1),
                           within_ss_total = km$tot.withinss, within_ss = km$withinss, iterations = km$iter)
}
out <- lapply(ref$cases, function(cs) cs$r)
writeLines(toJSON(list(R = as.character(getRversion()), cases = out), auto_unbox = TRUE, digits = I(17)),
           file.path(here, "kmeans_reference_r.json"))
