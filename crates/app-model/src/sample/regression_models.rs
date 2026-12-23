//! Samples for the further regression models: negative binomial, zero-inflated
//! counts, beta, Tweedie, Firth logistic, quantile and robust regression.
//!
//! All seven datasets are **simulated** in R 4.3.3 (the seeds are given with
//! each); the generating models are stated so the fits can be judged against
//! the truth.

use super::{Sample, col, table, text};
use crate::project::SavedReport;
use crate::{ProfilerOptions, RegressionModel, RegressionModelRequest};
use stat_data::{Column, DataTable};

fn words(values: &[&str]) -> Vec<String> {
    values.iter().map(|v| (*v).to_owned()).collect()
}

fn report(request: RegressionModelRequest) -> SavedReport {
    SavedReport::RegressionModel { request, profilers: ProfilerOptions::default() }
}

/// **Simulated** catches of 150 park visitor groups: persons in the group
/// (1–4), children among them and whether they came with a camper. A group
/// fished at all with probability `logistic(1.2 − 0.9 children + 0.8 camper)`;
/// those that fished caught a negative binomial number of fish (size 1.5,
/// mean `exp(−0.4 + 0.65 persons − 0.7 children + 0.4 camper)`), so the zeros
/// come from two sources. Drawn with `set.seed(101)`.
#[must_use]
pub fn fishing_trips() -> DataTable {
    table(
        "Fishing trips (simulated)",
        vec![
            Column::numeric(
                "Persons",
                vec![
                    1.0, 1.0, 2.0, 3.0, 3.0, 1.0, 2.0, 3.0, 1.0, 4.0, 3.0, 2.0, 3.0, 4.0, 3.0, 4.0, 1.0, 4.0, 3.0, 3.0,
                    2.0, 4.0, 3.0, 4.0, 3.0, 1.0, 3.0, 1.0, 2.0, 4.0, 1.0, 1.0, 3.0, 2.0, 4.0, 2.0, 4.0, 1.0, 2.0, 4.0,
                    2.0, 3.0, 1.0, 1.0, 1.0, 2.0, 1.0, 4.0, 2.0, 4.0, 4.0, 4.0, 2.0, 3.0, 4.0, 3.0, 2.0, 2.0, 1.0, 2.0,
                    1.0, 4.0, 1.0, 1.0, 3.0, 4.0, 3.0, 2.0, 1.0, 1.0, 3.0, 2.0, 4.0, 2.0, 1.0, 1.0, 4.0, 2.0, 4.0, 1.0,
                    2.0, 4.0, 2.0, 1.0, 4.0, 1.0, 4.0, 2.0, 3.0, 2.0, 1.0, 4.0, 2.0, 2.0, 2.0, 2.0, 1.0, 2.0, 1.0, 2.0,
                    2.0, 1.0, 2.0, 3.0, 1.0, 3.0, 3.0, 1.0, 2.0, 2.0, 3.0, 4.0, 1.0, 3.0, 4.0, 4.0, 4.0, 2.0, 2.0, 4.0,
                    4.0, 3.0, 4.0, 4.0, 2.0, 2.0, 3.0, 1.0, 1.0, 1.0, 4.0, 1.0, 1.0, 2.0, 3.0, 1.0, 2.0, 4.0, 2.0, 3.0,
                    2.0, 1.0, 4.0, 1.0, 2.0, 1.0, 2.0, 1.0, 3.0, 2.0,
                ],
            ),
            Column::numeric(
                "Children",
                vec![
                    0.0, 0.0, 1.0, 2.0, 0.0, 0.0, 1.0, 1.0, 0.0, 2.0, 2.0, 1.0, 1.0, 1.0, 0.0, 2.0, 0.0, 2.0, 0.0, 1.0,
                    1.0, 2.0, 1.0, 1.0, 2.0, 0.0, 1.0, 0.0, 1.0, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0,
                    0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 2.0, 0.0, 1.0, 1.0, 1.0, 0.0, 0.0, 2.0, 0.0, 1.0, 0.0, 0.0, 1.0,
                    0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 0.0, 0.0, 2.0, 0.0, 1.0, 0.0,
                    0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0,
                    0.0, 0.0, 0.0, 1.0, 0.0, 1.0, 2.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 2.0, 0.0, 1.0, 1.0, 1.0,
                    0.0, 1.0, 2.0, 0.0, 1.0, 1.0, 2.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 0.0,
                    0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
                ],
            ),
            text(
                "Camper",
                words(&[
                    "no", "no", "yes", "no", "no", "yes", "yes", "yes", "no", "no", "no", "yes", "yes", "no", "yes",
                    "yes", "no", "no", "yes", "yes", "no", "no", "yes", "no", "no", "yes", "no", "yes", "no", "yes",
                    "yes", "yes", "no", "no", "no", "no", "no", "yes", "no", "no", "yes", "yes", "no", "no", "yes",
                    "yes", "yes", "no", "yes", "yes", "yes", "no", "no", "no", "no", "yes", "yes", "yes", "no", "no",
                    "yes", "no", "no", "no", "no", "no", "yes", "yes", "yes", "yes", "no", "yes", "no", "no", "no",
                    "yes", "no", "yes", "yes", "no", "yes", "no", "yes", "no", "yes", "yes", "yes", "no", "no", "yes",
                    "no", "no", "no", "yes", "yes", "yes", "no", "no", "no", "no", "no", "yes", "no", "yes", "yes",
                    "yes", "no", "yes", "yes", "no", "yes", "yes", "no", "no", "yes", "yes", "yes", "no", "no", "no",
                    "yes", "yes", "no", "no", "yes", "no", "no", "yes", "yes", "yes", "yes", "yes", "yes", "no", "no",
                    "yes", "yes", "no", "yes", "no", "yes", "yes", "yes", "yes", "no", "yes", "yes", "no", "no", "no",
                ]),
            ),
            Column::numeric(
                "Fish caught",
                vec![
                    0.0, 2.0, 0.0, 0.0, 1.0, 1.0, 1.0, 7.0, 0.0, 0.0, 0.0, 1.0, 0.0, 3.0, 2.0, 0.0, 0.0, 0.0, 17.0,
                    6.0, 0.0, 0.0, 2.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 24.0, 2.0, 0.0, 0.0, 0.0, 6.0, 3.0, 36.0, 3.0,
                    2.0, 10.0, 1.0, 5.0, 1.0, 0.0, 2.0, 0.0, 2.0, 0.0, 6.0, 11.0, 8.0, 0.0, 0.0, 2.0, 4.0, 2.0, 4.0,
                    4.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 3.0, 1.0, 3.0, 1.0, 1.0, 0.0, 1.0, 1.0, 0.0, 2.0, 0.0,
                    1.0, 0.0, 0.0, 9.0, 10.0, 0.0, 3.0, 23.0, 6.0, 10.0, 9.0, 4.0, 0.0, 0.0, 12.0, 3.0, 0.0, 0.0, 0.0,
                    0.0, 0.0, 1.0, 2.0, 4.0, 0.0, 2.0, 5.0, 0.0, 0.0, 0.0, 1.0, 7.0, 0.0, 16.0, 0.0, 2.0, 0.0, 9.0,
                    5.0, 14.0, 0.0, 0.0, 0.0, 33.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 8.0, 33.0, 4.0, 0.0, 1.0,
                    1.0, 0.0, 0.0, 13.0, 2.0, 0.0, 2.0, 3.0, 17.0, 2.0, 0.0, 7.0, 6.0, 0.0, 2.0, 2.0,
                ],
            ),
        ],
    )
}

