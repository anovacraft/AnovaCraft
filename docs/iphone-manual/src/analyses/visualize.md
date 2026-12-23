# Visualize

The graph builder and plots of three columns. The graph builder has a page of its own: [Graph builder](../more/graph-builder.md).

Each entry gives what the analysis does, samples that come with a report of it (in **Sample data**), and its form's fields in the order the form shows them. Fields under a heading such as *Options* sit in a group of their own further down the form; a field shown only for some choices says when it appears. Anything the form leaves out takes the same default as the desktop app's dialog.

## Graph canvas

Graph canvas: points, fits, bars, boxes, histograms by column roles.

*In the samples:* Flower measurements (simulated), Shaft diameters (simulated), Tablet hardness (simulated).

- **X**: one or more columns (any), required.
- **Y**: one or more columns (any).
- **Colour**: a column (any).

*More roles:*

- **Right Y**: one or more columns (continuous).
- **Size**: a column (continuous).
- **Shape**: a column (any).
- **Overlay**: a column (any).
- **Label**: a column (any).
- **Wrap panels by**: a column (any).
- **Panel columns by**: a column (any).
- **Panel rows by**: a column (any).
- **Pages by**: a column (any).
- **Frequency**: a column (continuous).
- **Weight**: a column (continuous).

*Chart:*

- **Chart**: one of Panels with layers (the default), Scatterplot matrix, Scatter with margin histograms, Multi-vari chart, Estimation plot, Parallel coordinates, Clustered heat map, Treemap, Pie chart, Radar chart, Polar chart, Wind rose, Ternary plot, Waterfall chart, Ridgeline plot, Vector field, Sankey diagram, Chord diagram, Network.
- **Donut**: a switch, off at the start; shown when **Chart** is *Pie chart*.
- **Size by sum**: a switch, off at the start; shown when **Chart** is *Treemap* or is *Sankey diagram* or is *Chord diagram* or is *Pie chart*.
- **Labels**: a switch, on at the start; shown when **Chart** is *Treemap* or is *Sankey diagram* or is *Chord diagram* or is *Network* or is *Pie chart* or is *Waterfall chart*.
- **Standardize columns**: a switch, on at the start; shown when **Chart** is *Clustered heat map*.
- **Cluster rows**: a switch, on at the start; shown when **Chart** is *Clustered heat map*.
- **Cluster columns**: a switch, on at the start; shown when **Chart** is *Clustered heat map*.
- **Linkage**: one of Average (the default), Complete, Single, Ward; shown when **Chart** is *Clustered heat map*.
- **Show values**: a switch, off at the start; shown when **Chart** is *Clustered heat map*.
- **Layout iterations**: a whole number from 1 to 5000, starting at 500; shown when **Chart** is *Network*.
- **Seed**: a whole number from 0 to 1000000000000000, starting at 1; shown when **Chart** is *Network*.
- **Group means**: a switch, off at the start; shown when **Chart** is *Radar chart*.
- **Fill**: a switch, off at the start; shown when **Chart** is *Radar chart*.
- **Angles**: one of Degrees clockwise from north (the default), Degrees anticlockwise from east, Radians anticlockwise from east; shown when **Chart** is *Polar chart*.
- **Connect points**: a switch, off at the start; shown when **Chart** is *Polar chart*.
- **Sectors**: a whole number from 4 to 72, starting at 16; shown when **Chart** is *Wind rose*.
- **Percentages**: a switch, on at the start; shown when **Chart** is *Wind rose*.
- **Total bar**: a switch, on at the start; shown when **Chart** is *Waterfall chart*.
- **Ridge height (%)**: a whole number from 20 to 400, starting at 150; shown when **Chart** is *Ridgeline plot*.
- **Rug**: a switch, on at the start; shown when **Chart** is *Ridgeline plot*.
- **Arrow length (%)**: a whole number from 10 to 1000, starting at 100; shown when **Chart** is *Vector field*.
- **Interval**: one of BCa bootstrap (the default), Welch t; shown when **Chart** is *Estimation plot*.
- **Confidence**: one of 95% (the default), 90%, 99%; shown when **Chart** is *Estimation plot*.
- **Resamples**: a whole number from 200 to 100000, starting at 5000; shown when **Chart** is *Estimation plot*.
- **Seed**: a whole number from 0 to 1000000000000000, starting at 1; shown when **Chart** is *Estimation plot*.
- **Reference group**: text; shown when **Chart** is *Estimation plot*.

*Layers:*

