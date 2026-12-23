"""Write the Parquet, Stata and SAS transport test files and what pandas
(and, for SAS transport version 8, pyreadstat) reads from them.

Run with pandas, pyarrow and pyreadstat installed:

    python3 make_foreign_files.py

It writes the files next to this script and `foreign_reference.json`, which
`crates/app-model/tests/foreign_files.rs` compares the application's readers
against. Each column in the reference lists its kind (number, text, date,
datetime, time), its values (null for missing; dates and times as seconds
since 1970-01-01, times of day as seconds after midnight) and, for columns
with value labels, the label of each row as pandas converts it.
"""

import datetime as dt
import json
import math
import os
import shutil

import numpy as np
import pandas as pd
import pyarrow as pa
import pyarrow.parquet as pq
import pyreadstat

HERE = os.path.dirname(os.path.abspath(__file__))
EPOCH = pd.Timestamp("1970-01-01")


def path(name):
    return os.path.join(HERE, name)


def base_frame():
    return pd.DataFrame(
        {
            "id": [1, 2, 3, 4, 5, 6, 7],
            "weight": [61.5, np.nan, 72.25, 80.0, -3.125, 1e-7, 123456.789],
            "group": [1, 2, 3, 1, 2, 3, 1],
            "city": ["Zürich", "", "São Paulo", "Oslo", "東京", "Lima", "Cairo"],
            "visit": pd.to_datetime(
                ["2024-01-15", "1959-12-31", None, "2000-02-29", "1960-01-01", "2023-07-04", "1999-12-31"]
            ),
            "stamp": pd.to_datetime(
                [
                    "2024-01-15 08:30:00",
                    "1969-12-31 23:59:59",
                    "2000-02-29 12:00:00.5",
                    None,
                    "1960-01-01 00:00:00",
                    "2023-07-04 18:45:30",
                    "2010-10-10 10:10:10",
                ],
                format="ISO8601",
            ),
        }
    )


def seconds(ts):
    if ts is None or pd.isna(ts):
        return None
    ts = pd.Timestamp(ts)
    if ts.tzinfo is not None:
        ts = ts.tz_convert("UTC").tz_localize(None)
    return (ts - EPOCH) / pd.Timedelta(seconds=1)


def describe(series, kind=None):
    """A reference column from a pandas series."""
    s = series
    if kind is None:
        if pd.api.types.is_datetime64_any_dtype(s):
            kind = "datetime"
        elif pd.api.types.is_bool_dtype(s):
            kind = "number"
        elif pd.api.types.is_numeric_dtype(s):
            kind = "number"
        else:
            kind = "text"
    values = []
    for v in s.tolist():
        if kind in ("date", "datetime"):
            values.append(seconds(v))
        elif kind == "time":
            values.append(None if v is None else v.hour * 3600 + v.minute * 60 + v.second + v.microsecond / 1e6)
        elif kind == "number":
            if v is None or (isinstance(v, float) and math.isnan(v)) or v is pd.NA:
                values.append(None)
            elif isinstance(v, (bool, np.bool_)):
                values.append(1.0 if v else 0.0)
            else:
                values.append(float(v))
        else:
            values.append("" if v is None or (isinstance(v, float) and math.isnan(v)) else str(v))
    return {"name": str(series.name), "kind": kind, "values": values}


REFERENCE = {}


def record(file, frame, kinds=None, labels=None, tables=None):
    kinds = kinds or {}
    cols = []
    for c in frame.columns:
        col = describe(frame[c], kinds.get(c))
        if labels and c in labels:
            col["labels"] = labels[c]
        cols.append(col)
    entry = {"columns": cols, "rows": len(frame)}
    REFERENCE.setdefault(file, []).append(entry)