pub(super) fn fishing_trips_sample() -> Sample {
    let t = fishing_trips();
    let mut request = RegressionModelRequest::new(
        RegressionModel::ZeroInflatedNegativeBinomial,
        col(&t, "Fish caught"),
        vec![col(&t, "Persons"), col(&t, "Children"), col(&t, "Camper")],
    );
    request.zero_predictors = Some(vec![1, 2]);
    Sample { reports: vec![report(request)], table: t }
}

/// **Simulated** doctor visits in a year by 120 adults: age (20–80), number
/// of chronic conditions (Poisson with mean `0.4 + age/60`) and insurance
/// (70% insured); visits are negative binomial with size 2.2 and mean
/// `exp(−0.6 + 0.012 age + 0.3 chronic + 0.35 insured)`. Drawn with
/// `set.seed(202)`.
#[must_use]
pub fn doctor_visits() -> DataTable {
    table(
        "Doctor visits (simulated)",
        vec![
            Column::numeric(
                "Age",
                vec![
                    28.0, 60.0, 40.0, 32.0, 42.0, 67.0, 32.0, 33.0, 47.0, 59.0, 25.0, 34.0, 33.0, 64.0, 22.0, 32.0,
                    57.0, 59.0, 61.0, 30.0, 47.0, 52.0, 73.0, 58.0, 33.0, 45.0, 47.0, 45.0, 77.0, 69.0, 44.0, 31.0,
                    79.0, 69.0, 37.0, 48.0, 70.0, 49.0, 76.0, 52.0, 58.0, 74.0, 69.0, 36.0, 69.0, 38.0, 66.0, 74.0,
                    58.0, 37.0, 56.0, 22.0, 63.0, 58.0, 60.0, 22.0, 35.0, 73.0, 80.0, 55.0, 78.0, 71.0, 70.0, 31.0,
                    33.0, 31.0, 25.0, 73.0, 42.0, 32.0, 61.0, 28.0, 32.0, 55.0, 62.0, 58.0, 22.0, 29.0, 34.0, 31.0,
                    78.0, 52.0, 63.0, 60.0, 47.0, 58.0, 62.0, 34.0, 72.0, 55.0, 58.0, 28.0, 78.0, 52.0, 28.0, 57.0,
                    56.0, 24.0, 35.0, 31.0, 31.0, 70.0, 73.0, 48.0, 50.0, 79.0, 79.0, 37.0, 62.0, 21.0, 66.0, 72.0,
                    52.0, 54.0, 53.0, 56.0, 61.0, 60.0, 47.0, 68.0,
                ],
            ),
            Column::numeric(
                "Chronic conditions",
                vec![
                    2.0, 2.0, 2.0, 0.0, 1.0, 3.0, 0.0, 1.0, 1.0, 1.0, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 1.0, 1.0, 2.0, 2.0,
                    1.0, 0.0, 1.0, 2.0, 1.0, 2.0, 1.0, 1.0, 1.0, 2.0, 0.0, 1.0, 0.0, 0.0, 0.0, 2.0, 0.0, 2.0, 1.0, 2.0,
                    1.0, 2.0, 3.0, 2.0, 1.0, 0.0, 1.0, 2.0, 0.0, 2.0, 3.0, 0.0, 3.0, 2.0, 1.0, 1.0, 1.0, 2.0, 1.0, 0.0,
                    0.0, 2.0, 2.0, 0.0, 3.0, 0.0, 0.0, 0.0, 1.0, 0.0, 1.0, 2.0, 2.0, 1.0, 2.0, 3.0, 0.0, 1.0, 2.0, 1.0,
                    0.0, 1.0, 1.0, 3.0, 0.0, 0.0, 1.0, 3.0, 1.0, 0.0, 0.0, 1.0, 6.0, 2.0, 1.0, 0.0, 2.0, 2.0, 0.0, 0.0,
                    0.0, 3.0, 0.0, 1.0, 1.0, 2.0, 3.0, 0.0, 3.0, 1.0, 1.0, 2.0, 1.0, 1.0, 2.0, 0.0, 0.0, 0.0, 0.0, 0.0,
                ],
            ),
            text(
                "Insured",
                words(&[
                    "yes", "no", "no", "yes", "yes", "yes", "yes", "yes", "yes", "yes", "no", "no", "yes", "yes", "no",
                    "no", "no", "no", "no", "yes", "yes", "no", "yes", "yes", "yes", "yes", "yes", "no", "yes", "no",
                    "no", "no", "yes", "yes", "yes", "yes", "yes", "yes", "no", "yes", "no", "no", "yes", "yes", "no",
                    "no", "yes", "yes", "no", "no", "no", "yes", "yes", "yes", "yes", "yes", "yes", "yes", "no", "yes",
                    "yes", "yes", "no", "yes", "no", "no", "no", "yes", "yes", "yes", "no", "no", "yes", "yes", "no",
                    "no", "no", "no", "yes", "yes", "no", "yes", "yes", "yes", "no", "yes", "no", "yes", "yes", "yes",
                    "no", "no", "yes", "no", "yes", "yes", "yes", "yes", "yes", "yes", "yes", "yes", "yes", "yes",
                    "yes", "yes", "yes", "no", "no", "no", "yes", "no", "yes", "yes", "yes", "yes", "no", "no", "yes",
                    "yes",
                ]),
            ),
            Column::numeric(
                "Visits",
                vec![
                    1.0, 0.0, 3.0, 3.0, 4.0, 9.0, 0.0, 2.0, 2.0, 0.0, 2.0, 2.0, 1.0, 9.0, 0.0, 0.0, 3.0, 1.0, 1.0, 3.0,
                    3.0, 1.0, 1.0, 0.0, 1.0, 0.0, 6.0, 0.0, 5.0, 0.0, 2.0, 7.0, 5.0, 4.0, 2.0, 6.0, 0.0, 0.0, 4.0,
                    13.0, 1.0, 5.0, 1.0, 3.0, 1.0, 0.0, 2.0, 7.0, 1.0, 0.0, 0.0, 1.0, 13.0, 4.0, 2.0, 3.0, 0.0, 0.0,
                    3.0, 2.0, 2.0, 3.0, 1.0, 0.0, 5.0, 0.0, 0.0, 0.0, 8.0, 0.0, 0.0, 2.0, 0.0, 3.0, 4.0, 3.0, 0.0, 1.0,
                    6.0, 3.0, 0.0, 3.0, 0.0, 1.0, 0.0, 1.0, 0.0, 2.0, 10.0, 0.0, 1.0, 2.0, 13.0, 2.0, 0.0, 0.0, 5.0,
                    4.0, 0.0, 1.0, 1.0, 2.0, 3.0, 0.0, 7.0, 3.0, 6.0, 4.0, 0.0, 1.0, 2.0, 3.0, 0.0, 1.0, 2.0, 3.0, 1.0,
                    0.0, 1.0, 0.0,
                ],
            ),
        ],
    )
}

