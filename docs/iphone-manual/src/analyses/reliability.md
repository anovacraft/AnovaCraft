# Reliability

Life data with censoring, life data with predictors, field and repair data, and reliability test plans.

Each entry gives what the analysis does, samples that come with a report of it (in **Sample data**), and its form's fields in the order the form shows them. Fields under a heading such as *Options* sit in a group of their own further down the form; a field shown only for some choices says when it appears. Anything the form leaves out takes the same default as the desktop app's dialog.

## Life data

### Survival curves

Kaplan–Meier survival curves with log-rank tests.

*In the samples:* Leukemia remission (1963), Bearing life test (simulated).

- **Time**: a column (continuous), required.
- **Censored flag**: a column (any).
- **Flag means**: one of Non-zero = censored (the default), Non-zero = event; shown when **Censored flag** is filled in.
- **Groups**: a column (nominal or ordinal).

### Life distributions

Life distribution fits with censoring, probability plots and comparisons.

*In the samples:* Seal inspections (invented), Bearing endurance test (invented).

- **Data**: one of Time and censor columns (the default), Failure intervals.
- **Time**: a column (continuous), required; shown when **Data** is *Time and censor columns*.
- **Censor**: a column (any); shown when **Data** is *Time and censor columns*.
- **Censor means**: one of Non-zero = still running (the default), Non-zero = failed; shown when **Censor** is filled in.
- **Start**: a column (continuous), required; shown when **Data** is *Failure intervals*.
- **End**: a column (continuous), required; shown when **Data** is *Failure intervals*.
- **Frequency**: a column (continuous).
- **Group**: a column (any).
- **Distributions**: any of Normal, Lognormal, Lognormal with threshold, Exponential, Exponential with threshold, Weibull, Weibull with threshold, Gamma, Gamma with threshold, Logistic, Log-logistic, Log-logistic with threshold, Smallest extreme value, Largest extreme value (Exponential, Weibull, Lognormal, Log-logistic, Gamma, Weibull with threshold at the start).

*More options:*

- **Show in detail**: one of The best by AIC (the default), Normal, Lognormal, Lognormal with threshold, Exponential, Exponential with threshold, Weibull, Weibull with threshold, Gamma, Gamma with threshold, Logistic, Log-logistic, Log-logistic with threshold, Smallest extreme value, Largest extreme value.
- **Percentiles (fraction failing)**: numbers, separated by commas or spaces.
- **Failure probability at times**: numbers, separated by commas or spaces.
- **Weibull shape**: one of Estimated (the default), or *Known β* with a number, left empty at the start typed.
- **Confidence level**: a number, starting at 0.95.

### Competing risks

Cumulative incidence with competing risks.

*In the samples:* Pump failure modes (simulated).

- **Time**: a column (continuous), required.
- **Cause or failure mode**: a column (any), required.
- **Censored value**: a level of **Cause or failure mode**.
- **Group**: a column (any).
- **Frequency**: a column (continuous).
- **Stack the incidence curves**: a switch, off at the start.
- **Distribution per failure mode**: one of None (the default), Lognormal, Exponential, Weibull, Gamma, Log-logistic.

*More options:*

- **Covariates**: one or more columns (any).
- **Cause modelled**: a level of **Cause or failure mode**; shown when **Covariates** is filled in.
- **Predict at**: rows of text, a cell for each column of **Covariates**; shown when **Covariates** is filled in.
- **System probability at times**: numbers, separated by commas or spaces.
- **Confidence level**: a number, starting at 0.95.

## Life data with predictors

### Proportional hazards

Cox proportional hazards regression.

*In the samples:* Leukemia with covariates (Freireich 1963).

- **Time**: a column (continuous), required.
- **Censor**: a column (any).
- **Censor means**: one of Non-zero = censored (the default), Non-zero = failure; shown when **Censor** is filled in.
- **Predictors**: one or more columns (any), required.
- **Model effects**: the model's effects, built from **Predictors** (their main effects when left alone; see [Effects](forms.md#effects)).
- **Strata**: a column (any).
- **Survival curves for**: a column (any).

*More options:*

- **Tied failure times**: one of Efron (the default), Breslow.
- **Proportional-hazards test time scale**: one of 1 − Kaplan–Meier (the default), Rank of time, Time, Log time.
- **Survival at times**: numbers, separated by commas or spaces.
- **Response Explorer shows**: one of Hazard ratio (the default), Survival probability.
- **Survival at**: one of The median time (the default), or *Time* with a number, left empty at the start typed; shown when **Response Explorer shows** is *Survival probability*.
- **Confidence level**: a number, starting at 0.95.

### Parametric survival regression

Parametric survival regression (accelerated failure time).

*In the samples:* Capacitor life test (simulated).

