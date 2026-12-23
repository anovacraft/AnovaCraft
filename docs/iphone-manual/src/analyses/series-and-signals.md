# Series and Signals

Equally spaced series and their forecasts, signals and spectra, and images.

Each entry gives what the analysis does, samples that come with a report of it (in **Sample data**), and its form's fields in the order the form shows them. Fields under a heading such as *Options* sit in a group of their own further down the form; a field shown only for some choices says when it appears. Anything the form leaves out takes the same default as the desktop app's dialog.

## Explore

### Series description

Time series plot, autocorrelation, Ljung–Box, unit-root tests.

*In the samples:* Monthly electricity demand (simulated).

- **Series**: a column (continuous), required.
- **Time**: a column (continuous).
- **Observations per cycle**: a whole number of at least 1, left empty at the start.
- **Box–Cox transformation**: one of None (the default), λ by Guerrero's method, or *λ* with a number from -3 to 3, starting at 0 typed.
- **Differences**: a whole number from 0 to 3, starting at 0.
- **Seasonal differences**: a whole number from 0 to 2, starting at 0.
- **Lags**: one of Automatic (the default), or *Up to* with a whole number of at least 1, left empty at the start typed.
- **Bartlett limits**: a switch, off at the start.
- **Unit-root tests (ADF, KPSS)**: a switch, on at the start.
- **Dickey–Fuller terms**: one of Constant (the default), None, Constant and trend; shown when **Unit-root tests (ADF, KPSS)** is on.
- **Spectral density**: a switch, off at the start.
- **Spectrum smoothing**: one of Moderate (3, 3) (the default), None, Light (3), Strong (5, 5), Very strong (7, 7); shown when **Spectral density** is on.
- **Spectrum against**: one of Frequency (the default), Period; shown when **Spectral density** is on.

*Options:*

- **Confidence level**: a number from 0.5 to 0.999, starting at 0.95.

### Decomposition

Classical and STL decomposition.

*In the samples:* Monthly electricity demand (simulated).

- **Series**: a column (continuous), required.
- **Time**: a column (continuous).
- **Observations per cycle**: a whole number of at least 1, left empty at the start.
- **Method**: one of Classical, multiplicative (the default), Classical, additive, STL (LOESS).
- **Seasonal pattern**: one of The same every cycle (the default), or *Span* with a whole number of at least 7, starting at 13 typed; shown when **Method** is *STL (LOESS)*.
- **Robust to outliers**: a switch, off at the start; shown when **Method** is *STL (LOESS)*.

### Trend models

Trend models with forecasts and accuracy measures.

*In the samples:* Product adoption (simulated).

- **Series**: a column (continuous), required.
- **Time**: a column (continuous).
- **Observations per cycle**: a whole number of at least 1, left empty at the start.
- **Model**: one of Linear (the default), Quadratic, Exponential growth, Logistic S-curve, Moving average.
- **Observations averaged**: a whole number from 1 to 500, starting at 3; shown when **Model** is *Moving average*.
- **Periods to forecast**: a whole number from 1 to 1000, starting at 12.

*Options:*

- **Prediction interval level**: a number from 0.5 to 0.999, starting at 0.95.

### Cross-correlation

Cross-correlation of two series with prewhitening.

*In the samples:* Advertising and sales (simulated).

- **Input series**: a column (continuous), required.
- **Output series**: a column (continuous), required.
- **Time**: a column (continuous).
- **Observations per cycle**: a whole number of at least 1, left empty at the start.
- **Lags either way**: one of Automatic (the default), or *Up to* with a whole number of at least 1, left empty at the start typed.
- **Prewhitening**: one of None (the default), Autoregression, order by AIC, or *Autoregression of order* with a whole number from 0 to 50, starting at 1 typed.

*Options:*

- **Confidence level**: a number from 0.5 to 0.999, starting at 0.95.

## Forecasting models

### Exponential smoothing