pub(super) fn doctor_visits_sample() -> Sample {
    let t = doctor_visits();
    let request = RegressionModelRequest::new(
        RegressionModel::NegativeBinomial,
        col(&t, "Visits"),
        vec![col(&t, "Age"), col(&t, "Chronic conditions"), col(&t, "Insured")],
    );
    Sample { reports: vec![report(request)], table: t }
}

/// **Simulated** pass rates of 80 schools: spending per pupil ($1000s, 6–14)
/// and mean class size (16–32); the pass rate is beta with mean
/// `logistic(−1.2 + 0.22 spend − 0.03 size)` and precision 40, to three
/// decimals. Drawn with `set.seed(303)`.
#[must_use]
pub fn school_pass_rates() -> DataTable {
    table(
        "School pass rates (simulated)",
        vec![
            Column::numeric(
                "Spending ($1000 per pupil)",
                vec![
                    8.5, 12.7, 10.9, 11.9, 11.2, 13.8, 10.2, 9.7, 8.3, 8.2, 13.2, 13.0, 6.8, 6.3, 7.9, 7.7, 9.3, 7.9,
                    11.8, 11.2, 12.8, 11.2, 12.6, 7.9, 12.6, 10.9, 12.4, 6.9, 7.9, 8.9, 7.3, 6.4, 12.2, 8.2, 8.5, 8.2,
                    8.6, 9.8, 11.7, 12.6, 11.7, 8.8, 11.1, 10.1, 7.3, 12.2, 8.0, 7.5, 12.3, 9.1, 10.5, 11.0, 9.4, 11.6,
                    7.1, 9.4, 13.9, 11.1, 12.0, 11.0, 8.1, 13.6, 7.5, 12.0, 10.1, 8.7, 12.0, 13.8, 9.2, 11.6, 6.8,
                    13.9, 12.7, 8.9, 11.7, 10.0, 7.3, 11.2, 9.8, 9.6,
                ],
            ),
            Column::numeric(
                "Class size",
                vec![
                    31.0, 21.0, 28.0, 32.0, 29.0, 23.0, 23.0, 28.0, 21.0, 27.0, 18.0, 20.0, 29.0, 30.0, 17.0, 17.0,
                    31.0, 30.0, 17.0, 18.0, 20.0, 26.0, 25.0, 20.0, 16.0, 25.0, 23.0, 30.0, 19.0, 32.0, 17.0, 22.0,
                    21.0, 30.0, 19.0, 27.0, 31.0, 28.0, 30.0, 29.0, 22.0, 20.0, 17.0, 25.0, 24.0, 26.0, 27.0, 21.0,
                    18.0, 31.0, 21.0, 23.0, 31.0, 30.0, 27.0, 25.0, 26.0, 29.0, 28.0, 25.0, 25.0, 18.0, 30.0, 26.0,
                    32.0, 25.0, 24.0, 29.0, 30.0, 21.0, 20.0, 28.0, 17.0, 19.0, 27.0, 29.0, 29.0, 27.0, 30.0, 32.0,
                ],
            ),
            Column::numeric(
                "Pass rate",
                vec![
                    0.378, 0.662, 0.503, 0.537, 0.465, 0.761, 0.588, 0.518, 0.685, 0.439, 0.747, 0.815, 0.283, 0.394,
                    0.390, 0.361, 0.510, 0.379, 0.656, 0.780, 0.791, 0.518, 0.756, 0.517, 0.888, 0.512, 0.702, 0.237,
                    0.435, 0.517, 0.492, 0.337, 0.741, 0.402, 0.531, 0.409, 0.317, 0.387, 0.588, 0.709, 0.614, 0.588,
                    0.573, 0.445, 0.515, 0.717, 0.437, 0.418, 0.757, 0.545, 0.716, 0.685, 0.479, 0.673, 0.550, 0.459,
                    0.734, 0.538, 0.773, 0.659, 0.341, 0.716, 0.397, 0.664, 0.604, 0.407, 0.653, 0.785, 0.443, 0.528,
                    0.453, 0.761, 0.649, 0.625, 0.642, 0.552, 0.278, 0.447, 0.530, 0.470,
                ],
            ),
        ],
    )
}

