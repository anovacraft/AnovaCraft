# Multivariate

Many columns at once: outlier distances, scales, principal components and other maps, clusters, groups, curves, text and imputation of missing values.

Each entry gives what the analysis does, samples that come with a report of it (in **Sample data**), and its form's fields in the order the form shows them. Fields under a heading such as *Options* sit in a group of their own further down the form; a field shown only for some choices says when it appears. Anything the form leaves out takes the same default as the desktop app's dialog.

## Relationships

### Outlier distances

Mahalanobis, jackknifed and T² outlier distances.

*In the samples:* Flower measurements (simulated).

- **Columns**: 2 or more columns (continuous), required.
- **Plot**: one of Mahalanobis distance (the default), Jackknifed distance, Hotelling T².
- **Upper-tail probability α**: a number, starting at 0.05.

### Item analysis

Scale reliability: Cronbach's alpha and item statistics.

*In the samples:* Course evaluation (simulated).

- **Item columns**: 2 or more columns (any), required.
- **Reverse-scored items**: one or more columns (any).
- **Answers run**: one of Smallest to largest answer (the default), or *From–to* with numbers, separated by commas or spaces typed; shown when **Reverse-scored items** is filled in.

*More options:*

- **Confidence**: one of 95% (the default), 90%, 99%.

## Reduce dimensions

### Principal components

Principal component analysis with scores, loadings and biplot.

*In the samples:* Longley economy (NIST), Flower measurements (simulated).

- **Columns**: 2 or more columns (continuous), required.
- **Standardize (correlations)**: a switch, on at the start.

### Factor analysis

Exploratory factor analysis with rotation.

*In the samples:* Ability tests (simulated).

- **Columns**: 3 or more columns (continuous), required.
- **Extraction**: one of Maximum likelihood (the default), Principal axis.
- **Factors**: one of Eigenvalues above 1 (the default), or *Exactly* with a whole number of at least 1, left empty at the start typed.
- **Rotation**: one of Varimax (the default), Promax, None.

*More options:*

- **Matrix**: one of Correlations (the default), Covariances.
- **Saved scores**: one of Regression (the default), Bartlett.
- **Promax power**: a number, starting at 4; shown when **Rotation** is *Promax*.

### Correspondence analysis

Correspondence analysis of a two-way table.

*In the samples:* Customer survey (simulated).

- **Rows**: a column (nominal or ordinal), required.
- **Columns**: a column (nominal or ordinal), required.

### Dimension reduction (MDS, t-SNE, UMAP)

t-SNE and UMAP embeddings.

*In the samples:* Expression profiles (simulated).

- **Method**: one of t-SNE (the default), UMAP, Classical scaling, Metric scaling (SMACOF).
- **The columns hold**: one of Variables (the default), A distance matrix.
- **Columns**: one or more columns (continuous), required; shown when **The columns hold** is off.
- **Distance matrix columns**: 2 or more columns (continuous), required; shown when **The columns hold** is on.
- **Perplexity**: a number, starting at 30; shown when **Method** is *t-SNE*.
- **Neighbours**: a whole number of at least 2, starting at 15; shown when **Method** is *UMAP*.
- **Minimum distance**: a number, starting at 0.1; shown when **Method** is *UMAP*.
- **Colour and marker by**: a column (any).

*More options:*

- **Standardize columns**: a switch, on at the start; shown when **The columns hold** is off.
- **Dimensions**: one of 2 (the default), 1, 3.
- **Iterations**: one of Default (the default), or *Set* with a whole number of at least 1, left empty at the start typed; shown when **Method** is *t-SNE* or is *UMAP* or is *Metric scaling (SMACOF)*.
- **Random seed**: a whole number of at least 0, starting at 1; shown when **Method** is *t-SNE* or is *UMAP* or is *Metric scaling (SMACOF)*.

### Principal coordinates

Principal coordinates (classical multidimensional scaling).

*In the samples:* Town distances (invented), Shrub traits (invented).

- **Distances**: one of Measured from columns (the default), The columns are a distance matrix.
- **Distance**: one of Gower (mixed types) (the default), Euclidean, Manhattan (city block), Jaccard (presence/absence), Bray–Curtis, Hamming (count of differences), Simple matching (share of differences); shown when **Distances** is off.
- **Columns**: one or more columns (any), required; shown when **Distances** is off.
- **Distance matrix columns**: 2 or more columns (continuous), required; shown when **Distances** is on.
- **Standardize columns first**: a switch, off at the start; shown when **Distances** is off.
- **Negative eigenvalues**: one of None (the default), Lingoes (add to squared distances), Cailliez (add to distances).
- **Colour points by**: a column (any).