Exponential smoothing (ETS) with forecasts.

*In the samples:* Hotel occupancy (simulated).

- **Series**: a column (continuous), required.
- **Time**: a column (continuous).
- **Observations per cycle**: a whole number of at least 1, left empty at the start.
- **Periods to forecast**: a whole number from 1 to 1000, starting at 12.
- **Model**: one of Automatic (smallest AICc) (the default), Simple exponential smoothing, Holt linear trend, Damped trend, Holt–Winters, additive seasonality, Holt–Winters, multiplicative seasonality, Custom combination.
- **Errors**: one of Additive (the default), Multiplicative; shown when **Model** is *Custom combination*.
- **Trend**: one of Additive (the default), None, Damped; shown when **Model** is *Custom combination*.
- **Seasonality**: one of None (the default), Additive, Multiplicative; shown when **Model** is *Custom combination*.
- **Consider multiplicative errors and seasonality**: a switch, on at the start; shown when **Model** is *Automatic (smallest AICc)*.
- **Consider damped trends**: a switch, on at the start; shown when **Model** is *Automatic (smallest AICc)*.

*Fixed parameters:*

- **α (level)**: a number, left empty at the start; shown when **Model** is *Simple exponential smoothing* or is *Holt linear trend* or is *Damped trend* or is *Holt–Winters, additive seasonality* or is *Holt–Winters, multiplicative seasonality* or is *Custom combination*.
- **β (slope)**: a number, left empty at the start; shown when **Model** is *Simple exponential smoothing* or is *Holt linear trend* or is *Damped trend* or is *Holt–Winters, additive seasonality* or is *Holt–Winters, multiplicative seasonality* or is *Custom combination*.
- **γ (seasonal)**: a number, left empty at the start; shown when **Model** is *Simple exponential smoothing* or is *Holt linear trend* or is *Damped trend* or is *Holt–Winters, additive seasonality* or is *Holt–Winters, multiplicative seasonality* or is *Custom combination*.
- **φ (damping)**: a number, left empty at the start; shown when **Model** is *Simple exponential smoothing* or is *Holt linear trend* or is *Damped trend* or is *Holt–Winters, additive seasonality* or is *Holt–Winters, multiplicative seasonality* or is *Custom combination*.

*Options:*

- **Interval levels**: numbers, separated by commas or spaces.

### ARIMA

Seasonal ARIMA with forecasts and automatic order search.

*In the samples:* Reactor temperature (simulated), Kiln fuel feed (simulated).

- **Series**: a column (continuous), required.
- **Time**: a column (continuous).
- **Observations per cycle**: a whole number of at least 1, left empty at the start.
- **Periods to forecast**: a whole number from 1 to 1000, starting at 12.
- **Orders**: one of Automatic search (the default), or *p, d, q* with numbers, separated by commas or spaces typed.
- **Stepwise search**: a switch, on at the start; shown when **Orders** is *Automatic search*.
- **Consider a mean or drift**: a switch, on at the start; shown when **Orders** is *Automatic search*.
- **Seasonal P, D, Q**: numbers, separated by commas or spaces; shown when **Orders** is typed.
- **Include a mean or drift**: a switch, off at the start; shown when **Orders** is typed.

*Input series:*

- **Inputs**: a list of rows, each with Input, Delay, Numerator order, Denominator order.

*Options:*

- **Box–Cox transformation**: one of None (the default), λ by Guerrero's method, or *λ* with a number from -3 to 3, starting at 0 typed.
- **Interval levels**: numbers, separated by commas or spaces.

## Signals and spectra

### Smoothing

Savitzky–Golay and other smoothing of x–y curves.

*In the samples:* Machine vibration (simulated), ECG-like signal (simulated).