pub(super) fn school_pass_rates_sample() -> Sample {
    let t = school_pass_rates();
    let request = RegressionModelRequest::new(
        RegressionModel::Beta,
        col(&t, "Pass rate"),
        vec![col(&t, "Spending ($1000 per pupil)"), col(&t, "Class size")],
    );
    Sample { reports: vec![report(request)], table: t }
}

/// **Simulated** storm damage claims ($) on 200 insured buildings: building
/// age (0–60 years) and region (Coastal 35%, Inland 45%, Upland 20%); the cost
/// is Tweedie with power 1.6, dispersion 60 and mean
/// `exp(5.2 + 0.015 age + 0.7 Coastal − 0.3 Upland)`, to whole dollars, so
/// two in three buildings have no claim. Drawn with `set.seed(404)` and the R
/// package tweedie's `rtweedie`.
#[must_use]
pub fn storm_damage() -> DataTable {
    table(
        "Storm damage (simulated)",
        vec![
            Column::numeric(
                "Building age",
                vec![
                    47.0, 33.0, 31.0, 41.0, 23.0, 21.0, 18.0, 1.0, 7.0, 24.0, 51.0, 45.0, 13.0, 58.0, 43.0, 49.0, 24.0,
                    25.0, 57.0, 32.0, 25.0, 47.0, 11.0, 27.0, 17.0, 1.0, 30.0, 3.0, 5.0, 35.0, 10.0, 43.0, 34.0, 50.0,
                    54.0, 37.0, 52.0, 57.0, 14.0, 46.0, 57.0, 55.0, 22.0, 6.0, 8.0, 10.0, 45.0, 19.0, 49.0, 59.0, 8.0,
                    10.0, 33.0, 19.0, 30.0, 59.0, 43.0, 49.0, 30.0, 29.0, 54.0, 36.0, 2.0, 10.0, 53.0, 25.0, 45.0, 2.0,
                    40.0, 14.0, 51.0, 34.0, 34.0, 26.0, 50.0, 11.0, 49.0, 29.0, 5.0, 39.0, 5.0, 13.0, 49.0, 34.0, 4.0,
                    18.0, 45.0, 54.0, 16.0, 11.0, 30.0, 1.0, 6.0, 24.0, 25.0, 23.0, 35.0, 48.0, 42.0, 17.0, 24.0, 28.0,
                    24.0, 47.0, 41.0, 53.0, 41.0, 9.0, 55.0, 39.0, 33.0, 26.0, 25.0, 13.0, 48.0, 23.0, 49.0, 9.0, 44.0,
                    56.0, 51.0, 59.0, 34.0, 34.0, 38.0, 2.0, 38.0, 22.0, 57.0, 46.0, 35.0, 31.0, 59.0, 52.0, 9.0, 19.0,
                    54.0, 36.0, 31.0, 57.0, 44.0, 27.0, 27.0, 10.0, 1.0, 45.0, 52.0, 52.0, 44.0, 33.0, 2.0, 17.0, 51.0,
                    18.0, 14.0, 40.0, 59.0, 18.0, 19.0, 17.0, 19.0, 50.0, 38.0, 23.0, 28.0, 7.0, 30.0, 57.0, 26.0,
                    22.0, 50.0, 46.0, 53.0, 3.0, 9.0, 50.0, 45.0, 41.0, 12.0, 11.0, 54.0, 16.0, 19.0, 54.0, 39.0, 19.0,
                    52.0, 52.0, 31.0, 56.0, 50.0, 29.0, 4.0, 30.0, 21.0, 47.0, 17.0, 40.0, 59.0, 15.0,
                ],
            ),
            text(
                "Region",
                words(&[
                    "Coastal", "Coastal", "Coastal", "Coastal", "Coastal", "Inland", "Coastal", "Coastal", "Coastal",
                    "Coastal", "Upland", "Upland", "Inland", "Inland", "Inland", "Inland", "Inland", "Inland",
                    "Inland", "Coastal", "Upland", "Inland", "Inland", "Upland", "Coastal", "Coastal", "Inland",
                    "Inland", "Inland", "Inland", "Upland", "Coastal", "Inland", "Inland", "Coastal", "Coastal",
                    "Inland", "Coastal", "Upland", "Upland", "Inland", "Upland", "Upland", "Upland", "Inland",
                    "Upland", "Upland", "Inland", "Coastal", "Coastal", "Upland", "Inland", "Coastal", "Inland",
                    "Inland", "Coastal", "Upland", "Coastal", "Inland", "Coastal", "Inland", "Inland", "Inland",
                    "Coastal", "Inland", "Inland", "Coastal", "Inland", "Coastal", "Coastal", "Upland", "Inland",
                    "Coastal", "Inland", "Coastal", "Inland", "Coastal", "Inland", "Coastal", "Upland", "Coastal",
                    "Inland", "Inland", "Inland", "Inland", "Inland", "Inland", "Inland", "Inland", "Upland", "Inland",
                    "Coastal", "Inland", "Upland", "Inland", "Inland", "Coastal", "Upland", "Inland", "Inland",
                    "Coastal", "Upland", "Inland", "Coastal", "Inland", "Inland", "Upland", "Inland", "Coastal",
                    "Inland", "Upland", "Upland", "Coastal", "Coastal", "Upland", "Inland", "Coastal", "Inland",
                    "Coastal", "Upland", "Inland", "Inland", "Upland", "Inland", "Inland", "Upland", "Inland",
                    "Inland", "Coastal", "Upland", "Coastal", "Upland", "Inland", "Upland", "Coastal", "Coastal",
                    "Coastal", "Inland", "Upland", "Coastal", "Coastal", "Inland", "Coastal", "Coastal", "Inland",
                    "Inland", "Upland", "Coastal", "Upland", "Coastal", "Coastal", "Coastal", "Inland", "Inland",
                    "Inland", "Upland", "Coastal", "Upland", "Inland", "Inland", "Upland", "Coastal", "Inland",
                    "Coastal", "Inland", "Inland", "Inland", "Inland", "Coastal", "Coastal", "Coastal", "Inland",
                    "Coastal", "Inland", "Upland", "Inland", "Upland", "Coastal", "Coastal", "Coastal", "Inland",
                    "Upland", "Inland", "Inland", "Inland", "Coastal", "Inland", "Coastal", "Inland", "Inland",
                    "Inland", "Inland", "Coastal", "Inland", "Coastal", "Inland", "Coastal", "Coastal", "Coastal",
                    "Inland",
                ]),
            ),
            Column::numeric(
                "Claim cost",
                vec![
                    431.0, 1191.0, 0.0, 454.0, 0.0, 0.0, 0.0, 0.0, 1203.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1255.0, 0.0,
                    2352.0, 0.0, 0.0, 0.0, 1103.0, 0.0, 0.0, 0.0, 0.0, 0.0, 60.0, 0.0, 0.0, 0.0, 38.0, 1.0, 2.0, 0.0,
                    661.0, 0.0, 0.0, 0.0, 303.0, 0.0, 0.0, 0.0, 104.0, 0.0, 0.0, 0.0, 0.0, 779.0, 0.0, 0.0, 0.0,
                    4013.0, 18.0, 0.0, 35.0, 0.0, 0.0, 0.0, 0.0, 0.0, 647.0, 21.0, 327.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
                    0.0, 0.0, 523.0, 0.0, 0.0, 0.0, 348.0, 0.0, 0.0, 569.0, 0.0, 843.0, 0.0, 0.0, 0.0, 0.0, 1104.0,
                    1955.0, 0.0, 456.0, 634.0, 0.0, 0.0, 0.0, 334.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1341.0,
                    0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 33.0, 1789.0, 408.0, 591.0, 0.0, 0.0, 1156.0, 0.0, 348.0, 0.0, 0.0,
                    44.0, 0.0, 0.0, 0.0, 166.0, 4046.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1801.0, 0.0, 0.0, 964.0,
                    0.0, 0.0, 397.0, 0.0, 0.0, 0.0, 228.0, 0.0, 0.0, 427.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
                    1038.0, 0.0, 526.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 22.0, 408.0, 0.0, 0.0, 0.0, 653.0, 7427.0,
                    1830.0, 1.0, 0.0, 0.0, 0.0, 474.0, 0.0, 131.0, 4441.0, 0.0, 0.0, 0.0, 972.0, 0.0, 320.0, 982.0,
                    1996.0, 903.0, 98.0, 805.0, 0.0, 520.0, 0.0, 0.0, 0.0, 756.0, 0.0, 146.0,
                ],
            ),
        ],
    )
}

