AnovaCraft validation kit for Windows
=====================================

This folder runs AnovaCraft's whole validation on a Windows PC: every
engine test (about 190,000 comparisons with reference values), the
independent black-box suite inside the app itself (AnovaCraft.exe), and the summary the
validation study quotes. The programs are already built; Rust is not needed.

1. Install Python 3 if it is not installed: https://www.python.org/downloads/
   (tick "Add python.exe to PATH"), or in a terminal:
       winget install Python.Python.3.13
2. The kit comes as several zips (part1-of-N ... partN-of-N). Extract every
   one of them to C:\ (right-click, "Extract All...", type C:\ as the
   destination), so they all fill the same folder:
       C:\AnovaCraftValidation\run-validation.cmd
   (The test programs look for their data there. Any drive works, but the
   folder must sit at the top of the drive with exactly this name.)
3. Double-click run-validation.cmd. Windows may ask whether to run a file
   from the internet: choose "More info", then "Run anyway". The run takes
   about 15 to 40 minutes and prints one line per test program.
4. At the end it names a zip on your Desktop:
       AnovaCraft-<version>-windows-x86_64-validation-results.zip
   Send that file back; it holds the summary, every recorded comparison
   (compressed) and the test logs. Nothing else on the PC is changed; delete
   C:\AnovaCraftValidation afterwards.

If the engine tests finished but a later step went wrong, double-click
run-validation-after-tests.cmd instead: it keeps the engine tests' results
and repeats only the black-box suite, the second references and the summary
(a few minutes).
