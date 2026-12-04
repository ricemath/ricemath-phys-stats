#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""Print the same numerical and error example as the C interface."""

import sys

import ricemath_phys_stats as stats

sys.stdout.write(f"normal_sf(3) = {stats.normal_sf(3):.15g}\n")
sys.stdout.write(f"asimov_discovery_z(10, 100) = {stats.asimov_discovery_z(10, 100):.15g}\n")
sys.stdout.write(f"poisson_pmf(10, 3.2) = {stats.poisson_pmf(10, 3.2):.15g}\n")
p, z = stats.discovery_p_value(10, 3.2)
sys.stdout.write(f"discovery_p_value(10, 3.2) = [{p:.15g}, {z:.15g}]\n")
sys.stdout.write(f"sidak_p_global_f32(0.01, 5) = {stats.sidak_p_global_f32(0.01, 5):.6g}\n")
try:
    stats.asimov_discovery_z(10, 0)
except stats.InvalidInputError as error:
    sys.stdout.write(
        f"error: code={error.status} kind={error.kind} name={error.kind_name} "
        f"position={error.position} field={error.name} reason={error.reason}\n",
    )