## Clusters

### Clustering

K-means or hierarchical clustering.

*In the samples:* Flower measurements (simulated), Cell populations (simulated).

- **Method**: one of k-means (the default), Hierarchical.
- **Distance**: one of Euclidean (the default), Manhattan (city block), Gower (mixed types), Jaccard (presence/absence), Bray–Curtis, Hamming (count of differences), Simple matching (share of differences), The columns are a distance matrix; shown when **Method** is *Hierarchical*.
- **Columns**: one or more columns (continuous), required; shown when **Method** is *k-means*.
- **Columns**: one or more columns (continuous), required; shown when **Distance** is *Euclidean* or is *The columns are a distance matrix*.
- **Columns**: one or more columns (any), required; shown when **Distance** is *Manhattan (city block)* or is *Gower (mixed types)* or is *Jaccard (presence/absence)* or is *Bray–Curtis* or is *Hamming (count of differences)* or is *Simple matching (share of differences)*.
- **Clusters**: a whole number of at least 1, starting at 3.
- **Linkage**: one of Ward (the default), Average, Complete, Single; shown when **Method** is *Hierarchical*.
- **Standardize columns**: a switch, on at the start; shown when **Method** is *k-means*.
- **Standardize columns**: a switch, on at the start; shown when **Distance** is *Euclidean* or is *Manhattan (city block)* or is *Gower (mixed types)* or is *Jaccard (presence/absence)* or is *Bray–Curtis* or is *Hamming (count of differences)* or is *Simple matching (share of differences)*.

*More options:*

- **Random seed**: a whole number of at least 0, starting at 1; shown when **Method** is *k-means*.
- **Starting centers**: a grid of numbers: as many rows as **Clusters**, a cell for each column of **Columns**; shown when **Method** is *k-means*.
- **Seeded starts too**: a switch, off at the start; shown when **Starting centers** is filled in.
- **Compare clusters up to k**: a whole number of at least 2, left empty at the start; shown when **Method** is *k-means*.
- **Reference data sets**: a whole number of at least 5, starting at 50; shown when **Compare clusters up to k** is filled in.
- **Reference data over**: one of The data range (the default), Principal components; shown when **Compare clusters up to k** is filled in.

### Gaussian mixture clustering

Gaussian mixture clustering.

*In the samples:* Cell populations (simulated).

- **Columns**: one or more columns (continuous), required.
- **Components from**: a whole number of at least 1, starting at 1.
- **Components to**: a whole number of at least 1, starting at 6.
- **Covariance structures**: any of EII — spherical, equal, VII — spherical, varying, EEI — diagonal, equal, VVI — diagonal, varying, EEE — full, equal, VVV — full, varying (EII — spherical, equal, VII — spherical, varying, EEI — diagonal, equal, VVI — diagonal, varying, EEE — full, equal, VVV — full, varying at the start).
- **Standardize columns**: a switch, off at the start.

*More options:*

- **First start from**: one of k-means (the default), Ward hierarchical clustering.
- **Starts per model**: a whole number of at least 1, starting at 5.
- **Random seed**: a whole number of at least 0, starting at 1.

### Latent class analysis

Latent class analysis of categorical items.

*In the samples:* Symptom checklist (simulated).

- **Items**: 2 or more columns (nominal or ordinal), required.
- **Classes from**: a whole number of at least 1, starting at 1.
- **Classes to**: a whole number of at least 1, starting at 5.

*More options:*

- **Random starts**: a whole number of at least 1, starting at 10.
- **Smoothing**: a number, starting at 0.
- **Random seed**: a whole number of at least 0, starting at 1.

## Groups

### Multivariate analysis of variance

Multivariate analysis of variance.

*In the samples:* Flower measurements (simulated), Plastic film (Johnson & Wichern).

- **Responses**: 2 or more columns (continuous), required.
- **Factors**: one or more columns (any), required.
- **Model effects**: the model's effects, built from **Factors** (their main effects when left alone; see [Effects](forms.md#effects)).
- **Statistic**: one of Pillai's trace (the default), Wilks' Λ, Hotelling–Lawley trace, Roy's largest root.

