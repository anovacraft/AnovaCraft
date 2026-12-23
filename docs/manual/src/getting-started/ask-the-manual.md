# Ask the manual

Help ▸ Ask the manual… (F1, or **Ask the manual** on the start page) finds
the parts of this manual and the Quick Guide that answer a question typed in
your own words, such as *how do I compare two groups?*, *bell curve* or
*save a graph as a picture*. It works offline and uses no AI model: the
answers are the manuals' own sections, shown as they are written.

![Ask the manual with the question "line of best fit": the sections found on the left, the Reference Manual's Linear model section on the right with its Open Model ▸ Linear models ▸ Linear model… button](../images/ask-the-manual.png)

## Asking

Type in the box at the top; results update as you type. Before anything is
typed, a few example questions are offered; click one to try it. The list
on the left shows the five best sections from both books, each with its
heading, the book and page it comes from, and the sentence that matches best,
with the matched words marked. Click a result to read it on the right.

The section on the right is shown in full, with the words you searched for
marked. A link in it opens the section it points to in the same place; **‹
Back** returns. Pictures are not shown here (their captions are); **Open the
Quick Guide (PDF)** or **Open the Reference Manual (PDF)** opens the whole
book with its pictures.

When the section names a menu item, such as Model ▸ Linear models ▸ Linear model…, a button
**Open Model ▸ Linear models ▸ Linear model…** runs that item, just as choosing it from the
menu bar would, so its dialog opens beside the window. A button is greyed out
while its item cannot be used, for example when an analysis needs an open
table.

## How sections are found

Each page of both manuals is split at its headings into sections, and every
section is indexed when the window is first opened. Words are matched on their
stems (*fitting*, *fits* and *fitted* all match *fit*), common words such as
*the* or *how* are ignored, and a section's heading and page title count more
than its text. Sections are ranked by Okapi BM25 (Robertson and Zaragoza,
2009), which favours sections where the words you typed are frequent but rare
elsewhere, and two words that appear side by side score more than the same
words apart.

Your question is widened in three ways, each counting less than the words you
typed:

- **Everyday words.** A built-in list maps everyday words and phrases to the
  manuals' terms: *average* to mean, *bell curve* to normal distribution,
  *line of best fit* to linear regression, *crosstab* to contingency table,
  *before and after* to paired, *merge* to join, and several hundred more. The
  terms added are listed under the box as *Also searched for*.
- **Typing in progress.** The last word, while you are still typing it, also
  matches the words it begins: *regre* finds regression.
- **Spelling.** A word the manuals never use is replaced by the most common
  word one letter away (two for longer words), counting two swapped letters
  as one change: *anvoa* finds ANOVA. The correction is shown under the box.

The search reads the manuals built into this version of the app, so it always
describes the features you have. The method and its tests are recorded in
the repository's validation record (`docs/validation.md`, *Ask the manual*).
