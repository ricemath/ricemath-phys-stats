% Typical counting-experiment calls and a returned error.
% Copyright (c) 2026 Kevin J. Rice
fprintf('normal_sf(3) = %.12g\n', ricemath.physstats.normal_sf(3));
fprintf('asimov_discovery_z(10, 100) = %.12g\n', ...
        ricemath.physstats.asimov_discovery_z(10, 100));
fprintf('poisson_pmf(10, 3.2) = %.12g\n', ricemath.physstats.poisson_pmf(10, 3.2));
observed = ricemath.physstats.discovery_p_value(10, 3.2);
fprintf('discovery_p_value(10, 3.2) = [%.12g, %.12g]\n', observed.p, observed.z);
fprintf('sidak_p_global(single(0.01), 5) = %.12g\n', ...
        ricemath.physstats.sidak_p_global(single(0.01), 5));
[value, fault] = ricemath.physstats.asimov_discovery_z(10, 0);
fprintf('error: status=%.12g kind=%s field=%s reason=%s\n', ...
        fault.status, fault.kind_name, fault.field, fault.reason);