- **Signal**: a column (continuous), required.
- **Order by**: a column (continuous).
- **One signal per**: a column (any).
- **Method**: one of Savitzky–Golay (the default), Moving average (centred), Moving average (trailing), Exponential, Running median, Running percentile, Gaussian kernel.
- **Window (points)**: a whole number from 3 to 1001, starting at 11; shown when **Method** is *Savitzky–Golay* or is *Moving average (centred)* or is *Running median* or is *Running percentile*.
- **Window (points)**: a whole number from 1 to 1001, starting at 11; shown when **Method** is *Moving average (trailing)*.
- **Degree**: a whole number from 0 to 10, starting at 3; shown when **Method** is *Savitzky–Golay*.
- **Derivative**: a whole number from 0 to 4, starting at 0; shown when **Method** is *Savitzky–Golay*.
- **Weight α**: a number from 0.01 to 1, starting at 0.3; shown when **Method** is *Exponential*.
- **Percentile**: a number from 0 to 100, starting at 50; shown when **Method** is *Running percentile*.
- **Standard deviation (points)**: a number from 0.1 to 200, starting at 2; shown when **Method** is *Gaussian kernel*.

### Derivatives and integrals

Derivatives, integrals and interpolation of x–y curves.

*In the samples:* Machine vibration (simulated).

- **y**: a column (continuous), required.
- **x**: a column (continuous), required.
- **One curve per**: a column (any).
- **Derivative**: one of Central differences (the default), Savitzky–Golay.
- **Window**: a whole number of at least 3, starting at 11; shown when **Derivative** is *Savitzky–Golay*.
- **Degree**: a whole number from 1 to 10, starting at 3; shown when **Derivative** is *Savitzky–Golay*.
- **Integral**: one of Trapezoid rule (the default), Simpson's rule.
- **Resample onto even x**: one of No (the default), Shape-preserving cubic (PCHIP), Linear, Cubic spline, Natural cubic spline.
- **Points**: a whole number from 2 to 100000, starting at 101; shown when **Resample onto even x** is *Shape-preserving cubic (PCHIP)* or is *Linear* or is *Cubic spline* or is *Natural cubic spline*.

### Peak finding and fitting

Baselines, peak finding and multi-peak fits of spectra.

*In the samples:* Raman bands (invented), ECG-like signal (simulated).

- **y (intensity)**: a column (continuous), required.
- **x (position)**: a column (continuous), required.
- **One spectrum per**: a column (any).

*Baseline:*

- **Baseline**: one of arPLS (the default), Asymmetric least squares, SNIP, Known (a column), None.
- **Smoothness λ**: a number of at least 1, starting at 100000; shown when **Baseline** is *arPLS* or is *Asymmetric least squares*.
- **Asymmetry p**: a number from 0.0001 to 0.5, starting at 0.01; shown when **Baseline** is *Asymmetric least squares*.
- **Half-window (points)**: a whole number from 1 to 1000, starting at 20; shown when **Baseline** is *SNIP*.
- **Decreasing windows**: a switch, on at the start; shown when **Baseline** is *SNIP*.
- **Log–log–square-root scale**: a switch, off at the start; shown when **Baseline** is *SNIP*.
- **Baseline column**: a column (continuous), required; shown when **Baseline** is *Known (a column)*.

*Peak finding:*

- **Height at least (× noise)**: a number from 0 to 1000, starting at 3.
- **Prominence at least (× noise)**: a number from 0 to 1000, starting at 5.
- **Peaks at least this far apart**: a number of at least 0, starting at 0.
- **Smooth before searching**: a switch, on at the start.
- **Smoothing window**: a whole number of at least 3, starting at 11; shown when **Smooth before searching** is on.
- **Smoothing degree**: a whole number from 0 to 10, starting at 3; shown when **Smooth before searching** is on.

*Peak fit:*

