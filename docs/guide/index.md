# Choose a statistics function for a counting experiment

Find Rust functions for Poisson counting experiments: probabilities, Gaussian significance in sigma, signal confidence limits in expected events, on/off analysis and global p-values.

## What you can compute

- [Convert Gaussian p-values and one-sided significances](gaussian-p-values-and-significances.md): Convert between a one-sided p-value and Z, or evaluate normal upper and lower tails.
- [Compute Poisson probabilities and Garwood confidence limits](poisson-probabilities-and-confidence-limits.md): Evaluate event probabilities and classical limits on a Poisson mean without background subtraction.
- [Compute Asimov discovery and exclusion significance](asimov-discovery-and-exclusion-significance.md): Forecast median sensitivity from expected signal and background, including discovery with background uncertainty.
- [Test an observed count against a known background](observed-count-significance.md): Compute an exact discovery p-value, signed likelihood-ratio significance or discovery count threshold.
- [Compute CLs signal limits and expected bands](cls-signal-limits-and-expected-bands.md): Set a signal upper limit with known background or obtain background-only median and sigma bands.
- [Compute Feldman-Cousins Poisson intervals](feldman-cousins-poisson-intervals.md): Construct accepted counts or invert them to a unified signal interval on a supplied grid.
- [Convert asymptotic profile-likelihood statistics to p-values](asymptotic-profile-likelihood-p-values.md): Convert q0, q_mu or q-tilde to p and Z, and compute asymptotic CLs or expected limits.
- [Compute Li-Ma significance and on/off profile likelihood](li-ma-on-off-profile-likelihood.md): Analyse source and background region counts with exposure scaling and a profiled background.
- [Correct for the look-elsewhere effect](look-elsewhere-global-p-values.md): Calculate a Gross-Vitells up-crossing bound and trials factor, or combine independent trials with Sidak.
- [Use numbers with an uncertainty](numbers-with-an-uncertainty.md): Give a value and its standard deviation and get the result with its standard deviation. Plain calls do not change.

## Which function do I need?

- p to sigma, Z to p, Q(z), Phi(z), normal tails: [Gaussian tails and significance](gaussian-p-values-and-significances.md).
- Exactly, at most or at least n events; PMF, CDF, survival function; classical upper/lower bounds, Garwood interval: [Poisson probabilities and limits](poisson-probabilities-and-confidence-limits.md).
- Median discovery or exclusion sensitivity; Asimov data; background uncertainty: [Asimov significance](asimov-discovery-and-exclusion-significance.md).
- Observed excess; exact Poisson p-value; signed likelihood-ratio Z; discovery threshold: [Observed-count significance](observed-count-significance.md).
- Signal exclusion with known background; Read CLs, CLs+b, CLb; expected bands: [Poisson CLs limits](cls-signal-limits-and-expected-bands.md).
- Unified confidence interval; acceptance belt; Feldman-Cousins with background: [Feldman-Cousins intervals](feldman-cousins-poisson-intervals.md).
- q0, q_mu, q-tilde to p and Z; Wilks, Wald, half chi-square; asymptotic CLs and limit bands; Cowan, Cranmer, Gross and Vitells: [Asymptotic profile likelihood](asymptotic-profile-likelihood-p-values.md).
- Background from an off region; Li and Ma; alpha, tau; profile background; q(s): [On/off likelihood](li-ma-on-off-profile-likelihood.md).
- Scan or multiple-testing correction; look-elsewhere; Gross and Vitells; up-crossings; trials factor; Sidak: [Global p-values](look-elsewhere-global-p-values.md).
