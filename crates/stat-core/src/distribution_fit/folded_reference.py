import numpy as np
from scipy import stats, optimize
rng=np.random.default_rng(20261218)
x=np.round(np.abs(rng.normal(1.2,1.0,40)),4)
x.sort()
print("X", ",".join(repr(float(v)) for v in x))
m2=np.mean(x**2)
def nll(mu):
    s=np.sqrt(m2-mu*mu); return -np.sum(stats.foldnorm.logpdf(x, mu/s, scale=s))
r=optimize.minimize_scalar(nll,bounds=(0,np.sqrt(m2)*0.999999),method='bounded',options={'xatol':1e-14})
mu=r.x; s=np.sqrt(m2-mu*mu)
# also full 2-D scipy fit
c,loc,sc=stats.foldnorm.fit(x,floc=0)
print("MU",repr(mu),"SIGMA",repr(s),"LL",repr(-r.fun))
print("SCIPYFIT",repr(c*sc),repr(sc))
for t in [0.05,0.5,1.0,2.0,3.5,6.0]:
    print("CDF",t,repr(stats.foldnorm.cdf(t,1.3/0.9,scale=0.9)),repr(stats.foldnorm.logsf(t,1.3/0.9,scale=0.9)),repr(stats.foldnorm.logpdf(t,1.3/0.9,scale=0.9)))
for p in [1e-6,0.00135,0.1,0.5,0.9,0.99865,1-1e-9]:
    print("PPF",repr(p),repr(stats.foldnorm.ppf(p,1.3/0.9,scale=0.9)))