pub(super) fn storm_damage_sample() -> Sample {
    let t = storm_damage();
    let mut request = RegressionModelRequest::new(
        RegressionModel::Tweedie,
        col(&t, "Claim cost"),
        vec![col(&t, "Building age"), col(&t, "Region")],
    );
    request.power = None;
    Sample { reports: vec![report(request)], table: t }
}

/// **Simulated** complications after 60 operations: duration (minutes,
/// normal with mean 120 and SD 30) and whether the operation was an
/// emergency (20%); a complication occurred with probability
/// `logistic(−5 + 0.025 duration + 1.5 emergency)`. Only 7 patients had one,
/// the case for Firth's bias-reduced fit. Drawn with `set.seed(505)`.
#[must_use]
pub fn surgical_complications() -> DataTable {
    table(
        "Surgical complications (simulated)",
        vec![
            Column::numeric(
                "Duration (min)",
                vec![
                    86.0, 82.0, 59.0, 92.0, 105.0, 108.0, 93.0, 124.0, 137.0, 107.0, 54.0, 113.0, 106.0, 114.0, 134.0,
                    131.0, 133.0, 161.0, 145.0, 95.0, 58.0, 108.0, 151.0, 135.0, 150.0, 138.0, 108.0, 126.0, 124.0,
                    164.0, 89.0, 169.0, 116.0, 109.0, 155.0, 91.0, 140.0, 103.0, 95.0, 142.0, 83.0, 107.0, 168.0,
                    130.0, 73.0, 129.0, 115.0, 97.0, 97.0, 143.0, 66.0, 99.0, 66.0, 98.0, 109.0, 43.0, 110.0, 148.0,
                    122.0, 131.0,
                ],
            ),
            text(
                "Emergency",
                words(&[
                    "yes", "no", "no", "no", "no", "no", "no", "no", "no", "no", "no", "no", "yes", "no", "yes", "no",
                    "no", "no", "yes", "yes", "yes", "no", "no", "no", "no", "no", "no", "yes", "yes", "no", "no",
                    "no", "no", "yes", "no", "yes", "no", "yes", "yes", "no", "no", "no", "yes", "no", "no", "no",
                    "no", "no", "no", "no", "no", "no", "no", "no", "yes", "no", "no", "no", "no", "no",
                ]),
            ),
            text(
                "Complication",
                words(&[
                    "no", "no", "no", "no", "no", "no", "no", "no", "no", "no", "no", "no", "no", "yes", "no", "no",
                    "no", "yes", "yes", "no", "no", "no", "no", "no", "no", "no", "no", "no", "no", "yes", "no", "no",
                    "no", "no", "no", "yes", "no", "no", "no", "yes", "no", "no", "yes", "no", "no", "no", "no", "no",
                    "no", "no", "no", "no", "no", "no", "no", "no", "no", "no", "no", "no",
                ]),
            ),
        ],
    )
}

