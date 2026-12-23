# Multivariate

Many columns at once. Tap **New analysis ▸ Multivariate**.

## Relationships

**Outlier distances** finds rows that are unusual on several columns
together, even when no single value is odd. **Item analysis** checks a
questionnaire scale: how well its items hang together (Cronbach's alpha).

## Reduce dimensions

**Principal components** boils many columns down to a few new ones that
keep most of the variation, with plots of the rows and columns on them.
*Try it:* sample *Flower measurements*. **Factor analysis** looks for a
few hidden factors behind many measurements. *Try it:* sample *Ability
tests*. **Correspondence analysis** maps the rows and columns of a table
of counts. **Dimension reduction (MDS, t-SNE, UMAP)** and **Principal
coordinates** draw maps where similar rows sit close together.

## Clusters

**Clustering** (k-means or hierarchical) finds natural groups of rows.
**Gaussian mixture clustering** does the same with groups of any shape and
chooses their number. *Try it:* sample *Cell populations*. **Latent class
analysis** finds groups from answers to categorical questions. *Try it:*
sample *Symptom checklist*.

## Groups

**Multivariate analysis of variance** compares groups on several
responses at once. *Try it:* sample *Plastic film*. **Discriminant
analysis** classifies rows into known groups and shows what separates
them. *Try it:* sample *Honey origins*.

## Curves

**Functional data** treats each row's curve (a profile over time) as one
observation: smooths them, lines them up and finds their main shapes.
*Try it:* sample *Exotherm profiles*.

## Text

**Text exploration** lists the words and phrases of a text column, with a
word cloud. **Topic model** finds the topics the texts talk about.
**Sentiment scores** rates each text as positive or negative. *Try it:*
sample *Espresso machine reviews*.

## Missing values

**Impute missing values** fills the gaps with estimates, once or several
times so that later results allow for the uncertainty.
