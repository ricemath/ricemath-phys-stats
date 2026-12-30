# Provenance

Sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| mpmath | 1.4.1 | BSD-3-Clause | documentation | the oracle (routes O and S), imported by `tools/oracle/formulas.py` |
| numpy | 2.5.5 | BSD-3-Clause | documentation | the float model of the stated operations (float32 and float64 scalars) and route X arrays |
| scipy (`scipy.stats`, `scipy.optimize.brentq`) | 1.18.1 | BSD-3-Clause | documentation | route X values; source not read |
| Feldman, G. J. and Cousins, R. D. (1998), Unified approach to the classical statistical analysis of small signals | as published | paper (cite, no text copied) | text | the ordering rule of `fc_poisson`; not read for the seed (`read: none`) |
| Cowan, G., Cranmer, K., Gross, E. and Vitells, O. (2011), Asymptotic formulae for likelihood-based tests of new physics | as published | paper (cite, no text copied) | text | the asymptotic laws and the Asimov data of `asymptotic` and `asimov`; not read (`read: none`) |
| Read, A. L. (2002), Presentation of search results: the CLs technique | as published | paper | text | `cls`; not read (`read: none`) |
| Li, T.-P. and Ma, Y.-Q. (1983), Analysis methods for results in gamma-ray astronomy | as published | paper | text | `onoff`; not read (`read: none`) |
| Gross, E. and Vitells, O. (2010), Trial factors for the look elsewhere effect in high energy physics | as published | paper | text | `lee`; not read (`read: none`) |
| Loader, C. (2000), Fast and accurate computation of binomial probabilities | as published | report | text | the saddle-point form of `poisson`; not read (`read: none`) |
| Garwood, F. (1936), Fiducial limits for the Poisson distribution | as published | paper | text | `limits`; not read (`read: none`) |
<!-- parts -->

The oracle packages live in a separate Python environment (owner approval 2026-11-30). The seed session
CALLED mpmath, numpy and scipy for values only; it did not READ their source to write the Rust code. The
Rust code is written new from the mathematical relations: the Poisson probability in its saddle-point
form (the Stirling series of `ln n!` with the coefficients `B_2k / (2k (2k - 1))` and the series of
`ln((1 + v) / (1 - v))`), the complementary error function of libm for the normal tails, Newton steps on
`ln Q`, the likelihood ratio of a Poisson count and of the on/off model (its score equation is a
quadratic), the half-chi-square laws, the ordering rule of Feldman and Cousins, the ratio `CLs+b / CLb`
and the up-crossing bound. No upstream code is ported.

The plan row (STAT-4) names pyhf as the package this crate complements. pyhf and its code were not read
or used; there is no comparison with pyhf, ROOT or another statistics package in the validation routes of
the seed. scipy is an independent library for the distributions only (route X).

Do not read (owner rule, see `AGENTS.md`): ROOT and RooFit/RooStats code, Numerical Recipes (any edition,
also its code), GSL, the R `stats` sources and any other GPL or LGPL code. Their existence may be named;
their text and code may not be read or copied.

Statement: the authors did not read, translate or run the source or tests of any LGPL or GPL library, of
Numerical Recipes or of a statistics package while writing this repository. Nothing was downloaded.

## Citations in the specs

The files in `spec/` record each citation below. Every listed paper or report has `read: none` and
`locator: missing`: no source text was read to get the formulas. The mathematics comes from the normal and
Poisson distributions and from likelihood ratios.

| Source | Spec | Read |
|---|---|---|
| Feldman, G. J. and Cousins, R. D. (1998), Unified approach to the classical statistical analysis of small signals | `spec/fc_poisson.yaml` | none |
| Cowan, G., Cranmer, K., Gross, E. and Vitells, O. (2011), Asymptotic formulae for likelihood-based tests of new physics | `spec/asymptotic.yaml` | none |
| Cowan, G. (2012), Discovery sensitivity for a counting experiment with background uncertainty (a note) | `spec/asimov.yaml` | none |
| Read, A. L. (2002), Presentation of search results: the CLs technique | `spec/cls.yaml` | none |
| Li, T.-P. and Ma, Y.-Q. (1983), Analysis methods for results in gamma-ray astronomy | `spec/onoff.yaml` | none |
| Gross, E. and Vitells, O. (2010), Trial factors for the look elsewhere effect in high energy physics | `spec/lee.yaml` | none |
| Loader, C. (2000), Fast and accurate computation of binomial probabilities | `spec/poisson.yaml` | none |
| Garwood, F. (1936), Fiducial limits for the Poisson distribution | `spec/limits.yaml` | none |
| mpmath 1.4.1, numpy 2.5.5, scipy 1.18.1 (BSD-3-Clause) | all specs (reference values) | none (called, source not read) |
| https://arxiv.org/pdf/1007.1727 | 2026-12-15 | 618783cfea3355b83423609bde70a4b085762353ffc4386cda2621de295df6dd | not kept: docs/sources/cowan-2011-asymptotic.pdf |
| https://arxiv.org/pdf/physics/9711021 | 2026-12-15 | be73bc5d702935aec2135ec5bb00be6a7113b9a17f2bed2b7753ad1ff9c42007 | not kept: docs/sources/feldman-cousins-1998.pdf |
| https://arxiv.org/pdf/1005.1891 | 2026-12-15 | edd8948d1fbba4b7082ffe63c5846474bdb4a51a3a09cca122ba53d7eb786fd3 | not kept: docs/sources/gross-vitells-2010.pdf |
| https://raw.githubusercontent.com/ricemath/ricemath-roots/15fc77b485c44db343662499f8178473234f911f/docs/ci-template.md | 2026-12-22 | fd27fba2d1f377fa133f9e04ce338f3efc3375f7e29fa2ee2d6e354e838ae625 | docs/sources/ci-template/ci-template.md |
| https://arxiv.org/pdf/1012.0566 | 2026-12-24 | f212f8abff3688ef191f6a8e866ce1945686ecede56a030b1f62f832cc94564e | not kept: docs/sources/arxiv-1012.0566.pdf |
