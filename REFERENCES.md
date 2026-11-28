# References and Citations

This page owns bibliographic records and stable citation anchors. Model assumptions, coupling normalization, and evidence limits belong to
[Scientific Basis and Scope](docs/scientific-basis.md); [README](README.md) owns project selection and getting started.

## Contents

- [Topic-to-source index](#topic-to-source-index)
- [How to Cite This Library](#how-to-cite-this-library)
- [AI-Assisted Development Tools](#ai-assisted-development-tools)
- [Computational Geometry and Delaunay Triangulations](#computational-geometry-and-delaunay-triangulations)
- [Discrete Approaches to General Relativity](#discrete-approaches-to-general-relativity)
- [Foundational Causal Dynamical Triangulations Theory](#foundational-causal-dynamical-triangulations-theory)
- [Monte Carlo Methods in Quantum Gravity](#monte-carlo-methods-in-quantum-gravity)
- [Numerical Methods and Performance](#numerical-methods-and-performance)

## Topic-to-source index

| Topic | Sources and their role |
| --- | --- |
| 1+1 model and critical coupling | [Ambjørn and Loll][refs-mh] and [exact benchmarks][refs-exact] |
| Action | [Regge calculus](#regge-calculus-and-discrete-action): original formulation and background |
| CDT framework | [Original CDT framework](#original-cdt-framework) and [reviews](#comprehensive-reviews): physics foundations |
| Finite-volume uncertainty | [Block resampling and Monte Carlo coverage](#block-resampling-and-monte-carlo-coverage) and [multiple testing](#multiple-testing) |
| Floating-point action evaluation | [Shewchuk and Ogita et al.](#numerical-methods-and-performance) on retaining sum and product roundoff |
| Geometry backend | [Delaunay](#computational-geometry-and-delaunay-triangulations): implementation dependency with its own bibliography |
| Local moves | [Alexander and Pachner](#ergodic-moves-and-alexander-moves): combinatorial foundations, not a proof of constrained-kernel ergodicity |
| Proposal-family sampling | [Hamilton apportionment and discrete inversion](#proposal-family-sampling) |
| Profiles and dimensions | [Volume and dimension studies][refs-observables]: scientific definitions and studies |
| Simulation practice | [CDT simulations and ensembles](#cdt-simulation-implementation-and-ensembles): algorithms; CDT++ is implementation lineage |
| Generic sampling | [MCMC framework](#generic-mcmc-framework): backend ownership; [Hastings][refs-mh]: original acceptance correction |

[refs-mh]: #metropolis-hastings-algorithm-in-cdt
[refs-exact]: #exact-11-cdt-benchmarks-and-coupling-calibration
[refs-observables]: #volume-profiles-topology-and-dimensional-observables

The discrete-gravity alternatives, formal verification, and high-performance computing texts provide background. Literature on higher
dimensions and fixed-volume ensembles supplies context without establishing validation of this crate's unfixed-volume 1+1 sampler.

## How to Cite This Library

If you use this library in your research or project, please cite it using the information in [CITATION.cff](CITATION.cff). This file contains
structured citation metadata that can be automatically processed by GitHub and other platforms.

**Quick citation:**

```text
Adam Getchell. 2026. causal-triangulations: A Causal Dynamical Triangulation library for quantum gravity research.
Zenodo. https://doi.org/10.5281/zenodo.20513228
```

For BibTeX, APA, or other citation formats, please refer to the [CITATION.cff](CITATION.cff) file or use GitHub's "Cite this repository" feature.

## AI-Assisted Development Tools

- **ChatGPT**: OpenAI. <https://openai.com/chatgpt>.
- **Claude**: Anthropic. <https://www.anthropic.com/claude>.
- **CodeRabbit**: CodeRabbit AI, Inc. <https://coderabbit.ai/>.
- **Codex**: OpenAI. <https://openai.com/codex/>.
- **WARP**: Warp Dev, Inc. <https://www.warp.dev/>.

All AI-generated output was reviewed and/or edited by the maintainer.
No generated content was used without human oversight.

## Computational Geometry and Delaunay Triangulations

This library delegates Delaunay construction, validation, periodic triangulation support, and local geometric edit primitives to the `delaunay` crate. Refer to
that crate and its bibliography for detailed computational-geometry citations:

- Delaunay, B. "On the empty sphere. In memory of Georges Voronoï" (title translated from French). _Bulletin de l'Académie des Sciences de l'URSS_,
  no. 6 (1934), 793–800.
  The empty-sphere construction underlies the backend's planar Delaunay triangulations. [Original paper](https://www.mathnet.ru/eng/im4937)

- Sedgewick, R., and Wayne, K. _Algorithms_, 4th ed. Addison-Wesley, 2011, §4.1. Breadth-first search gives unweighted shortest-path distances
  in the dual graph. [Undirected graphs](https://algs4.cs.princeton.edu/41graph/)

- Crane, K. _Discrete Differential Geometry: An Applied Introduction_, 2025. Chapter 2 describes vertex links, consistent triangle orientation,
  and the Euler characteristic used in the surface census. [Author's text](https://www.cs.cmu.edu/~kmcrane/Projects/DDG/paper.pdf)

- Getchell, Adam. "delaunay: A d-dimensional Delaunay triangulation library." Zenodo, 2026. DOI:
  [10.5281/zenodo.16931097](https://doi.org/10.5281/zenodo.16931097). Repository: <https://github.com/acgetchell/delaunay>

### Hilbert Ordering

- Skilling, J. "Programming the Hilbert curve." _AIP Conference Proceedings_ 707, no. 1 (2004): 381–387. DOI:
  [10.1063/1.1751381](https://doi.org/10.1063/1.1751381). Delaunay implements this index for the
  [embedded proposal-site order](docs/scientific-basis.md#hilbert-order-for-embedded-proposal-sites).

## Discrete Approaches to General Relativity

### Lattice Approaches to Quantum Gravity

- Sorkin, R. D. "Causal sets: discrete gravity." In _Lectures on Quantum Gravity_, edited by A. Gomberoff and D. Marolf, 305-327. Boston: Springer, 2005. DOI:
  [10.1007/0-387-24992-3_7](https://doi.org/10.1007/0-387-24992-3_7). arXiv: [gr-qc/0309009](https://arxiv.org/abs/gr-qc/0309009)

- Williams, R. M., and Tuckey, P. A. "Regge calculus: a brief review and bibliography." _Classical and Quantum Gravity_ 9, no. 5 (1992): 1409-1422. DOI:
  [10.1088/0264-9381/9/5/021](https://doi.org/10.1088/0264-9381/9/5/021)

### Spin Foam Models and Loop Quantum Gravity

- Perez, A. "The Spin-Foam Approach to Quantum Gravity." _Living Reviews in Relativity_ 16, no. 1 (2013): 3. DOI:
  [10.12942/lrr-2013-3](https://doi.org/10.12942/lrr-2013-3). arXiv: [1205.2019](https://arxiv.org/abs/1205.2019)

- Rovelli, C. "Quantum Gravity." Cambridge: Cambridge University Press, 2004. DOI: [10.1017/CBO9780511755804](https://doi.org/10.1017/CBO9780511755804)

## Foundational Causal Dynamical Triangulations Theory

This section contains the seminal papers and foundational work that established CDT as a non-perturbative approach to quantum gravity.

### Comprehensive Reviews

- Ambjørn, J., Görlich, A., Jurkiewicz, J., and Loll, R. "Nonperturbative Quantum Gravity." _Physics Reports_ 519, no. 4-5 (2012): 127-210. DOI:
  [10.1016/j.physrep.2012.03.007](https://doi.org/10.1016/j.physrep.2012.03.007). arXiv: [1203.3591](https://arxiv.org/abs/1203.3591)

- Loll, R. "Quantum Gravity from Causal Dynamical Triangulations: A Review." _Classical and Quantum Gravity_ 37, no. 1 (2020; published online 2019): 013002.
  DOI:
  [10.1088/1361-6382/ab57c7](https://doi.org/10.1088/1361-6382/ab57c7). arXiv: [1905.08669](https://arxiv.org/abs/1905.08669)

### Original CDT Framework

- Ambjørn, J., Jurkiewicz, J., and Loll, R. "Dynamically Triangulating Lorentzian Quantum Gravity." _Nuclear Physics B_ 610, no. 1-2 (2001): 347-382. DOI:
  [10.1016/S0550-3213(01)00297-8](https://doi.org/10.1016/S0550-3213(01)00297-8). arXiv: [hep-th/0105267](https://arxiv.org/abs/hep-th/0105267)

- Ambjørn, J., Jurkiewicz, J., and Loll, R. "Emergence of a 4D World from Causal Quantum Gravity." _Physical Review Letters_ 93, no. 13 (2004): 131301. DOI:
  [10.1103/PhysRevLett.93.131301](https://doi.org/10.1103/PhysRevLett.93.131301). arXiv: [hep-th/0404156](https://arxiv.org/abs/hep-th/0404156)

### Volume Profiles, Topology, and Dimensional Observables

- Ambjørn, J., Budd, T., and Watabiki, Y. "Scale-dependent Hausdorff dimensions in 2d gravity." _Physics Letters B_ 736 (2014): 339-343. DOI:
  [10.1016/j.physletb.2014.07.047](https://doi.org/10.1016/j.physletb.2014.07.047). arXiv: [1406.6251](https://arxiv.org/abs/1406.6251)

- Ambjørn, J., Gizbert-Studnicki, J., Görlich, A., Jurkiewicz, J., and Németh, D. "The phase structure of causal dynamical triangulations with toroidal
  spatial topology." _Journal of High Energy Physics_ 2018, no. 6 (2018): 111. DOI:
  [10.1007/JHEP06(2018)111](https://doi.org/10.1007/JHEP06(2018)111). arXiv: [1802.10434](https://arxiv.org/abs/1802.10434)

- Ambjørn, J., Görlich, A. T., Jurkiewicz, J., Loll, R., Gizbert-Studnicki, J., and Trześniewski, T. "The semiclassical limit of causal dynamical
  triangulations." _Nuclear Physics B_ 849, no. 1 (2011): 144-165. DOI:
  [10.1016/j.nuclphysb.2011.03.019](https://doi.org/10.1016/j.nuclphysb.2011.03.019). arXiv: [1102.3929](https://arxiv.org/abs/1102.3929)

- Ambjørn, J., Jurkiewicz, J., and Loll, R. "Reconstructing the Universe." _Physical Review D_ 72, no. 6 (2005): 064014. DOI:
  [10.1103/PhysRevD.72.064014](https://doi.org/10.1103/PhysRevD.72.064014). arXiv: [hep-th/0505154](https://arxiv.org/abs/hep-th/0505154)

- Ambjørn, J., Jurkiewicz, J., and Loll, R. "The Spectral Dimension of the Universe is Scale Dependent." _Physical Review Letters_ 95, no. 17 (2005): 171301.
  DOI: [10.1103/PhysRevLett.95.171301](https://doi.org/10.1103/PhysRevLett.95.171301). arXiv: [hep-th/0505113](https://arxiv.org/abs/hep-th/0505113)

- van der Duin, J., Loll, R., Schiffer, M., and Silva, A. "Quantum gravity and effective topology." _The European Physical Journal C_ 86, no. 2 (2026): 102.
  DOI: [10.1140/epjc/s10052-026-15322-x](https://doi.org/10.1140/epjc/s10052-026-15322-x)

## Monte Carlo Methods in Quantum Gravity

These references provide the algorithmic foundations for Monte Carlo simulations in discrete quantum gravity.

### CDT Simulation Implementation and Ensembles

- Brunekreef, J., Loll, R., and Görlich, A. "Simulating CDT quantum gravity." _Computer Physics Communications_ 300 (2024): 109170. DOI:
  [10.1016/j.cpc.2024.109170](https://doi.org/10.1016/j.cpc.2024.109170). arXiv: [2310.16744](https://arxiv.org/abs/2310.16744)

- Brunekreef, J., Görlich, A., and van der Feltz, W. "JorenB/2d-cdt: First release." Version 1.0.0. Zenodo, 2021. DOI:
  [10.5281/zenodo.5572409](https://doi.org/10.5281/zenodo.5572409). This software release archives tag commit
  `b5f64c7ce8c7ca63d2654a3902d3f66bb9db986a`; the [reference audit](docs/audits/2d-cdt_sphere/README.md) instead pins
  `412d0b887532c46e4445581b1a2bd509f65aaaec` and retains that distinct source archive.

- Israel, N. S., and Lindner, J. F. "Quantum gravity on a laptop: 1+1 Dimensional Causal Dynamical Triangulation simulation." _Results in Physics_ 2 (2012):
  164-169. DOI: [10.1016/j.rinp.2012.10.001](https://doi.org/10.1016/j.rinp.2012.10.001)

- Getchell, Adam. "CDT-plusplus: Causal Dynamical Triangulations in C++." Version 1.0.0. Zenodo, 2026. DOI:
  [10.5281/zenodo.21487043](https://doi.org/10.5281/zenodo.21487043). Repository: <https://github.com/acgetchell/CDT-plusplus>

### Ergodic Moves and Alexander Moves

- Alexander, J. W. "The combinatorial theory of complexes." _Annals of Mathematics_ 31, no. 2 (1930): 292-320. DOI:
  [10.2307/1968099](https://doi.org/10.2307/1968099)

- Pachner, U. "P.L. homeomorphic manifolds are equivalent by elementary shellings." _European Journal of Combinatorics_ 12, no. 2 (1991): 129-145. DOI:
  [10.1016/S0195-6698(13)80080-7](https://doi.org/10.1016/S0195-6698(13)80080-7)

### Generic MCMC Framework

This library delegates generic Markov-chain stepping, delayed-commit proposal APIs, log-space transition handling, and future reusable MCMC algorithm
improvements to the `markov-chain-monte-carlo` crate. Refer to that crate and its bibliography for detailed generic MCMC and statistical-physics citations:

- Getchell, Adam. "markov-chain-monte-carlo: A composable MCMC framework for Rust." Zenodo, 2026. DOI:
  [10.5281/zenodo.20033111](https://doi.org/10.5281/zenodo.20033111). Repository: <https://github.com/acgetchell/markov-chain-monte-carlo>

- Blackman, D., and Vigna, S. "Scrambled Linear Pseudorandom Number Generators." _ACM Transactions on Mathematical Software_ 47, no. 4 (2021), article 36.
  The finite-volume benchmark and external validation runner use the `xoshiro256++` generator.
  [10.1145/3460772](https://doi.org/10.1145/3460772) · [Authors’ reference implementation](https://prng.di.unimi.it/xoshiro256plusplus.c)

### Metropolis-Hastings Algorithm in CDT

- Ambjørn, J., and Loll, R. "Non-perturbative Lorentzian quantum gravity, causality and topology change." _Nuclear Physics B_ 536, no. 1-2 (1998): 407-434.
  DOI: [10.1016/S0550-3213(98)00692-0](https://doi.org/10.1016/S0550-3213(98)00692-0). arXiv: [hep-th/9805108](https://arxiv.org/abs/hep-th/9805108)

- Hastings, W. K. "Monte Carlo sampling methods using Markov chains and their applications." _Biometrika_ 57, no. 1 (1970): 97-109. DOI:
  [10.1093/biomet/57.1.97](https://doi.org/10.1093/biomet/57.1.97)

- Metropolis, N., Rosenbluth, A. W., Rosenbluth, M. N., Teller, A. H., and Teller, E. "Equation of State Calculations by Fast Computing Machines."
  _The Journal of Chemical Physics_ 21, no. 6 (1953), 1087–1092. The original acceptance rule uses symmetric proposals.
  [10.1063/1.1699114](https://doi.org/10.1063/1.1699114)

### Proposal-Family Sampling

- U.S. Census Bureau. "Methods of Apportionment." The Hamilton/Vinton method assigns the remaining units in order of fractional quota.
  The proposal policy applies this rule to integer sampling masses before repairing positive support.
  [Census Bureau description](https://www.census.gov/about/history/historical-censuses-and-surveys/census-programs-surveys/decennial-census/methods.html)
- Devroye, L. "Discrete Random Variates." In _Non-Uniform Random Variate Generation_, Springer, 1986, 83–117. Discrete inversion maps a uniform draw
  to a category using cumulative probabilities. [10.1007/978-1-4613-8643-8_3](https://doi.org/10.1007/978-1-4613-8643-8_3)

### Exact 1+1 CDT Benchmarks and Coupling Calibration

- Ambjørn, J., Anagnostopoulos, K. N., and Loll, R. "New perspective on matter coupling in 2D quantum gravity." _Physical Review D_ 60 (1999): 104035.
  DOI: [10.1103/PhysRevD.60.104035](https://doi.org/10.1103/PhysRevD.60.104035). arXiv: [hep-th/9904012](https://arxiv.org/abs/hep-th/9904012)

See also Ambjørn and Loll (1998) under [Metropolis-Hastings Algorithm in CDT](#metropolis-hastings-algorithm-in-cdt) and Ambjørn et al. (2012) under
[Comprehensive Reviews](#comprehensive-reviews). The conversion from their triangle-volume coupling to this crate's edge-count action, including the
temperature and boundary qualifications, is documented under [Action Calibration](docs/scientific-basis.md#action-calibration).

### Block Resampling and Monte Carlo Coverage

- Cressie, N., and Read, T. R. C. "Multinomial Goodness-of-Fit Tests." _Journal of the Royal Statistical Society, Series B_ 46, no. 3 (1984), 440–464.
  The histogram deviance is the log-likelihood-ratio member of their power-divergence family.
  [10.1111/j.2517-6161.1984.tb01318.x](https://doi.org/10.1111/j.2517-6161.1984.tb01318.x)
- Hyndman, R. J., and Fan, Y. "Sample Quantiles in Statistical Packages." _The American Statistician_ 50, no. 4 (1996), 361–365.
  Definition 1 gives the inverse empirical distribution used for bootstrap critical values.
  [10.1080/00031305.1996.10473566](https://doi.org/10.1080/00031305.1996.10473566)
- Levin, D. A., and Peres, Y. _Markov Chains and Mixing Times_, 2nd ed. American Mathematical Society, 2017. Proposition 4.2 gives total variation
  distance on a finite state space. Chapter 1 defines the lazy transition kernel. [10.1090/mbk/107](https://doi.org/10.1090/mbk/107)
- NIST/SEMATECH. "Binomial Distribution." _e-Handbook of Statistical Methods_, §1.3.6.6.18. The calibration controls use the inclusive upper
  binomial tail. [Probability mass and cumulative distribution](https://itl.nist.gov/div898/handbook/eda/section3/eda366i.htm)
- Pennsylvania State University. "Time Series Basics." _STAT 510: Applied Time Series Analysis_, Lesson 1. The AR(1) autocorrelation function gives the
  theoretical variance inflation used in the chain diagnostic tests. [First-order autoregressive models](https://online.stat.psu.edu/stat510/Lesson01)
- Vehtari, A., Gelman, A., Simpson, D., Carpenter, B., and Bürkner, P.-C. “Rank-Normalization, Folding, and Localization: An Improved
  R̂ for Assessing Convergence of MCMC (with Discussion).” _Bayesian Analysis_ 16, no. 2 (2021), 667–718.
  The upstream diagnostics implement rank-normalized and folded split R-hat, bulk ESS, and quantile-based tail diagnostics.
  [10.1214/20-BA1221](https://doi.org/10.1214/20-BA1221) · [arXiv:1903.08008](https://arxiv.org/abs/1903.08008)
- Flyvbjerg, H., and Petersen, H. G. "Error estimates on averages of correlated data." _The Journal of Chemical Physics_ 91, no. 1 (1989), 461–466.
  Successive blocking estimates the error of a correlated sample mean. [10.1063/1.457480](https://doi.org/10.1063/1.457480)
- Geyer, C. J. "Practical Markov Chain Monte Carlo." _Statistical Science_ 7, no. 4 (1992), 473–483.
  The upstream integrated autocorrelation time estimator uses Geyer's initial monotone sequence. [10.1214/ss/1177011137](https://doi.org/10.1214/ss/1177011137)
- Künsch, H. R. "The Jackknife and the Bootstrap for General Stationary Observations." _The Annals of Statistics_ 17, no. 3 (1989), 1217–1241.
  Blocks preserve local dependence in resampling a stationary series. [10.1214/aos/1176347265](https://doi.org/10.1214/aos/1176347265)
- Phipson, B., and Smyth, G. K. "Permutation P-values Should Never Be Zero: Calculating Exact P-values When Permutations Are Randomly Drawn."
  _Statistical Applications in Genetics and Molecular Biology_ 9, no. 1 (2010). The benchmark uses the plus-one Monte Carlo rank when counting
  bootstrap exceedances. [10.2202/1544-6115.1585](https://doi.org/10.2202/1544-6115.1585)
- Wilson, E. B. "Probable Inference, the Law of Succession, and Statistical Inference." _Journal of the American Statistical Association_
  22, no. 158 (1927), 209–212. The score interval quantifies uncertainty in a binomial proportion.
  [10.1080/01621459.1927.10502953](https://doi.org/10.1080/01621459.1927.10502953)

### Multiple Testing

- NIST/SEMATECH. “Bonferroni's method.” _e-Handbook of Statistical Methods_, §7.4.7.3.
  The union bound gives a simultaneous confidence level by allocating the total error probability across a prespecified family.
  [NIST handbook](https://itl.nist.gov/div898/handbook/prc/section4/prc473.htm)

- Holm, S. "A Simple Sequentially Rejective Multiple Test Procedure." _Scandinavian Journal of Statistics_ 6, no. 2 (1979): 65–70.
  Primary record: [JSTOR 4615733](https://www.jstor.org/stable/4615733). The step-down procedure compares ordered p-values against
  `alpha / (m - i + 1)` and stops at the first non-rejection; it controls familywise error for the declared family of `m` tests.

- Montiel Olea, J. L., and Plagborg-Møller, M. "Simultaneous confidence bands: Theory, implementation, and an application to SVARs."
  _Journal of Applied Econometrics_ 34, no. 1 (2019), 1–17, published online in 2018. The sup-$t$ construction uses a maximum across standardized estimates.
  [10.1002/jae.2656](https://doi.org/10.1002/jae.2656)

### Regge Calculus and Discrete Action

- Hamber, H. W. "Quantum Gravitation: The Feynman Path Integral Approach." Berlin: Springer-Verlag, 2009 (published online 2008). DOI:
  [10.1007/978-3-540-85293-3](https://doi.org/10.1007/978-3-540-85293-3)

- Regge, T. "General Relativity without coordinates." _Il Nuovo Cimento_ 19, no. 3 (1961): 558-571. DOI:
  [10.1007/BF02733251](https://doi.org/10.1007/BF02733251)

## Numerical Methods and Performance

- Brönnimann, H., Burnikel, C., and Pion, S. "Interval arithmetic yields efficient dynamic filters for computational geometry."
  _Discrete Applied Mathematics_ 109, no. 1–2 (2001), 25–47. CDT applies the interval-filter principle to scalar comparisons, rounding, and bin assignment.
  [10.1016/S0166-218X(00)00231-6](https://doi.org/10.1016/S0166-218X(00)00231-6)
- Getchell, A. "la-stack: Fast, stack-allocated linear algebra for fixed dimensions in Rust." Zenodo, 2026. Supplies the binary64 interval operations
  used by the filters. [10.5281/zenodo.18158926](https://doi.org/10.5281/zenodo.18158926)
- Chan, T. F., Golub, G. H., and LeVeque, R. J. "Algorithms for Computing the Sample Variance: Analysis and Recommendations."
  _The American Statistician_ 37, no. 3 (1983), 242–247. The slab fluctuation estimator uses a two-pass calculation.
  [10.1080/00031305.1983.10483115](https://doi.org/10.1080/00031305.1983.10483115)
- NIST/SEMATECH. "Least Squares." _e-Handbook of Statistical Methods_, §4.4.3.1. The dimensional observables fit the straight-line slope
  with an intercept in log coordinates. [Straight-line parameter estimates](https://www.itl.nist.gov/div898/handbook/pmd/section4/pmd431.htm)
- Ogita, T., Rump, S. M., and Oishi, S. "Accurate Sum and Dot Product." _SIAM Journal on Scientific Computing_ 26, no. 6 (2005), 1955–1988.
  The action evaluator uses TwoProductFMA (Algorithm 3.5) to recover each product residual. [10.1137/030601818](https://doi.org/10.1137/030601818)
- Jonathan Richard Shewchuk. "Adaptive Precision Floating-Point Arithmetic and Fast Robust Geometric Predicates." _Discrete & Computational Geometry_ 18, no. 3
  (1997), 305–363. The action accumulator uses Two-Sum and Grow-Expansion to retain addition residuals.
  [10.1007/PL00009321](https://doi.org/10.1007/PL00009321) · [Author's paper and implementation](https://www.cs.cmu.edu/~quake/robust.html)

### Formal Verification in Scientific Computing

- Boldo, S., and Melquiond, G. "Computer Arithmetic and Formal Proofs: Verifying Floating-point Algorithms with the Coq System." London: ISTE Press, 2017.
  ISBN: 978-1-78548-112-3

- Muller, J.-M., et al. "Handbook of Floating-Point Arithmetic." 2nd ed. Basel: Birkhäuser, 2018. DOI:
  [10.1007/978-3-319-76526-6](https://doi.org/10.1007/978-3-319-76526-6)

### High-Performance Scientific Computing

- Golub, G. H., and Van Loan, C. F. "Matrix Computations." 4th ed. Baltimore: Johns Hopkins University Press, 2013 (DOI metadata 2012). ISBN:
  978-1-4214-0794-4. DOI:
  [10.56021/9781421407944](https://doi.org/10.56021/9781421407944)

- Press, W. H., et al. "Numerical Recipes: The Art of Scientific Computing." 3rd ed. Cambridge: Cambridge University Press, 2007. ISBN: 978-0-521-88068-8
