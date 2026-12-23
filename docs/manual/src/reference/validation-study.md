# Validation study

Help ▸ Validation study opens a paper, built into the app as a PDF, that
reports how the accuracy of AnovaCraft's results was established and what
accuracy they reach, for the version you have. It stands on its own: it names no other project
document, and its appendices give everything needed to repeat it from the
published source code. It covers:

- **every routine** (Appendix B, generated from `docs/validation.md`): the
  reference it is checked against (certified, exact, published,
  independent software or properties), the tolerance, the test and the
  recorded comparisons;
- the **accuracy achieved**, measured by the log relative error (about the
  number of significant digits that agree with the reference), by kind of
  evidence, by area and for each NIST Statistical Reference Dataset;
- the **stress tests**: Wilkinson's statistics quiz, a sweep of the
  distribution functions to probabilities of 10⁻³⁰⁰ against 50-digit
  references, and a battery of tests of the random-number generator and of
  every distribution's random draws;
- the **report values** checked by an independent black-box suite through
  the scripting interface, both as reports show them (rounded) and at full
  precision (`full_precision(true)` in a script); every case is listed with
  its reference in Appendix C;
- machine-learning and simulation methods, the platforms tested (each
  with its operating system, processor, compiler, build profile and the
  application's SHA-256), and the study's limitations;
- the replication protocol (Appendix A) and the reference software with
  versions (Appendix D).

The paper states results only. It does not describe how the code or the
references changed while the study was made.
