# Model: count, proportion, cost, rare-event, quantile and robust regression

Six menu items open one dialog for eleven models that a linear model or an
ordinary generalized linear model does not cover well:

| Menu item | Models | For |
|---|---|---|
| Model ▸ Generalized, nonlinear and mixed ▸ Count regression (overdispersed, extra zeros)… | negative binomial; zero-inflated Poisson and negative binomial; hurdle Poisson and negative binomial | counts that vary more than a Poisson model allows, or have more zeros than it expects |
| Model ▸ Generalized, nonlinear and mixed ▸ Beta regression… | beta regression | rates and proportions strictly between 0 and 1 |
| Model ▸ Generalized, nonlinear and mixed ▸ Tweedie regression… | Tweedie (compound Poisson–gamma) | non-negative amounts with exact zeros, such as claim costs or rainfall |
| Model ▸ Generalized, nonlinear and mixed ▸ Firth logistic regression… | Firth's bias-reduced logistic regression | yes/no responses with few events or perfect separation |
| Model ▸ Linear models ▸ Quantile regression… | linear quantile regression | the median or other quantiles of the response |
| Model ▸ Linear models ▸ Robust regression… | Huber and bisquare M-estimation | a linear model that resists outlying responses |

The samples in File ▸ Open sample ▸ Counts, rates and robust fits show each
one: *Doctor visits* (negative binomial), *Fishing trips* (zero-inflated
negative binomial), *School pass rates* (beta), *Storm damage* (Tweedie),
*Surgical complications* (Firth), *Food spending* (quantile) and *Sensor
calibration* (robust).

## The dialog

![The Count regression dialog on the Fishing trips sample, as it first opens](../images/count-regression-dialog.png)

- **Model** (count and robust regression): the model, with a line on when to
  use it.
- **Response:** a numeric column (Firth: any column with exactly two values,
  with an **Event** choice saying which value is modelled).
- **Predictors:** continuous or categorical columns; categorical ones are
  coded with their first level as the reference.
- **Predictors of an excess zero** (zero-inflated) or **Predictors of zero or
  not** (hurdle): the zero part's predictors, every predictor at first.
- **Link** (beta): logit (the default), probit or complementary log-log for
  the mean; **Predictors of the precision**: none for a constant precision.
- **Variance power** (Tweedie): fixed (1.5 at first) or estimated.
- **Quantiles** (quantile): between 0 and 1, comma separated, up to nine.
- **More options:** two-factor interactions, the robust **Tuning constant**
  (1.345 for Huber, 4.685 for bisquare, each 95% efficient for normal errors)
  and the **Confidence level** (95%).

Edit analysis… in a report's ⋯ Options menu reopens the dialog filled in.

## The report

Every report has a *Model Summary*, an *Effect Pareto*, *Parameter
Estimates* with standard errors, tests and confidence intervals, a table of
effect tests (each term removed in turn), a *Fitted Curve* (one continuous
predictor) or *Observed vs Fitted* plot, a residual plot and the *Prediction
Formula*. ⋯ Options adds the Response Explorer and the 3-D surface profiler
and saves predicted values or the prediction formula as a column.

### Negative binomial regression

The log of the mean is linear in the predictors and the variance is
μ + μ²/θ. The summary gives θ with its standard error, AIC and BIC and a
likelihood-ratio test of overdispersion against the Poisson model (θ → ∞, a
boundary test: half the χ²₁ tail). Effect tests are likelihood-ratio tests.
*Observed and Expected Count Frequencies* compares the number of rows with
each count with the number the model expects, and *Comparison with Simpler
Count Models* lists the AIC of the Poisson and negative binomial fits beside
it.

### Zero-inflated and hurdle models

![The Fishing trips zero-inflated negative binomial report: summary, Effect Pareto of both parts and the count part estimates](../images/count-regression-report.png)

Both have two parts, each with its own estimates table.

- **Zero-inflated:** a zero comes either from a separate process (a group
  that did not fish) with probability π, modelled by a logistic regression,
  or from the count distribution. P(0) = π + (1 − π) f(0).
- **Hurdle:** a logistic regression decides zero or not; positive counts
  follow the count distribution truncated at zero.

Effect tests are likelihood-ratio tests for each term of each part
("Count: x", "Zero: x"). The mean saved as *predicted* is (1 − π) μ for the
zero-inflated models and P(y > 0) μ / (1 − f(0)) for the hurdle models.
Estimates are by maximum likelihood (quasi-Newton, then Newton steps), with
standard errors from the observed information.

### Beta regression