pub(super) fn surgical_complications_sample() -> Sample {
    let t = surgical_complications();
    let mut request = RegressionModelRequest::new(
        RegressionModel::FirthLogistic,
        col(&t, "Complication"),
        vec![col(&t, "Duration (min)"), col(&t, "Emergency")],
    );
    request.event = Some("yes".to_owned());
    Sample { reports: vec![report(request)], table: t }
}

/// **Simulated** monthly household income and food spending ($) of 200
/// households: income log-normal around $3000 (to $10); food spending
/// `250 + 0.09 income + 0.03 income × N(0, 1) + 0.02 income × Exp(1)`, so the
/// spread and the right skew grow with income. Drawn with `set.seed(606)`.
#[must_use]
pub fn food_spending() -> DataTable {
    table(
        "Food spending (simulated)",
        vec![
            Column::numeric(
                "Income",
                vec![
                    3150.0, 1970.0, 1710.0, 2810.0, 2320.0, 2620.0, 3040.0, 3390.0, 4500.0, 5330.0, 2080.0, 2720.0,
                    1280.0, 3240.0, 5210.0, 2110.0, 6570.0, 6520.0, 4970.0, 3380.0, 2470.0, 1510.0, 9230.0, 1890.0,
                    3400.0, 2240.0, 6670.0, 2370.0, 3600.0, 3530.0, 7160.0, 4880.0, 2280.0, 5800.0, 1600.0, 1560.0,
                    3340.0, 3130.0, 1420.0, 1740.0, 3700.0, 1790.0, 4590.0, 1160.0, 2790.0, 2070.0, 1590.0, 1920.0,
                    5290.0, 2160.0, 1430.0, 2940.0, 4860.0, 1920.0, 2270.0, 2620.0, 2690.0, 3140.0, 2210.0, 2740.0,
                    2080.0, 1490.0, 3300.0, 4190.0, 4020.0, 5760.0, 3550.0, 2920.0, 5410.0, 1550.0, 4070.0, 2260.0,
                    3100.0, 1720.0, 3080.0, 3130.0, 2640.0, 1970.0, 1560.0, 6530.0, 2970.0, 3100.0, 3840.0, 2520.0,
                    910.0, 5170.0, 3830.0, 4890.0, 1250.0, 6270.0, 3810.0, 1600.0, 6500.0, 1600.0, 3380.0, 5370.0,
                    4900.0, 3740.0, 3050.0, 1880.0, 2300.0, 3200.0, 2330.0, 5530.0, 3000.0, 3510.0, 2120.0, 2990.0,
                    10230.0, 2110.0, 3420.0, 3070.0, 4610.0, 2230.0, 4590.0, 2710.0, 1850.0, 1150.0, 2860.0, 3420.0,
                    3430.0, 3620.0, 7380.0, 4620.0, 4110.0, 2360.0, 4340.0, 8230.0, 2920.0, 3150.0, 4080.0, 1980.0,
                    4580.0, 3720.0, 4950.0, 2020.0, 6810.0, 4370.0, 2280.0, 5350.0, 3470.0, 2650.0, 3780.0, 4400.0,
                    1140.0, 7080.0, 2640.0, 2240.0, 1420.0, 4280.0, 1210.0, 1700.0, 1390.0, 8050.0, 3190.0, 5040.0,
                    7600.0, 3280.0, 2260.0, 3000.0, 2620.0, 3040.0, 1900.0, 4710.0, 3410.0, 6880.0, 5670.0, 1650.0,
                    4040.0, 4330.0, 4320.0, 5170.0, 2800.0, 2590.0, 2870.0, 1130.0, 2320.0, 2080.0, 3120.0, 3480.0,
                    950.0, 3650.0, 2350.0, 5910.0, 2280.0, 3610.0, 1850.0, 1950.0, 3890.0, 4850.0, 2190.0, 4060.0,
                    7690.0, 3260.0, 3630.0, 9650.0, 2960.0, 3260.0, 3110.0, 3760.0,
                ],
            ),
            Column::numeric(
                "Food spending",
                vec![
                    599.0, 497.0, 485.0, 842.0, 578.0, 401.0, 469.0, 482.0, 917.0, 762.0, 447.0, 460.0, 373.0, 544.0,
                    682.0, 520.0, 896.0, 1043.0, 875.0, 663.0, 475.0, 442.0, 1572.0, 470.0, 474.0, 624.0, 1295.0,
                    500.0, 646.0, 487.0, 601.0, 814.0, 410.0, 1059.0, 426.0, 456.0, 526.0, 517.0, 369.0, 424.0, 723.0,
                    411.0, 709.0, 399.0, 619.0, 332.0, 402.0, 320.0, 873.0, 513.0, 419.0, 782.0, 861.0, 456.0, 536.0,
                    543.0, 696.0, 567.0, 359.0, 893.0, 466.0, 461.0, 551.0, 728.0, 837.0, 822.0, 478.0, 554.0, 981.0,
                    489.0, 1007.0, 620.0, 549.0, 496.0, 466.0, 525.0, 473.0, 457.0, 433.0, 602.0, 831.0, 513.0, 745.0,
                    464.0, 367.0, 775.0, 710.0, 809.0, 364.0, 1108.0, 486.0, 325.0, 730.0, 381.0, 683.0, 1285.0, 916.0,
                    660.0, 456.0, 468.0, 640.0, 680.0, 375.0, 657.0, 729.0, 506.0, 468.0, 552.0, 1430.0, 454.0, 581.0,
                    562.0, 739.0, 547.0, 971.0, 543.0, 456.0, 449.0, 631.0, 799.0, 596.0, 573.0, 900.0, 588.0, 735.0,
                    484.0, 524.0, 1138.0, 568.0, 656.0, 810.0, 428.0, 1030.0, 672.0, 1097.0, 512.0, 1295.0, 1040.0,
                    444.0, 812.0, 621.0, 545.0, 766.0, 856.0, 422.0, 1405.0, 525.0, 513.0, 426.0, 940.0, 482.0, 380.0,
                    447.0, 1363.0, 731.0, 747.0, 1221.0, 696.0, 509.0, 449.0, 619.0, 490.0, 541.0, 834.0, 694.0,
                    1460.0, 644.0, 411.0, 601.0, 726.0, 736.0, 936.0, 509.0, 519.0, 631.0, 443.0, 567.0, 437.0, 545.0,
                    484.0, 326.0, 627.0, 468.0, 876.0, 420.0, 620.0, 479.0, 471.0, 647.0, 722.0, 456.0, 636.0, 924.0,
                    632.0, 742.0, 1535.0, 566.0, 558.0, 626.0, 888.0,
                ],
            ),
        ],
    )
}

