library(lmtest)
options(digits=17)
# Case 1: NIST-style data with replicates (lack of fit) -- Draper&Smith style
x <- c(1,1,2,3,3,3,4,5,5,6,7,7,8)
y <- c(2.1,2.5,3.9,6.1,5.7,6.4,7.2,8.5,9.9,10.4,13.0,12.1,13.9)
f1 <- lm(y ~ x); f2 <- lm(y ~ factor(x))
a <- anova(f1,f2); print(a)
cat("LOF", a$`Sum of Sq`[2], a$F[2], a$`Pr(>F)`[2], a$RSS[2], a$Res.Df[2], "\n")
# DW exact
d <- dwtest(f1, exact=TRUE); cat("DW1", d$statistic, d$p.value, "\n")
d <- dwtest(f1, exact=TRUE, alternative="less"); cat("DW1less", d$p.value, "\n")
b <- bptest(f1); cat("BP1", b$statistic, b$p.value, "\n")
# Case 2: two predictors, n=40, autocorrelated
set.seed(7); n<-40; x1<-seq(1,n); x2<-sin(x1/3)+rnorm(n,0,.3); e<-as.numeric(arima.sim(list(ar=0.6),n)); y2<-1+0.3*x1+2*x2+e*(1+x1/40)
f <- lm(y2~x1+x2)
d <- dwtest(f, exact=TRUE); cat("DW2", d$statistic, d$p.value, "\n")
b <- bptest(f); cat("BP2", b$statistic, b$p.value, "\n")
write.csv(data.frame(x1=x1,x2=x2,y=y2), "/tmp/ref/case2.csv", row.names=FALSE)
# Case 3: n=500 normal approx
set.seed(11); n<-500; z1<-rnorm(n); z2<-runif(n); y3<-z1+z2+rnorm(n)
f <- lm(y3~z1+z2)
d <- dwtest(f, exact=FALSE); cat("DW3", d$statistic, d$p.value, "\n")
write.csv(data.frame(x1=z1,x2=z2,y=y3), "/tmp/ref/case3.csv", row.names=FALSE)
# no intercept case
f <- lm(y ~ x - 1); d <- dwtest(f, exact=TRUE); cat("DW4", d$statistic, d$p.value, "\n")