- **Fit a peak model**: a switch, off at the start, that shows the settings below it.
- **Peak shape**: one of Gaussian (the default), Lorentzian, Pseudo-Voigt, Voigt, Split Gaussian (asymmetric), Split Lorentzian (asymmetric); shown when **Fit a peak model** is on.
- **Baseline under the peaks**: one of Constant (the default), None, Straight line; shown when **Fit a peak model** is on.
- **Number of peaks**: one of The peaks found (the default), or *The most prominent* with a whole number from 1 to 12, starting at 2 typed; shown when **Fit a peak model** is on.
- **Or start at centres**: numbers, separated by commas or spaces; shown when **Fit a peak model** is on.
- **Compare fits with 1, 2, … peaks**: a switch, on at the start; shown when **Fit a peak model** is on.
- **One width for every peak**: a switch, off at the start; shown when **Fit a peak model** is on.
- **Centres**: one of Free (the default), Equally spaced, or *Spaced by* with a number, starting at 10 typed; shown when **Fit a peak model** is on.

### Fourier spectrum

FFT spectrum, periodogram, Welch, spectrogram.

*In the samples:* Test bench signals (simulated).

- **Signal**: a column (continuous), required.
- **Time or position**: a column (continuous).
- **Samples per unit of time**: a number, left empty at the start; shown when **Time or position** is left empty.
- **One signal per**: a column (any).
- **Window**: one of Hann (the default), Rectangular (none), Hamming, Blackman, Flat-top, Kaiser, Tukey.
- **Remove first**: one of The mean (the default), Nothing, A straight-line trend.
- **Zero padding**: one of None (the default), 2×, 4×, 8×.
- **Round up to a power of two**: a switch, off at the start.
- **Power in decibels**: a switch, on at the start.
- **Phase spectrum**: a switch, off at the start.
- **Dominant frequencies listed**: a whole number from 0 to 50, starting at 5.

*Segments:*

- **Welch's averaged spectrum**: a switch, off at the start.
- **Spectrogram**: a switch, off at the start.
- **Segment length**: a whole number from 8 to 1048576, starting at 256.
- **Overlap (%)**: a number from 0 to 95, starting at 50.

*Options:*

- **Spectrum**: one of One-sided (the default), Two-sided.
- **Power as**: one of Density (the default), Power at each frequency.

### Digital filter

IIR and FIR filters, smoothing.

*In the samples:* Test bench signals (simulated).

- **Signal**: a column (continuous), required.
- **Time or position**: a column (continuous).
- **Samples per unit of time**: a number, left empty at the start; shown when **Time or position** is left empty.
- **One signal per**: a column (any).
- **Filter**: one of Butterworth (the default), Chebyshev type I, Chebyshev type II, Elliptic, FIR, windowed sinc, FFT, Notch.
- **Cut-off**: one of Ideal (the default), Smooth; shown when **Filter** is *FFT*.
- **Band**: one of Low pass (the default), High pass, Band pass, Band stop; shown when **Filter** is *Butterworth* or is *Chebyshev type I* or is *Chebyshev type II* or is *Elliptic* or is *FIR, windowed sinc* or is *FFT*.
- **Frequency to remove**: a number, left empty at the start; shown when **Filter** is *Notch*.
- **Cut-off frequency**: a number, left empty at the start; shown when **Band** is *Low pass* or is *High pass*.
- **From**: a number, left empty at the start; shown when **Band** is *Band pass* or is *Band stop*.
- **To**: a number, left empty at the start; shown when **Band** is *Band pass* or is *Band stop*.
- **Order**: a whole number from 1 to 30, starting at 4; shown when **Filter** is *Butterworth* or is *Chebyshev type I* or is *Chebyshev type II* or is *Elliptic*.
- **Order**: a whole number from 1 to 30, starting at 4; shown when **Cut-off** is *Smooth*.
- **Pass-band ripple (dB)**: a number from 0.01 to 20, starting at 1; shown when **Filter** is *Chebyshev type I* or is *Elliptic*.
- **Stop-band attenuation (dB)**: a number from 1 to 200, starting at 40; shown when **Filter** is *Chebyshev type II* or is *Elliptic*.
- **Taps**: a whole number from 3 to 4001, starting at 61; shown when **Filter** is *FIR, windowed sinc*.
- **Window**: one of Hamming (the default), Rectangular (none), Hann, Blackman, Flat-top, Kaiser, Tukey; shown when **Filter** is *FIR, windowed sinc*.
- **Quality factor**: a number from 0.5 to 1000, starting at 30; shown when **Filter** is *Notch*.
- **Zero phase**: a switch, on at the start; shown when **Filter** is *Butterworth* or is *Chebyshev type I* or is *Chebyshev type II* or is *Elliptic* or is *FIR, windowed sinc* or is *Notch*.