*More options:*

- **Contrasts**: a list of rows, each with Name, Factor, Weights.
- **Canonical plot factor**: a column (nominal or ordinal).

### Discriminant analysis

Linear and quadratic discriminant analysis.

*In the samples:* Honey origins (simulated).

- **Response**: a column (nominal or ordinal), required.
- **Predictors**: one or more columns (continuous), required.
- **Rule**: one of Linear (the default), Quadratic.
- **Prior probabilities**: one of Proportional (the default), Equal.
- **Validation**: one of None (all rows train) (the default), Hold back random rows, K-fold cross-validation, Roles from a column.
- **Role column**: a column (any), required; shown when **Validation** is *Roles from a column*.
- **Validation share**: a number, starting at 0.25; shown when **Validation** is *Hold back random rows*.
- **Test share**: a number, starting at 0; shown when **Validation** is *Hold back random rows*.
- **Folds**: a whole number of at least 2, starting at 10; shown when **Validation** is *K-fold cross-validation*.

*More options:*

- **Seed**: a whole number of at least 0, starting at 1; shown when **Validation** is *Hold back random rows* or is *K-fold cross-validation*.
- **Stratify by the response**: a switch, off at the start; shown when **Validation** is *Hold back random rows*.
- **Keep groups together**: a column (any); shown when **Validation** is *Hold back random rows*.

## Curves

### Functional data

Functional data: smoothing, registration, functional PCA.

*In the samples:* Exotherm profiles (simulated).

- **Curve identifier**: a column (any), required.
- **Time**: a column (continuous), required.
- **Value**: a column (continuous), required.
- **Factors for the scores**: one or more columns (any).
- **Basis**: one of B-splines (the default), Fourier series.
- **Basis functions**: one of Automatic (the default), or *Fixed* with a whole number of at least 1, left empty at the start typed.
- **Smoothing**: one of Smooth by GCV (the default), Fixed smoothing, No smoothing.
- **λ**: a number, starting at 1; shown when **Smoothing** is *Fixed smoothing*.
- **Landmarks**: a list of rows, each with Feature, Between, And.
- **Continuous registration**: a switch, off at the start.
- **Components**: one of Automatic (the default), or *Fixed* with a whole number of at least 1, left empty at the start typed.
- **Two-factor interactions**: a switch, off at the start.

*More options:*

- **B-spline order**: a whole number of at least 2, starting at 4; shown when **Basis** is *B-splines*.
- **Period**: one of Length of the time range (the default), or *Fixed* with a number, left empty at the start typed; shown when **Basis** is *Fourier series*.
- **Warping basis functions**: a whole number of at least 2, starting at 6; shown when **Continuous registration** is on.
- **Warping roughness penalty**: a number, starting at 0.0001; shown when **Continuous registration** is on.
- **Confidence level**: a number, starting at 0.95.

## Text

### Text exploration

Words and phrases of a text column, document–term matrix, latent semantic analysis.

*In the samples:* Espresso machine reviews (simulated).

- **Text column**: a column (any), required.
- **Leave out common words**: a switch, on at the start.
- **Combine word forms (stems)**: a switch, off at the start.
- **Keep terms in at least (documents)**: a whole number of at least 1, starting at 2.
- **Words in the cloud**: a whole number of at least 5, starting at 80.
- **Bars in the chart**: a whole number of at least 5, starting at 20.
- **Phrases of up to (words; 0 for none)**: a whole number of at least 0, starting at 3.
- **Phrases seen at least (times)**: a whole number of at least 1, starting at 2.
- **Semantic dimensions (0 for none)**: a whole number of at least 0, starting at 2.
- **Document clusters (0 for none)**: a whole number of at least 0, starting at 0.

*More options:*

- **More words to leave out**: words, separated by commas.
- **Lower-case every word**: a switch, on at the start.
- **Keep numbers as terms**: a switch, off at the start.
- **Shortest term (characters)**: a whole number of at least 1, starting at 2.
- **Most terms kept (0 for all)**: a whole number of at least 0, starting at 0.
- **Term weighting**: one of TF-IDF (the default), Log TF-IDF, Count, Log count, Binary.
- **Terms in the table**: a whole number of at least 1, starting at 100.
- **Random seed**: a whole number of at least 0, starting at 1.

