"""Write the simulated clinic study as Stata, Parquet and SAS transport files
(clinic_study.dta, clinic_study.parquet, clinic_study.xpt).

Needs pandas, pyarrow and pyreadstat. Sixty patients in three arms; systolic
blood pressure falls with dose. Arm is coded 1, 2, 3 with value labels in the
Stata file, a category in the Parquet file and text in the SAS file.
"""

import datetime as dt
import os

import numpy as np
import pandas as pd
import pyreadstat

HERE = os.path.dirname(os.path.abspath(__file__))
rng = np.random.default_rng(20261218)
n = 60
arm = np.repeat([1, 2, 3], n // 3)
age = rng.integers(35, 76, n)
sex = rng.choice(["F", "M"], n)
baseline = rng.normal(150, 12, n).round(1)
effect = np.choose(arm - 1, [0.0, -8.0, -15.0])
week8 = (baseline + effect + 0.2 * (age - 55) + rng.normal(0, 7, n)).round(1)
week8[[7, 31]] = np.nan  # two patients missed the visit
start = dt.date(2025, 3, 3)
enrolled = [start + dt.timedelta(days=int(d)) for d in rng.integers(0, 120, n)]
labels = {1: "Placebo", 2: "Low dose", 3: "High dose"}

frame = pd.DataFrame({
    "patient": np.arange(1, n + 1),
    "arm": arm,
    "age": age,
    "sex": sex,
    "enrolled": pd.to_datetime(enrolled),
    "sbp_base": baseline,
    "sbp_week8": week8,
})
frame.to_stata(os.path.join(HERE, "clinic_study.dta"), version=118, write_index=False,
               convert_dates={"enrolled": "td"}, value_labels={"arm": labels},
               data_label="Simulated blood pressure trial")

parquet = frame.assign(arm=pd.Categorical(frame["arm"].map(labels), categories=list(labels.values())),
                       enrolled=frame["enrolled"].dt.date)
parquet.to_parquet(os.path.join(HERE, "clinic_study.parquet"), index=False, compression="zstd")

sas = frame.assign(arm=frame["arm"].map(labels)).rename(columns=str.upper)
sas = sas.rename(columns={"SBP_BASE": "SBPBASE", "SBP_WEEK8": "SBPWK8"})
sas["ENROLLED"] = sas["ENROLLED"].dt.date
pyreadstat.write_xport(sas, os.path.join(HERE, "clinic_study.xpt"), file_format_version=5, table_name="CLINIC",
                       variable_format={"ENROLLED": "DATE9"})
print("wrote clinic_study.dta, .parquet and .xpt")