For y in (0, 1), y ~ Beta(μφ, (1 − μ)φ) with g(μ) linear in the predictors
and log φ linear in the precision predictors (a constant φ reported on its
own scale when none). Fisher scoring on the expected information (Ferrari
and Cribari-Neto 2004; Simas, Barreto-Souza and Rocha 2010). The summary
adds the pseudo-R² (squared correlation of g(y) and the linear predictor).
Responses of exactly 0 or 1 are moved inside the interval by Smithson and
Verkuilen's (y(n − 1) + 0.5)/n, with a note.

### Tweedie regression

Var(y) = φ μᵖ with 1 < p < 2: a Poisson number of gamma amounts, so exact
zeros and a continuous positive part. The mean has a log link and is fitted
by iteratively reweighted least squares; φ is the Pearson estimate, t tests
and F tests (each term removed, from the deviance) use it. The
log-likelihood (series of Dunn and Smyth 2005) and AIC use the maximum
likelihood φ. With **Estimate** the power is chosen by profile likelihood,
and *Profile Likelihood of the Variance Power* plots it. Predictors that are
collinear (one a combination of others) are refused with a message naming
the problem, as in negative binomial regression.

### Firth logistic regression

The log-likelihood is penalized by ½ log |I(β)| (Firth 1993), which removes
the first-order bias and keeps estimates finite under separation.
Standard errors come from the augmented-data information X′W(1 + h)X (Puhr
et al. 2017), as in the R package logistf. Each estimate's test and the
effect tests are penalized likelihood-ratio tests, and the confidence
intervals are profile penalized likelihood intervals (Heinze and Schemper
2002).

### Quantile regression

Minimizes Σ ρτ(y − x′β), ρτ(u) = u(τ − I(u < 0)), solved exactly as a
linear program by simplex steps between basic solutions (Koenker and
Bassett 1978). Standard errors use the Hendricks–Koenker sandwich with the
Hall–Sheather bandwidth; tests are t tests on n − p degrees of freedom. The
summary gives each quantile's objective and Koenker and Machado's R¹. With
several quantiles, the *Fitted Curve* draws one line per quantile and a
plot for each coefficient shows its estimate and interval across τ.
![Food spending: quantile regression lines for the 10th to 90th percentiles](../images/quantile-regression-report.png)

Saved columns: *predicted* (the first quantile) and *predicted_2*, … for
the others.

### Robust regression

M-estimation by iteratively reweighted least squares with the residual
scale re-estimated each step as the median absolute residual / 0.6745.
Huber weights are min(1, k/|u|); bisquare (Tukey's biweight) weights are
(1 − (u/c)²)² inside c and 0 outside, started from the Huber fit.
Standard errors are Huber's corrected sandwich (as in R's MASS::rlm), with
t tests on n − p degrees of freedom. *Least-Squares and Robust Estimates*
puts the ordinary least-squares fit beside the robust one, and *Robust
Weights by Row* plots each row's final weight (rows near 0 are the
outliers; select them to see them in the other plots). ⋯ Options saves the
weights as a column.

![Sensor calibration: bisquare weights by row, the three gross errors at zero](../images/robust-regression-weights.png)

## Validation

Every model is checked against R: MASS (glm.nb, rlm), pscl (zeroinfl,
hurdle), betareg, statmod and tweedie, logistf and quantreg; the validation
record (`docs/validation.md` in the source) lists each check and tolerance.

## References

- Ferrari, S. L. P. and Cribari-Neto, F. (2004). Beta regression for
  modelling rates and proportions. *Journal of Applied Statistics* 31(7).
- Firth, D. (1993). Bias reduction of maximum likelihood estimates.
  *Biometrika* 80(1).
- Heinze, G. and Schemper, M. (2002). A solution to the problem of
  separation in logistic regression. *Statistics in Medicine* 21(16).
- Huber, P. J. (1981). *Robust Statistics*. Wiley.
- Koenker, R. (2005). *Quantile Regression*. Cambridge University Press.
- Lambert, D. (1992). Zero-inflated Poisson regression. *Technometrics*
  34(1). Mullahy, J. (1986). Specification and testing of some modified
  count data models. *Journal of Econometrics* 33(3).
- Dunn, P. K. and Smyth, G. K. (2005). Series evaluation of Tweedie
  exponential dispersion model densities. *Statistics and Computing* 15(4).
- Puhr, R., Heinze, G., Nold, M., Lusa, L. and Geroldinger, A. (2017).
  Firth's logistic regression with rare events. *Statistics in Medicine*
  36(14).