### Topic model

LDA topic model of a text column.

*In the samples:* Espresso machine reviews (simulated).

- **Text column**: a column (any), required.
- **Leave out common words**: a switch, on at the start.
- **Combine word forms (stems)**: a switch, off at the start.
- **Keep terms in at least (documents)**: a whole number of at least 1, starting at 2.
- **Topics**: a whole number of at least 2, starting at 5.
- **Terms per topic**: a whole number of at least 1, starting at 8.

*More options:*

- **More words to leave out**: words, separated by commas.
- **Lower-case every word**: a switch, on at the start.
- **Keep numbers as terms**: a switch, off at the start.
- **Shortest term (characters)**: a whole number of at least 1, starting at 2.
- **Most terms kept (0 for all)**: a whole number of at least 0, starting at 0.
- **Document–topic prior α**: one of 50 ÷ topics (the default), or *Fixed* with a number, left empty at the start typed.
- **Topic–term prior β**: a number, starting at 0.1.
- **Sweeps**: a whole number of at least 50, starting at 1000.
- **Discarding the first**: a whole number of at least 0, starting at 200.
- **Random seed**: a whole number of at least 0, starting at 1.

### Sentiment scores

Lexicon sentiment scores of a text column.

*In the samples:* Espresso machine reviews (simulated).

- **Text column**: a column (any), required.
- **Reverse words after a negation**: a switch, on at the start.
- **Negation reaches (words)**: a whole number of at least 1, starting at 3; shown when **Reverse words after a negation** is on.
- **Neutral band ±**: a number, starting at 0.05.
- **Words of your own (word = valence)**: entries such as `name = 2`, separated by commas.

## Impute missing values

Missing-value imputation, single or multiple.

*In the samples:* Air quality (simulated).

- **Method**: one of Multivariate normal (EM) (the default), Low-rank SVD, Column mean, Column median, Multiple imputation: chained equations, Multiple imputation: multivariate normal.
- **Columns**: one or more columns (continuous), required; shown when **Method** is *Multivariate normal (EM)* or is *Low-rank SVD* or is *Column mean* or is *Column median* or is *Multiple imputation: multivariate normal*.
- **Columns**: one or more columns (any), required; shown when **Method** is *Multiple imputation: chained equations*.
- **Rank**: one of Choose on held-out values (the default), or *Fixed* with a whole number of at least 1, left empty at the start typed; shown when **Method** is *Low-rank SVD*.
- **Imputations**: a whole number of at least 2, starting at 20; shown when **Method** is *Multiple imputation: chained equations* or is *Multiple imputation: multivariate normal*.
- **Iterations**: a whole number of at least 1, starting at 10; shown when **Method** is *Multiple imputation: chained equations*.
- **Iterations**: a whole number of at least 1, starting at 50; shown when **Method** is *Multiple imputation: multivariate normal*.

*More options:*

- **Regularize the fit**: a switch, on at the start; shown when **Method** is *Low-rank SVD*.
- **Shrinkage λ**: a number, starting at 0; shown when **Method** is *Low-rank SVD*.
- **Standardize the columns first**: a switch, on at the start; shown when **Method** is *Low-rank SVD*.
- **Seed**: a whole number of at least 0, starting at 1; shown when **Method** is *Low-rank SVD* or is *Multiple imputation: chained equations* or is *Multiple imputation: multivariate normal*.
- **Most iterations**: a whole number of at least 1, starting at 1000; shown when **Method** is *Multivariate normal (EM)* or is *Low-rank SVD*.
- **Convergence tolerance**: a number, starting at 0.00000001; shown when **Method** is *Multivariate normal (EM)* or is *Low-rank SVD*.
- **Donors for predictive mean matching**: a whole number of at least 1, starting at 5; shown when **Method** is *Multiple imputation: chained equations*.
- **Model of each column**: for each column of **Columns**, one of Predictive mean matching, Bayesian linear regression, Logistic regression, Multinomial logit, Not imputed; shown when **Method** is *Multiple imputation: chained equations*.
- **Predictors of each column**: on or off for each pair of the columns of **Columns**; shown when **Method** is *Multiple imputation: chained equations*.
- **Visit order**: the order of the columns of **Columns**; shown when **Method** is *Multiple imputation: chained equations*.