### Convolution and correlation

Convolution, cross- and autocorrelation of signals.

*In the samples:* Test bench signals (simulated).

- **Signal**: a column (continuous), required.
- **Time or position**: a column (continuous).
- **Samples per unit of time**: a number, left empty at the start; shown when **Time or position** is left empty.
- **One signal per**: a column (any).
- **Operation**: one of Cross-correlation (the default), Autocorrelation, Convolution with a kernel, Deconvolution by a kernel, Envelope and phase.
- **Second signal**: a column (continuous), required; shown when **Operation** is *Cross-correlation*.
- **Kernel**: a column (continuous), required; shown when **Operation** is *Convolution with a kernel* or is *Deconvolution by a kernel*.
- **Normalisation**: one of Correlation coefficient (the default), Divided by n, Divided by overlap, Raw sums; shown when **Operation** is *Cross-correlation* or is *Autocorrelation*.
- **Lags**: one of A quarter of the length (the default), or *Up to* with a whole number of at least 1, left empty at the start typed; shown when **Operation** is *Cross-correlation* or is *Autocorrelation*.
- **Divide the kernel by its sum**: a switch, on at the start; shown when **Operation** is *Convolution with a kernel*.
- **Method**: one of Wiener (the default), Richardson–Lucy; shown when **Operation** is *Deconvolution by a kernel*.
- **Noise-to-signal ratio**: a number from 0 to 100, starting at 0.01; shown when **Method** is *Wiener*.
- **Iterations**: a whole number from 1 to 10000, starting at 30; shown when **Method** is *Richardson–Lucy*.

### Wavelets

Discrete and continuous wavelet transforms, denoising.

*In the samples:* Test bench signals (simulated).

- **Signal**: a column (continuous), required.
- **Time or position**: a column (continuous).
- **Samples per unit of time**: a number, left empty at the start; shown when **Time or position** is left empty.
- **One signal per**: a column (any).
- **Wavelet**: one of db4 (the default), haar, db1, db2, db3, db5, db6, db7, db8, db9, db10, sym2, sym3, sym4, sym5, sym6, sym7, sym8, sym9, sym10, coif1, coif2, coif3, coif4, coif5.
- **At the ends**: one of Symmetric (mirror) (the default), Periodic, Zeros.
- **Levels**: one of As many as the length allows (the default), or *Set* with a whole number from 1 to 20, starting at 4 typed.
- **Denoise**: a switch, on at the start.
- **Threshold**: one of Universal (the default), SURE, Fixed; shown when **Denoise** is on.
- **Threshold value**: a number of at least 0, starting at 1; shown when **Threshold** is *Fixed*.
- **Shrinkage**: one of Soft (the default), Hard; shown when **Denoise** is on.
- **Noise level from**: one of The finest level (the default), Each level; shown when **Denoise** is on.
- **Scalogram**: a switch, off at the start.
- **Mother wavelet**: one of Morlet (the default), Mexican hat; shown when **Scalogram** is on.
- **Scales**: a whole number from 4 to 200, starting at 48; shown when **Scalogram** is on.

## Images

### Image spectrum

2-D spectrum of an image.

*In the samples:* Machined surface scan (simulated).