# ---------------------------------------------------------------- Parquet
def parquet_files():
    df = base_frame()
    df["f32"] = np.array([1.1, 2.5, np.nan, -0.3, 1e10, 0.0, 3.14159], dtype=np.float32)
    df["flag"] = [True, False, True, None, False, True, True]
    df["flag"] = df["flag"].astype("boolean")
    df["level"] = pd.Categorical(["low", "high", "mid", "low", None, "high", "mid"])
    table = pa.Table.from_pandas(df, preserve_index=False)
    for codec in ["snappy", "zstd", "gzip", "none"]:
        name = f"mixed_{codec}.parquet"
        pq.write_table(table, path(name), compression=codec, row_group_size=3)
        back = pd.read_parquet(path(name))
        record(name, back, kinds={"visit": "datetime"})
    # Data page version 2, dictionary off, one row group.
    pq.write_table(table, path("mixed_v2.parquet"), data_page_version="2.0", use_dictionary=False,
                   compression="zstd")
    record("mixed_v2.parquet", pd.read_parquet(path("mixed_v2.parquet")), kinds={"visit": "datetime"})

    # Logical types written directly with pyarrow.
    t = pa.table(
        {
            "i8": pa.array([1, -2, None, 127], pa.int8()),
            "u32": pa.array([0, 4_000_000_000, 7, None], pa.uint32()),
            "u64": pa.array([0, 2**63 + 2**11, 9, 10], pa.uint64()),
            "dec": pa.array([None, *map(__import__("decimal").Decimal, ["123.45", "-0.01", "99999999.99"])],
                            pa.decimal128(10, 2)),
            "dec_big": pa.array(list(map(__import__("decimal").Decimal, ["1.5", "-2.5", "0", "12345678901234567.5"])),
                                pa.decimal128(30, 1)),
            "day": pa.array([dt.date(2024, 2, 29), dt.date(1900, 1, 1), None, dt.date(2100, 12, 31)], pa.date32()),
            "ts_ms": pa.array([0, 1_700_000_000_123, None, -1000], pa.timestamp("ms")),
            "ts_us_utc": pa.array([1, 1_700_000_000_123_456, 5, None], pa.timestamp("us", tz="UTC")),
            "ts_ns": pa.array([1_700_000_000_123_456_789, 0, None, 86_400_000_000_000], pa.timestamp("ns")),
            "tod": pa.array([dt.time(8, 30), dt.time(23, 59, 59, 500000), None, dt.time(0, 0)], pa.time64("us")),
            "tod_ms": pa.array([dt.time(1, 2, 3), None, dt.time(12), dt.time(0, 0, 0, 1000)], pa.time32("ms")),
            "text_large": pa.array(["a", None, "ü", "long " * 10], pa.large_string()),
            "half": pa.array(np.array([1.0, -2.0, 0.333, np.nan], dtype=np.float16), pa.float16()),
            "listcol": pa.array([[1, 2], [], None, [3]], pa.list_(pa.int64())),
            "nested": pa.array([{"a": 1, "b": "x"}, None, {"a": None, "b": "z"}, {"a": 4, "b": None}],
                               pa.struct([("a", pa.int64()), ("b", pa.string())])),
        }
    )
    pq.write_table(t, path("logical_types.parquet"), compression="snappy")
    flat = pa.table({c: t[c] for c in t.column_names if c not in ("listcol", "nested")})
    back = flat.to_pandas()
    kinds = {"day": "date", "tod": "time", "tod_ms": "time", "dec": "number", "dec_big": "number"}
    record("logical_types.parquet", back.assign(**{
        "day": pd.to_datetime(back["day"]),
    }), kinds=kinds)
    # The struct's fields, flattened.
    nested = t["nested"].combine_chunks()
    REFERENCE["logical_types.parquet"][0]["columns"] += [
        {"name": "nested.a", "kind": "number", "values": [1.0, None, None, 4.0]},
        {"name": "nested.b", "kind": "text", "values": ["x", "", "z", ""]},
    ]
    # Legacy INT96 timestamps (older Spark and Impala files).
    t96 = pa.table({"when": pa.array([1_700_000_000_123_456_789, None, -86_400_000_000_000], pa.timestamp("ns"))})
    pq.write_table(t96, path("int96.parquet"), use_deprecated_int96_timestamps=True)
    record("int96.parquet", pd.read_parquet(path("int96.parquet")))


# ---------------------------------------------------------------- Stata
GROUP_LABELS = {1: "Control", 2: "Low dose", 3: "High dose"}


def stata_reference(name):
    raw = pd.read_stata(path(name), convert_categoricals=False)
    labelled = pd.read_stata(path(name), convert_categoricals=True)
    labels = {}
    for c in raw.columns:
        if isinstance(labelled[c].dtype, pd.CategoricalDtype):
            labels[c] = ["" if pd.isna(v) else str(v) for v in labelled[c].tolist()]
    kinds = {}
    for c in raw.columns:
        if pd.api.types.is_datetime64_any_dtype(raw[c]):
            kinds[c] = "datetime"
    record(name, raw, kinds=kinds, labels=labels)