- **Points**: a switch, on at the start, that shows the settings below it.
- **Jitter**: one of Uniform (the default), None, Normal, Swarm; shown when **Points** is filled in.
- **Jitter width**: a number from 0 to 1, starting at 0.25; shown when **Points** is filled in.
- **Fit line**: a switch, off at the start, that shows the settings below it.
- **Degree**: a whole number from 1 to 5, starting at 1; shown when **Fit line** is filled in.
- **Confidence band**: a switch, on at the start; shown when **Fit line** is filled in.
- **Prediction band**: a switch, off at the start; shown when **Fit line** is filled in.
- **Confidence**: one of 95% (the default), 90%, 99%; shown when **Fit line** is filled in.
- **Equation**: a switch, off at the start; shown when **Fit line** is filled in.
- **R²**: a switch, on at the start; shown when **Fit line** is filled in.
- **p-value**: a switch, off at the start; shown when **Fit line** is filled in.
- **Smoother**: a switch, off at the start, that shows the settings below it.
- **Method**: one of Smoothing spline (the default), LOESS; shown when **Smoother** is filled in.
- **Spline λ**: a number of at least 0, starting at 0.001; shown when **Smoother** is filled in.
- **LOESS span**: a number from 0.05 to 4, starting at 0.75; shown when **Smoother** is filled in.
- **LOESS degree**: a whole number from 1 to 2, starting at 2; shown when **Smoother** is filled in.
- **Confidence band**: a switch, off at the start; shown when **Smoother** is filled in.
- **Box plot**: a switch, off at the start, that shows the settings below it.
- **Outliers**: a switch, on at the start; shown when **Box plot** is filled in.
- **Notches**: a switch, off at the start; shown when **Box plot** is filled in.
- **Violin**: a switch, off at the start, that shows the settings below it.
- **Bandwidth scale**: a number from 0.05 to 20, starting at 1; shown when **Violin** is filled in.
- **Quartiles**: a switch, on at the start; shown when **Violin** is filled in.
- **Summary**: a switch, off at the start, that shows the settings below it.
- **Statistic**: one of Mean (the default), Median, Sum, Count, Minimum, Maximum, Standard deviation; shown when **Summary** is filled in.
- **Error bars**: one of None (the default), ± standard error, Confidence interval, ± standard deviation; shown when **Summary** is filled in.
- **Confidence**: one of 95% (the default), 90%, 99%; shown when **Summary** is filled in.
- **Bars**: a switch, off at the start, that shows the settings below it.
- **Statistic**: one of Mean (the default), Median, Sum, Count, Minimum, Maximum, Standard deviation; shown when **Bars** is filled in.
- **Layout**: one of Side by side (the default), Stacked, Stacked to 100%, Lollipops; shown when **Bars** is filled in.
- **Error bars**: one of None (the default), ± standard error, Confidence interval, ± standard deviation; shown when **Bars** is filled in.
- **Confidence**: one of 95% (the default), 90%, 99%; shown when **Bars** is filled in.
- **Value labels**: a switch, off at the start; shown when **Bars** is filled in.
- **Line**: a switch, off at the start, that shows the settings below it.
- **Connect**: one of Rows in table order (the default), Rows in horizontal order, A statistic at each position; shown when **Line** is filled in.
- **Statistic**: one of Mean (the default), Median, Sum, Count, Minimum, Maximum, Standard deviation; shown when **Line** is filled in.
- **Fill**: one of Lines only (the default), Area under each line, Stacked areas; shown when **Line** is filled in.
- **Heat map**: a switch, off at the start, that shows the settings below it.
- **Statistic**: one of Mean (the default), Median, Sum, Count, Minimum, Maximum, Standard deviation; shown when **Heat map** is filled in.
- **Value labels**: a switch, on at the start; shown when **Heat map** is filled in.
- **Histogram**: a switch, off at the start, that shows the settings below it.
- **Bins**: a whole number from 1 to 1000, left empty at the start; shown when **Histogram** is filled in.
- **Bin width**: a number of at least 0, left empty at the start; shown when **Histogram** is filled in.
- **Stacked**: a switch, off at the start; shown when **Histogram** is filled in.
- **Density scale**: a switch, off at the start; shown when **Histogram** is filled in.
- **Dot plot**: a switch, off at the start, that shows the settings below it.
- **Dot width**: a number, left empty at the start; shown when **Dot plot** is filled in.
- **Probability plot**: a switch, off at the start, that shows the settings below it.
- **Distribution**: one of Normal (the default), Lognormal, Lognormal with threshold, Exponential, Exponential with threshold, Weibull, Weibull with threshold, Gamma, Gamma with threshold, Logistic, Log-logistic, Log-logistic with threshold, Smallest extreme value, Largest extreme value, Folded normal; shown when **Probability plot** is filled in.
- **Confidence band**: a switch, on at the start; shown when **Probability plot** is filled in.
- **Confidence**: one of 95% (the default), 90%, 99%; shown when **Probability plot** is filled in.
- **ECDF**: a switch, off at the start, that shows the settings below it.
- **Confidence band**: a switch, off at the start; shown when **ECDF** is filled in.
- **Confidence**: one of 95% (the default), 90%, 99%; shown when **ECDF** is filled in.
- **Ellipse**: a switch, off at the start, that shows the settings below it.
- **Coverage**: numbers, separated by commas or spaces; shown when **Ellipse** is filled in.
- **Correlation**: a switch, on at the start; shown when **Ellipse** is filled in.
- **Contours**: a switch, off at the start, that shows the settings below it.
- **Fractions**: numbers, separated by commas or spaces; shown when **Contours** is filled in.
- **Bandwidth scale**: a number from 0.05 to 20, starting at 1; shown when **Contours** is filled in.
- **Filled**: a switch, off at the start; shown when **Contours** is filled in.
- **Bins**: a switch, off at the start, that shows the settings below it.
- **Hexagons**: a switch, on at the start; shown when **Bins** is filled in.
- **Bins**: a whole number from 2 to 200, starting at 20; shown when **Bins** is filled in.
- **Hulls**: a switch, off at the start, that shows the settings below it.
- **Fill**: a switch, on at the start; shown when **Hulls** is filled in.
- **Formula**: a switch, off at the start, that shows the settings below it.
- **Formulas**: words, separated by commas; shown when **Formula** is filled in.
- **Brackets**: a switch, off at the start, that shows the settings below it.
- **Test**: one of Tukey–Kramer (the default), Games–Howell, Holm-adjusted t, Dunnett; shown when **Brackets** is filled in.
- **Label**: one of p-value and stars (the default), p-value, Stars; shown when **Brackets** is filled in.
- **Significant pairs only**: a switch, off at the start; shown when **Brackets** is filled in.
- **Significance level α**: a number from 0.000001 to 0.5, starting at 0.05; shown when **Brackets** is filled in.