pub(super) fn food_spending_sample() -> Sample {
    let t = food_spending();
    let mut request =
        RegressionModelRequest::new(RegressionModel::Quantile, col(&t, "Food spending"), vec![col(&t, "Income")]);
    request.quantiles = vec![0.1, 0.25, 0.5, 0.75, 0.9];
    Sample { reports: vec![report(request)], table: t }
}

/// **Simulated** calibration of a sensor against 40 reference values
/// (uniform on 10–100, to 0.1): reading `1.5 + 0.98 reference + N(0, 0.8²)`
/// to 0.01, with gross errors of +14, −11 and +18 added to readings 6, 19
/// and 33. Drawn with `set.seed(707)`.
#[must_use]
pub fn sensor_calibration() -> DataTable {
    table(
        "Sensor calibration (simulated)",
        vec![
            Column::numeric(
                "Reference",
                vec![
                    15.1, 18.0, 19.0, 20.6, 20.7, 21.0, 23.5, 23.8, 24.9, 26.6, 28.5, 31.3, 31.8, 34.2, 34.8, 40.9,
                    47.9, 49.0, 49.4, 51.7, 57.5, 57.9, 60.9, 67.0, 68.5, 69.6, 70.4, 72.9, 78.2, 84.1, 87.1, 88.2,
                    88.4, 88.5, 93.3, 94.1, 95.1, 96.7, 98.3, 99.8,
                ],
            ),
            Column::numeric(
                "Reading",
                vec![
                    15.81, 18.38, 20.15, 21.78, 22.41, 37.88, 24.40, 25.93, 25.51, 27.94, 29.91, 33.18, 33.41, 34.61,
                    35.69, 42.18, 48.19, 49.27, 39.13, 52.13, 56.99, 58.66, 61.32, 67.48, 67.85, 69.53, 72.15, 73.10,
                    78.94, 83.52, 87.01, 88.12, 104.45, 88.13, 92.69, 93.12, 93.87, 97.13, 97.11, 98.78,
                ],
            ),
        ],
    )
}

pub(super) fn sensor_calibration_sample() -> Sample {
    let t = sensor_calibration();
    let request =
        RegressionModelRequest::new(RegressionModel::RobustBisquare, col(&t, "Reading"), vec![col(&t, "Reference")]);
    Sample { reports: vec![report(request)], table: t }
}