def stata_files():
    df = base_frame()
    df["f32"] = np.array([1.1, 2.5, np.nan, -0.3, 1e10, 0.0, 3.14159], dtype=np.float32)
    df["small"] = np.array([1, -5, 100, -127, 0, 7, 9], dtype=np.int8)
    df["mid"] = np.array([1000, -32000, 32740, 0, 5, 6, 7], dtype=np.int16)
    df["big"] = np.array([2_000_000_000, -7, 0, 1, 2, 3, 4], dtype=np.int32)
    df["note"] = ["short", "a much longer piece of text " * 4, "", "x", "y", "z", "w"]
    dates = {"visit": "td", "stamp": "tc"}
    for version, order in [(114, "<"), (114, ">"), (117, "<"), (117, ">"), (118, "<"), (118, ">"), (119, "<")]:
        frame = df.copy()
        if version < 118:
            # Formats before 118 hold Latin-1 text.
            frame["city"] = ["Zürich", "", "São Paulo", "Oslo", "Tromsø", "Lima", "Cairo"]
        name = f"study_{version}_{'msf' if order == '>' else 'lsf'}.dta"
        kwargs = {"convert_dates": dates, "version": version, "byteorder": order, "write_index": False,
                  "value_labels": {"group": GROUP_LABELS}, "data_label": "Study file",
                  "variable_labels": {"weight": "Body weight (kg)"}}
        if version >= 117:
            kwargs["convert_strl"] = ["note"]
        frame.to_stata(path(name), **kwargs)
        stata_reference(name)

    # Formats 113 and 115 and extended missing values, written by pyreadstat
    # (ReadStat).
    old = pd.DataFrame({
        "id": [1.0, 2.0, 3.0, 4.0],
        "score": [10.5, "a", np.nan, "z"],
        "grade": [1, 2, 1, 2],
        "name": ["Ann", "Bo", "", "Dee"],
        "day": [dt.date(2020, 5, 17), None, dt.date(1960, 1, 1), dt.date(1955, 3, 3)],
    })
    old["score"] = old["score"].astype(object)
    for version, code in [(8, 113), (12, 115), (14, 118)]:
        name = f"readstat_{code}.dta"
        pyreadstat.write_dta(old, path(name), version=version,
                             variable_value_labels={"grade": {1: "Pass", 2: "Fail"}},
                             missing_user_values={"score": ["a", "z"]},
                             column_labels=["Identifier", "Score", "Grade", "Name", "Day"])
        stata_reference(name)


# ---------------------------------------------------------------- SAS transport
def transport_files():
    df = pd.DataFrame({
        "ID": [1.0, 2.0, 3.0, 4.0, 5.0],
        "DOSE": [0.1, 2.5, np.nan, -1e-5, 1e12],
        "ARM": ["Placebo", "Active", "", "Active", "Placebo"],
        "VISIT": [dt.date(2021, 3, 4), dt.date(1959, 12, 31), None, dt.date(1960, 1, 1), dt.date(2000, 2, 29)],
        "SEEN": [dt.datetime(2021, 3, 4, 9, 15), None, dt.datetime(1960, 1, 1), dt.datetime(1999, 12, 31, 23, 59, 59),
                 dt.datetime(2000, 1, 1, 0, 0, 1)],
    })
    pyreadstat.write_xport(df, path("trial_v5.xpt"), file_format_version=5, table_name="TRIAL",
                           column_labels=["Subject", "Dose (mg)", "Arm", "Visit date", "Seen at"])
    raw = pd.read_sas(path("trial_v5.xpt"), format="xport", encoding="utf-8")
    rd, _ = pyreadstat.read_xport(path("trial_v5.xpt"))
    REFERENCE["trial_v5.xpt"] = []
    record("trial_v5.xpt", rd.assign(VISIT=pd.to_datetime(rd["VISIT"])), kinds={"VISIT": "date", "SEEN": "datetime"})
    # pandas reads the same raw numbers (days and seconds since 1960).
    REFERENCE["trial_v5.xpt"][0]["pandas_raw"] = {c: describe(raw[c])["values"] for c in ["ID", "DOSE", "VISIT", "SEEN"]}

    long = df.rename(columns={"DOSE": "dose_in_milligrams_per_kilogram"}).drop(columns=["VISIT", "SEEN"])
    pyreadstat.write_xport(long, path("trial_v8.xpt"), file_format_version=8, table_name="TRIAL_LONG_NAME",
                           column_labels=["Subject", "A dose label that is longer than forty characters", "Arm"])
    rd, meta = pyreadstat.read_xport(path("trial_v8.xpt"))
    record("trial_v8.xpt", rd)

    # A library with two data sets: the second member's records appended
    # after the first's (the library header appears once).
    small = pd.DataFrame({"X": [1.0, 2.0, 3.0], "C": ["a", "bb", "ccc"]})
    pyreadstat.write_xport(small, path("_second.xpt"), file_format_version=5, table_name="SECOND")
    first = open(path("trial_v5.xpt"), "rb").read()
    second = open(path("_second.xpt"), "rb").read()[3 * 80:]
    with open(path("two_members.xpt"), "wb") as f:
        f.write(first + second)
    os.remove(path("_second.xpt"))
    REFERENCE["two_members.xpt"] = [REFERENCE["trial_v5.xpt"][0]]
    record("two_members.xpt", small)


parquet_files()
stata_files()
transport_files()
with open(path("foreign_reference.json"), "w", encoding="utf-8") as f:
    json.dump({"generated_by": f"pandas {pd.__version__}, pyarrow {pa.__version__}, pyreadstat {pyreadstat.__version__}",
               "files": REFERENCE}, f, indent=1, ensure_ascii=False)
print("wrote", len(REFERENCE), "files")