- **Value**: a column (continuous), required.
- **x (across)**: a column (continuous), required.
- **y (down)**: a column (continuous), required.
- **One image per**: a column (any).
- **Window**: one of Hann across and down (the default), Radial Hann, None.
- **Padding**: one of None (periodic) (the default), Zeros to a fast size, Mirror.
- **Remove the mean first**: a switch, on at the start.
- **Phase spectrum**: a switch, off at the start.
- **Radial spectrum and power law**: a switch, on at the start.
- **Angular spectrum**: a switch, on at the start.
- **Sectors**: a whole number from 2 to 720, starting at 36; shown when **Angular spectrum** is on.
- **Radial profiles**: a switch, on at the start.
- **Directions (degrees)**: numbers, separated by commas or spaces; shown when **Radial profiles** is on.
- **Wedge half-width (degrees)**: a number from 0 to 90, starting at 0; shown when **Radial profiles** is on.
- **Also along each dominant frequency**: a switch, off at the start; shown when **Radial profiles** is on.
- **Dominant frequencies listed**: a whole number from 0 to 50, starting at 6.
- **Ignore below (fraction of Nyquist)**: a number from 0 to 0.5, starting at 0.02.

### Image frequency filter

Image filters.

*In the samples:* Machined surface scan (simulated).

- **Value**: a column (continuous), required.
- **x (across)**: a column (continuous), required.
- **y (down)**: a column (continuous), required.
- **One image per**: a column (any).
- **Band filter**: one of Low-pass (the default), High-pass, Band-pass, Band-reject, None (notches only).
- **Cut-off**: a number, left empty at the start; shown when **Band filter** is *Low-pass* or is *High-pass*.
- **From**: a number, left empty at the start; shown when **Band filter** is *Band-pass* or is *Band-reject*.
- **To**: a number, left empty at the start; shown when **Band filter** is *Band-pass* or is *Band-reject*.
- **Shape**: one of Butterworth (the default), Ideal (sharp), Gaussian; shown when **Band filter** is *Low-pass* or is *High-pass* or is *Band-pass* or is *Band-reject*.
- **Order**: a number from 0.5 to 20, starting at 2; shown when **Shape** is *Butterworth*.

*Notches:*

- **Notch the strongest**: a whole number from 0 to 20, starting at 0.
- **Notches at**: pairs of numbers (Across, Down).
- **Notch radius**: a number, left empty at the start.
- **Notch shape**: one of Gaussian (the default), Butterworth, Ideal (sharp).
- **Keep only the notched frequencies**: a switch, off at the start.

*Options:*

- **Padding**: one of Mirror (the default), None (periodic), Zeros to a fast size.

### Image registration and deblurring

Image deconvolution and restoration.

*In the samples:* Blurred and shifted scene (simulated).

- **Value**: a column (continuous), required.
- **x (across)**: a column (continuous), required.
- **y (down)**: a column (continuous), required.
- **One image per**: a column (any).
- **Operation**: one of Deblur (the default), Align a second image, 2-D autocorrelation.
- **Blur across (pixels)**: a number from 0.1 to 50, starting at 2; shown when **Operation** is *Deblur*.
- **Blur down (pixels)**: a number from 0.1 to 50, starting at 2; shown when **Operation** is *Deblur*.
- **Method**: one of Wiener filter (the default), Constrained least squares, Richardson–Lucy; shown when **Operation** is *Deblur*.
- **Noise allowance λ**: a number from 0 to 10, starting at 0.01; shown when **Method** is *Wiener filter* or is *Constrained least squares*.
- **Iterations**: a whole number from 1 to 10000, starting at 30; shown when **Method** is *Richardson–Lucy*.
- **Image to align**: a column (continuous), required; shown when **Operation** is *Align a second image*.
- **Precision (1/n pixel)**: a whole number from 1 to 1000, starting at 20; shown when **Operation** is *Align a second image*.
- **Remove the mean first**: a switch, on at the start; shown when **Operation** is *2-D autocorrelation*.