- **Data**: one of Time and censor columns (the default), Failure intervals.
- **Time**: a column (continuous), required; shown when **Data** is *Time and censor columns*.
- **Censor**: a column (any); shown when **Data** is *Time and censor columns*.
- **Censor means**: one of Non-zero = still running (the default), Non-zero = failed; shown when **Censor** is filled in.
- **Start**: a column (continuous), required; shown when **Data** is *Failure intervals*.
- **End**: a column (continuous), required; shown when **Data** is *Failure intervals*.
- **Frequency**: a column (continuous).
- **Predictors**: one or more columns (any), required.
- **Model effects**: the model's effects, built from **Predictors** (their main effects when left alone; see [Effects](forms.md#effects)).
- **Distribution**: one of Weibull (the default), Lognormal, Log-logistic, Exponential.
- **Curves and predictions for**: a column (any).

*More options:*

- **Percentiles (fraction failing)**: numbers, separated by commas or spaces.
- **Failure probability at times**: numbers, separated by commas or spaces.
- **Response Explorer: fraction failing**: a number, starting at 0.5.
- **Confidence level**: a number, starting at 0.95.

### Life–stress models

Accelerated life tests: life against stress.

*In the samples:* Device-A accelerated life test.

- **Data**: one of Time and censor columns (the default), Failure intervals.
- **Time**: a column (continuous), required; shown when **Data** is *Time and censor columns*.
- **Censor**: a column (any); shown when **Data** is *Time and censor columns*.
- **Censor means**: one of Non-zero = still running (the default), Non-zero = failed; shown when **Censor** is filled in.
- **Start**: a column (continuous), required; shown when **Data** is *Failure intervals*.
- **End**: a column (continuous), required; shown when **Data** is *Failure intervals*.
- **Frequency**: a column (continuous).
- **Stresses**: a list of rows, each with Stress, Relationship, Temperature in.
- **Use conditions**: numbers, separated by commas or spaces.
- **Interaction of the two stresses**: a switch, off at the start.
- **Life distribution**: one of Weibull (the default), Lognormal, Log-logistic, Exponential.

*More options:*

- **Scale depends on stress**: a switch, off at the start.
- **Percentiles at use (fraction failing)**: numbers, separated by commas or spaces.
- **Failure probability at use, at times**: numbers, separated by commas or spaces.
- **Confidence level**: a number, starting at 0.95.

### Fatigue (stress–life) curves

Stress–life (S–N) fatigue curves.

*In the samples:* Steel fatigue (invented).

- **Cycles**: a column (continuous), required.
- **Run-out**: a column (any).
- **Stress**: a column (continuous), required.
- **Frequency**: a column (continuous).
- **Curve**: one of Basquin (log–log line) (the default), Semi-log (log life, linear stress), Quadratic log–log, Endurance limit (Stromeyer).
- **Life distribution**: one of Lognormal (the default), Weibull, Log-logistic.

*More options:*

- **Scatter depends on stress**: a switch, off at the start.
- **Quantile curves (fraction failing)**: numbers, separated by commas or spaces.
- **Fatigue strength at lives (cycles)**: numbers, separated by commas or spaces.
- **Life quantiles at stresses**: numbers, separated by commas or spaces.
- **Confidence level**: a number, starting at 0.95.

### Degradation

Degradation analysis: time to a failure threshold.

*In the samples:* Laser degradation, Adhesive bond strength (simulated).

- **Data**: one of Repeated measurements of each unit (the default), One measurement per unit.
- **Unit**: a column (any), required; shown when **Data** is *Repeated measurements of each unit*.
- **Time**: a column (continuous), required.
- **Response**: a column (continuous), required.
- **Failure threshold**: a number, starting at 0.
- **Failure when the response**: one of Rises to the threshold (the default), Falls to the threshold.
- **Path model**: one of Linear (on transformed scales) (the default), Asymptotic D∞(1 − e^(−kt)), Power a·t^b.
- **Response scale**: one of None (the default), Log, Square root; shown when **Path model** is *Linear (on transformed scales)*.
- **Time scale**: one of None (the default), Log, Square root; shown when **Path model** is *Linear (on transformed scales)*.
- **Method**: one of Pseudo failure times (the default), Random-effects paths; shown when **Data** is *Repeated measurements of each unit*.
- **Life distribution**: one of Weibull (the default), Lognormal, Log-logistic, Exponential; shown when **Method** is *Pseudo failure times*.
- **Response distribution**: one of Normal (the default), Logistic, Smallest extreme value, Largest extreme value; shown when **Data** is *One measurement per unit*.
- **Accelerating stress**: a column (continuous).
- **Relationship**: one of Arrhenius (temperature) (the default), Eyring (temperature), Inverse power (log stress), Exponential (linear stress); shown when **Accelerating stress** is filled in.
- **Temperature in**: one of °C (the default), K; shown when **Relationship** is *Arrhenius (temperature)* or is *Eyring (temperature)*.
- **Use condition**: a number, left empty at the start; shown when **Accelerating stress** is filled in.

*More options:*