*Axes:*

- **X scale**: one of Linear (the default), Log (base 10), Log (natural), Square root, Logit, Reciprocal.
- **Y scale**: one of Linear (the default), Log (base 10), Log (natural), Square root, Logit, Reciprocal.

## 3-D scatter plot

3-D scatter plot.

*In the samples:* Hillside survey (invented).

- **Across (x)**: a column (continuous), required.
- **Depth (y)**: a column (continuous), required.
- **Up (z)**: a column (continuous), required.
- **Colour**: a column (any).
- **Size**: a column (continuous).
- **Shape**: a column (any).

*View:*

- **Drop lines**: a switch, off at the start.
- **Turn (°)**: a number, starting at -35.
- **Tilt (°)**: a number, starting at 30.

## Contour and surface plot

Contour and surface plot of data.

*In the samples:* Hillside survey (invented).

- **Across (x)**: a column (continuous), required.
- **Depth (y)**: a column (continuous), required.
- **Response**: a column (continuous), required.
- **Surface**: one of Triangulation (linear) (the default), Thin-plate spline (through the data), Smoothing thin-plate spline.

*More:*

- **Grid divisions**: a whole number from 8 to 120, starting at 40.

*View:*

- **Contour levels**: a whole number from 1 to 40, starting at 10.
- **Contour plot**: a switch, on at the start.
- **Filled contours**: a switch, on at the start.
- **Surface**: a switch, on at the start.
- **Contours on the surface**: a switch, on at the start.
- **Contour map on the floor**: a switch, on at the start.
- **Observations**: a switch, on at the start.
- **Turn (°)**: a number, starting at -35.
- **Tilt (°)**: a number, starting at 30.

## Image plot

Image plot of a pixel table.

- **Across (x)**: a column (continuous), required.
- **Down (y)**: a column (continuous), required.
- **Value**: a column (continuous), required.
- **Colours**: one of Grey (the default), Sequential (blue to yellow), Heat (yellow to red), Spectrum (blue to red), Diverging (blue, neutral, red).
- **Reverse the colours**: a switch, on at the start.
- **Colour range**: numbers, separated by commas or spaces.
- **Vertical axis**: one of Downwards (the default), Upwards.
- **Equal scale**: a switch, on at the start.