- **Percentiles (fraction failing)**: numbers, separated by commas or spaces.
- **Failure probability at times**: numbers, separated by commas or spaces.
- **Bootstrap replicates**: a whole number of at least 0, starting at 200.
- **Confidence level**: a number, starting at 0.95.

## Field and repair data

### Warranty returns

Warranty returns: failures by age from shipment and return counts.

*In the samples:* Monthly warranty returns (simulated).

- **Data**: one of One row per shipment period (the default), One row per count.
- **Units shipped**: a column (continuous), required.
- **Returns in each period**: one or more columns (continuous), required; shown when **Data** is *One row per shipment period*.
- **Period label**: a column (any); shown when **Data** is *One row per shipment period*.
- **Shipment period**: a column (any), required; shown when **Data** is *One row per count*.
- **Return period**: a column (any), required; shown when **Data** is *One row per count*.
- **Units returned**: a column (continuous), required; shown when **Data** is *One row per count*.
- **Distributions**: any of Lognormal, Exponential, Weibull, Gamma, Log-logistic (Weibull, Lognormal, Exponential, Log-logistic at the start).
- **Forecast with**: one of Weibull (the default), The best by AIC, Lognormal, Exponential, Gamma, Log-logistic.
- **Periods to forecast**: a whole number of at least 1, starting at 12.
- **Planned shipments**: numbers, separated by commas or spaces.

*More options:*

- **Warranty length**: one of None (the default), or *Periods* with a number, left empty at the start typed.
- **Confidence level**: a number, starting at 0.95.

### Repairable systems

Repairable systems: mean cumulative function and trend tests.

*In the samples:* Pump repairs (simulated).

- **System**: a column (any), required.
- **Age**: a column (continuous), required.
- **Event**: a column (any).
- **Populations**: a column (any).

*More options:*

- **Variance**: one of Robust (the default), Poisson process.
- **Limits**: one of Log (never negative) (the default), Normal.
- **Confidence level**: a number, starting at 0.95.

### Reliability growth

Reliability growth (Crow–AMSAA).

*In the samples:* Prototype failures (simulated).

- **Cumulative time**: a column (continuous), required.
- **Event**: a column (any).
- **Phase**: a column (any).
- **Test ended**: one of At the last failure (the default), or *At time* with a number, left empty at the start typed.

*More options:*

- **Shape estimate**: one of Unbiased (the default), Maximum likelihood.
- **Confidence level**: a number, starting at 0.95.

## Planning

### Test plans

Reliability demonstration test plans.

- **Plan**: one of Demonstration (the default), Estimation, Accelerated.
- **Reliability to demonstrate**: a number, starting at 0.9; shown when **Plan** is *Demonstration*.
- **At time**: a number, starting at 1000; shown when **Plan** is *Demonstration*.
- **Confidence**: a number, starting at 0.9; shown when **Plan** is *Demonstration*.
- **Assumed Weibull shape β**: a number, starting at 1.5; shown when **Plan** is *Demonstration*.
- **Failures allowed**: a whole number of at least 0, starting at 0; shown when **Plan** is *Demonstration*.
- **Find**: one of Units (the default), Test time; shown when **Plan** is *Demonstration*.
- **Testing each for**: a number, starting at 1000; shown when **Find** is *Units*.
- **With units**: a whole number of at least 1, starting at 10; shown when **Find** is *Test time*.
- **Life distribution**: one of Weibull (the default), Lognormal; shown when **Plan** is *Estimation* or is *Accelerated*.
- **Weibull shape β (planning value)**: a number, starting at 2; shown when **Life distribution** is *Weibull*.
- **Lognormal σ (planning value)**: a number, starting at 2; shown when **Life distribution** is *Lognormal*.
- **Fraction failing by the end**: a number, starting at 0.3; shown when **Plan** is *Estimation*.
- **Stress relationship**: one of Arrhenius (temperature, °C) (the default), Inverse power (e.g. voltage), Linear; shown when **Plan** is *Accelerated*.
- **Use stress**: a number, starting at 50; shown when **Plan** is *Accelerated*.
- **Highest test stress**: a number, starting at 120; shown when **Plan** is *Accelerated*.
- **P(fail by test end) at use**: a number, starting at 0.001; shown when **Plan** is *Accelerated*.
- **P(fail by test end) at highest stress**: a number, starting at 0.9; shown when **Plan** is *Accelerated*.
- **Percentile to estimate**: a number, starting at 0.1; shown when **Plan** is *Estimation* or is *Accelerated*.
- **Confidence**: a number, starting at 0.95; shown when **Plan** is *Estimation* or is *Accelerated*.
- **Precision factor R**: a number, starting at 1.5; shown when **Plan** is *Estimation*.
- **Precision factor R**: a number, starting at 2; shown when **Plan** is *Accelerated*.
- **My own plan (stress, share)**: pairs of numbers (Stress, Share); shown when **Plan** is *Accelerated*.
