// DO NOT EDIT: written by tools/gen_swift.py from the C headers.
// Run `python3 tools/gen_swift.py` after a change of the C headers.

import CRiceMathPhysStats

extension PhysStats {
    /// Call `rm_phys_stats_asimov_discovery_z_u`.
    public static func asimovDiscoveryZ(s: Measured, b: Measured) throws -> UncertainResult {
        var out = [rm_measured_out](repeating: rm_measured_out(), count: 1)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_phys_stats_asimov_discovery_z_u(rm_measured(value: s.value, std_dev: s.stdDev), rm_measured(value: b.value, std_dev: b.stdDev), &out, &detail)
        try PhysStats.check(code, detail)
        return out.map{ UncertainResult(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }[0]
    }

    /// Call `rm_phys_stats_asimov_discovery_z_propagate`.
    public static func asimovDiscoveryZPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagationResult {
        guard values.count == 2 else {
            throw PhysStatsError.lengthMismatch("value")
        }
        guard stdDevs.count == 2 else {
            throw PhysStatsError.lengthMismatch("std_dev")
        }
        guard correlation == nil || correlation?.count == 4 else {
            throw PhysStatsError.lengthMismatch("corr")
        }
        var out = [rm_measured_out](repeating: rm_measured_out(), count: 1)
        var grad = [Double](repeating: 0, count: 2)
        var detail = RmPhysstatsErrorDetail()
        let code = values.withUnsafeBufferPointer { values in
            stdDevs.withUnsafeBufferPointer { stdDevs in
                withOptionalPointer(correlation) { correlation in
                    rm_phys_stats_asimov_discovery_z_propagate(values.baseAddress, stdDevs.baseAddress, correlation, &out, &grad, &detail)
                }
            }
        }
        try PhysStats.check(code, detail)
        return PropagationResult(outputs: out.map{ UncertainResult(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }, gradient: grad)
    }

    /// Call `rm_phys_stats_asimov_discovery_z_f32_u`.
    public static func asimovDiscoveryZ(s: MeasuredF32, b: MeasuredF32) throws -> UncertainResultF32 {
        var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 1)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_phys_stats_asimov_discovery_z_f32_u(rm_measured_f32(value: s.value, std_dev: s.stdDev), rm_measured_f32(value: b.value, std_dev: b.stdDev), &out, &detail)
        try PhysStats.check(code, detail)
        return out.map{ UncertainResultF32(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }[0]
    }

    /// Call `rm_phys_stats_asimov_discovery_z_f32_propagate`.
    public static func asimovDiscoveryZPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationResultF32 {
        guard values.count == 2 else {
            throw PhysStatsError.lengthMismatch("value")
        }
        guard stdDevs.count == 2 else {
            throw PhysStatsError.lengthMismatch("std_dev")
        }
        guard correlation == nil || correlation?.count == 4 else {
            throw PhysStatsError.lengthMismatch("corr")
        }
        var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 1)
        var grad = [Float](repeating: 0, count: 2)
        var detail = RmPhysstatsErrorDetail()
        let code = values.withUnsafeBufferPointer { values in
            stdDevs.withUnsafeBufferPointer { stdDevs in
                withOptionalPointer(correlation) { correlation in
                    rm_phys_stats_asimov_discovery_z_f32_propagate(values.baseAddress, stdDevs.baseAddress, correlation, &out, &grad, &detail)
                }
            }
        }
        try PhysStats.check(code, detail)
        return PropagationResultF32(outputs: out.map{ UncertainResultF32(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }, gradient: grad)
    }

    /// Call `rm_phys_stats_asimov_discovery_z_unc_u`.
    public static func asimovDiscoveryZUnc(s: Measured, b: Measured, sigmaB: Measured) throws -> UncertainResult {
        var out = [rm_measured_out](repeating: rm_measured_out(), count: 1)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_phys_stats_asimov_discovery_z_unc_u(rm_measured(value: s.value, std_dev: s.stdDev), rm_measured(value: b.value, std_dev: b.stdDev), rm_measured(value: sigmaB.value, std_dev: sigmaB.stdDev), &out, &detail)
        try PhysStats.check(code, detail)
        return out.map{ UncertainResult(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }[0]
    }

    /// Call `rm_phys_stats_asimov_discovery_z_unc_propagate`.
    public static func asimovDiscoveryZUncPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagationResult {
        guard values.count == 3 else {
            throw PhysStatsError.lengthMismatch("value")
        }
        guard stdDevs.count == 3 else {
            throw PhysStatsError.lengthMismatch("std_dev")
        }
        guard correlation == nil || correlation?.count == 9 else {
            throw PhysStatsError.lengthMismatch("corr")
        }
        var out = [rm_measured_out](repeating: rm_measured_out(), count: 1)
        var grad = [Double](repeating: 0, count: 3)
        var detail = RmPhysstatsErrorDetail()
        let code = values.withUnsafeBufferPointer { values in
            stdDevs.withUnsafeBufferPointer { stdDevs in
                withOptionalPointer(correlation) { correlation in
                    rm_phys_stats_asimov_discovery_z_unc_propagate(values.baseAddress, stdDevs.baseAddress, correlation, &out, &grad, &detail)
                }
            }
        }
        try PhysStats.check(code, detail)
        return PropagationResult(outputs: out.map{ UncertainResult(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }, gradient: grad)
    }

    /// Call `rm_phys_stats_asimov_discovery_z_unc_f32_u`.
    public static func asimovDiscoveryZUnc(s: MeasuredF32, b: MeasuredF32, sigmaB: MeasuredF32) throws -> UncertainResultF32 {
        var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 1)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_phys_stats_asimov_discovery_z_unc_f32_u(rm_measured_f32(value: s.value, std_dev: s.stdDev), rm_measured_f32(value: b.value, std_dev: b.stdDev), rm_measured_f32(value: sigmaB.value, std_dev: sigmaB.stdDev), &out, &detail)
        try PhysStats.check(code, detail)
        return out.map{ UncertainResultF32(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }[0]
    }

    /// Call `rm_phys_stats_asimov_discovery_z_unc_f32_propagate`.
    public static func asimovDiscoveryZUncPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationResultF32 {
        guard values.count == 3 else {
            throw PhysStatsError.lengthMismatch("value")
        }
        guard stdDevs.count == 3 else {
            throw PhysStatsError.lengthMismatch("std_dev")
        }
        guard correlation == nil || correlation?.count == 9 else {
            throw PhysStatsError.lengthMismatch("corr")
        }
        var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 1)
        var grad = [Float](repeating: 0, count: 3)
        var detail = RmPhysstatsErrorDetail()
        let code = values.withUnsafeBufferPointer { values in
            stdDevs.withUnsafeBufferPointer { stdDevs in
                withOptionalPointer(correlation) { correlation in
                    rm_phys_stats_asimov_discovery_z_unc_f32_propagate(values.baseAddress, stdDevs.baseAddress, correlation, &out, &grad, &detail)
                }
            }
        }
        try PhysStats.check(code, detail)
        return PropagationResultF32(outputs: out.map{ UncertainResultF32(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }, gradient: grad)
    }

    /// Call `rm_phys_stats_asimov_exclusion_z_u`.
    public static func asimovExclusionZ(s: Measured, b: Measured) throws -> UncertainResult {
        var out = [rm_measured_out](repeating: rm_measured_out(), count: 1)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_phys_stats_asimov_exclusion_z_u(rm_measured(value: s.value, std_dev: s.stdDev), rm_measured(value: b.value, std_dev: b.stdDev), &out, &detail)
        try PhysStats.check(code, detail)
        return out.map{ UncertainResult(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }[0]
    }

    /// Call `rm_phys_stats_asimov_exclusion_z_propagate`.
    public static func asimovExclusionZPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagationResult {
        guard values.count == 2 else {
            throw PhysStatsError.lengthMismatch("value")
        }
        guard stdDevs.count == 2 else {
            throw PhysStatsError.lengthMismatch("std_dev")
        }
        guard correlation == nil || correlation?.count == 4 else {
            throw PhysStatsError.lengthMismatch("corr")
        }
        var out = [rm_measured_out](repeating: rm_measured_out(), count: 1)
        var grad = [Double](repeating: 0, count: 2)
        var detail = RmPhysstatsErrorDetail()
        let code = values.withUnsafeBufferPointer { values in
            stdDevs.withUnsafeBufferPointer { stdDevs in
                withOptionalPointer(correlation) { correlation in
                    rm_phys_stats_asimov_exclusion_z_propagate(values.baseAddress, stdDevs.baseAddress, correlation, &out, &grad, &detail)
                }
            }
        }
        try PhysStats.check(code, detail)
        return PropagationResult(outputs: out.map{ UncertainResult(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }, gradient: grad)
    }

    /// Call `rm_phys_stats_asimov_exclusion_z_f32_u`.
    public static func asimovExclusionZ(s: MeasuredF32, b: MeasuredF32) throws -> UncertainResultF32 {
        var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 1)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_phys_stats_asimov_exclusion_z_f32_u(rm_measured_f32(value: s.value, std_dev: s.stdDev), rm_measured_f32(value: b.value, std_dev: b.stdDev), &out, &detail)
        try PhysStats.check(code, detail)
        return out.map{ UncertainResultF32(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }[0]
    }

    /// Call `rm_phys_stats_asimov_exclusion_z_f32_propagate`.
    public static func asimovExclusionZPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationResultF32 {
        guard values.count == 2 else {
            throw PhysStatsError.lengthMismatch("value")
        }
        guard stdDevs.count == 2 else {
            throw PhysStatsError.lengthMismatch("std_dev")
        }
        guard correlation == nil || correlation?.count == 4 else {
            throw PhysStatsError.lengthMismatch("corr")
        }
        var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 1)
        var grad = [Float](repeating: 0, count: 2)
        var detail = RmPhysstatsErrorDetail()
        let code = values.withUnsafeBufferPointer { values in
            stdDevs.withUnsafeBufferPointer { stdDevs in
                withOptionalPointer(correlation) { correlation in
                    rm_phys_stats_asimov_exclusion_z_f32_propagate(values.baseAddress, stdDevs.baseAddress, correlation, &out, &grad, &detail)
                }
            }
        }
        try PhysStats.check(code, detail)
        return PropagationResultF32(outputs: out.map{ UncertainResultF32(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }, gradient: grad)
    }

    /// Call `rm_phys_stats_normal_sf_u`.
    public static func normalSf(z: Measured) throws -> UncertainResult {
        var out = [rm_measured_out](repeating: rm_measured_out(), count: 1)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_phys_stats_normal_sf_u(rm_measured(value: z.value, std_dev: z.stdDev), &out, &detail)
        try PhysStats.check(code, detail)
        return out.map{ UncertainResult(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }[0]
    }

    /// Call `rm_phys_stats_normal_sf_propagate`.
    public static func normalSfPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagationResult {
        guard values.count == 1 else {
            throw PhysStatsError.lengthMismatch("value")
        }
        guard stdDevs.count == 1 else {
            throw PhysStatsError.lengthMismatch("std_dev")
        }
        guard correlation == nil || correlation?.count == 1 else {
            throw PhysStatsError.lengthMismatch("corr")
        }
        var out = [rm_measured_out](repeating: rm_measured_out(), count: 1)
        var grad = [Double](repeating: 0, count: 1)
        var detail = RmPhysstatsErrorDetail()
        let code = values.withUnsafeBufferPointer { values in
            stdDevs.withUnsafeBufferPointer { stdDevs in
                withOptionalPointer(correlation) { correlation in
                    rm_phys_stats_normal_sf_propagate(values.baseAddress, stdDevs.baseAddress, correlation, &out, &grad, &detail)
                }
            }
        }
        try PhysStats.check(code, detail)
        return PropagationResult(outputs: out.map{ UncertainResult(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }, gradient: grad)
    }

    /// Call `rm_phys_stats_normal_sf_f32_u`.
    public static func normalSf(z: MeasuredF32) throws -> UncertainResultF32 {
        var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 1)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_phys_stats_normal_sf_f32_u(rm_measured_f32(value: z.value, std_dev: z.stdDev), &out, &detail)
        try PhysStats.check(code, detail)
        return out.map{ UncertainResultF32(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }[0]
    }

    /// Call `rm_phys_stats_normal_sf_f32_propagate`.
    public static func normalSfPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationResultF32 {
        guard values.count == 1 else {
            throw PhysStatsError.lengthMismatch("value")
        }
        guard stdDevs.count == 1 else {
            throw PhysStatsError.lengthMismatch("std_dev")
        }
        guard correlation == nil || correlation?.count == 1 else {
            throw PhysStatsError.lengthMismatch("corr")
        }
        var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 1)
        var grad = [Float](repeating: 0, count: 1)
        var detail = RmPhysstatsErrorDetail()
        let code = values.withUnsafeBufferPointer { values in
            stdDevs.withUnsafeBufferPointer { stdDevs in
                withOptionalPointer(correlation) { correlation in
                    rm_phys_stats_normal_sf_f32_propagate(values.baseAddress, stdDevs.baseAddress, correlation, &out, &grad, &detail)
                }
            }
        }
        try PhysStats.check(code, detail)
        return PropagationResultF32(outputs: out.map{ UncertainResultF32(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }, gradient: grad)
    }

    /// Call `rm_phys_stats_normal_cdf_u`.
    public static func normalCdf(z: Measured) throws -> UncertainResult {
        var out = [rm_measured_out](repeating: rm_measured_out(), count: 1)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_phys_stats_normal_cdf_u(rm_measured(value: z.value, std_dev: z.stdDev), &out, &detail)
        try PhysStats.check(code, detail)
        return out.map{ UncertainResult(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }[0]
    }

    /// Call `rm_phys_stats_normal_cdf_propagate`.
    public static func normalCdfPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagationResult {
        guard values.count == 1 else {
            throw PhysStatsError.lengthMismatch("value")
        }
        guard stdDevs.count == 1 else {
            throw PhysStatsError.lengthMismatch("std_dev")
        }
        guard correlation == nil || correlation?.count == 1 else {
            throw PhysStatsError.lengthMismatch("corr")
        }
        var out = [rm_measured_out](repeating: rm_measured_out(), count: 1)
        var grad = [Double](repeating: 0, count: 1)
        var detail = RmPhysstatsErrorDetail()
        let code = values.withUnsafeBufferPointer { values in
            stdDevs.withUnsafeBufferPointer { stdDevs in
                withOptionalPointer(correlation) { correlation in
                    rm_phys_stats_normal_cdf_propagate(values.baseAddress, stdDevs.baseAddress, correlation, &out, &grad, &detail)
                }
            }
        }
        try PhysStats.check(code, detail)
        return PropagationResult(outputs: out.map{ UncertainResult(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }, gradient: grad)
    }

    /// Call `rm_phys_stats_normal_cdf_f32_u`.
    public static func normalCdf(z: MeasuredF32) throws -> UncertainResultF32 {
        var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 1)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_phys_stats_normal_cdf_f32_u(rm_measured_f32(value: z.value, std_dev: z.stdDev), &out, &detail)
        try PhysStats.check(code, detail)
        return out.map{ UncertainResultF32(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }[0]
    }

    /// Call `rm_phys_stats_normal_cdf_f32_propagate`.
    public static func normalCdfPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationResultF32 {
        guard values.count == 1 else {
            throw PhysStatsError.lengthMismatch("value")
        }
        guard stdDevs.count == 1 else {
            throw PhysStatsError.lengthMismatch("std_dev")
        }
        guard correlation == nil || correlation?.count == 1 else {
            throw PhysStatsError.lengthMismatch("corr")
        }
        var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 1)
        var grad = [Float](repeating: 0, count: 1)
        var detail = RmPhysstatsErrorDetail()
        let code = values.withUnsafeBufferPointer { values in
            stdDevs.withUnsafeBufferPointer { stdDevs in
                withOptionalPointer(correlation) { correlation in
                    rm_phys_stats_normal_cdf_f32_propagate(values.baseAddress, stdDevs.baseAddress, correlation, &out, &grad, &detail)
                }
            }
        }
        try PhysStats.check(code, detail)
        return PropagationResultF32(outputs: out.map{ UncertainResultF32(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }, gradient: grad)
    }

    /// Call `rm_phys_stats_z_from_p_u`.
    public static func zFromP(p: Measured) throws -> UncertainResult {
        var out = [rm_measured_out](repeating: rm_measured_out(), count: 1)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_phys_stats_z_from_p_u(rm_measured(value: p.value, std_dev: p.stdDev), &out, &detail)
        try PhysStats.check(code, detail)
        return out.map{ UncertainResult(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }[0]
    }

    /// Call `rm_phys_stats_z_from_p_propagate`.
    public static func zFromPPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagationResult {
        guard values.count == 1 else {
            throw PhysStatsError.lengthMismatch("value")
        }
        guard stdDevs.count == 1 else {
            throw PhysStatsError.lengthMismatch("std_dev")
        }
        guard correlation == nil || correlation?.count == 1 else {
            throw PhysStatsError.lengthMismatch("corr")
        }
        var out = [rm_measured_out](repeating: rm_measured_out(), count: 1)
        var grad = [Double](repeating: 0, count: 1)
        var detail = RmPhysstatsErrorDetail()
        let code = values.withUnsafeBufferPointer { values in
            stdDevs.withUnsafeBufferPointer { stdDevs in
                withOptionalPointer(correlation) { correlation in
                    rm_phys_stats_z_from_p_propagate(values.baseAddress, stdDevs.baseAddress, correlation, &out, &grad, &detail)
                }
            }
        }
        try PhysStats.check(code, detail)
        return PropagationResult(outputs: out.map{ UncertainResult(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }, gradient: grad)
    }

    /// Call `rm_phys_stats_z_from_p_f32_u`.
    public static func zFromP(p: MeasuredF32) throws -> UncertainResultF32 {
        var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 1)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_phys_stats_z_from_p_f32_u(rm_measured_f32(value: p.value, std_dev: p.stdDev), &out, &detail)
        try PhysStats.check(code, detail)
        return out.map{ UncertainResultF32(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }[0]
    }

    /// Call `rm_phys_stats_z_from_p_f32_propagate`.
    public static func zFromPPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationResultF32 {
        guard values.count == 1 else {
            throw PhysStatsError.lengthMismatch("value")
        }
        guard stdDevs.count == 1 else {
            throw PhysStatsError.lengthMismatch("std_dev")
        }
        guard correlation == nil || correlation?.count == 1 else {
            throw PhysStatsError.lengthMismatch("corr")
        }
        var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 1)
        var grad = [Float](repeating: 0, count: 1)
        var detail = RmPhysstatsErrorDetail()
        let code = values.withUnsafeBufferPointer { values in
            stdDevs.withUnsafeBufferPointer { stdDevs in
                withOptionalPointer(correlation) { correlation in
                    rm_phys_stats_z_from_p_f32_propagate(values.baseAddress, stdDevs.baseAddress, correlation, &out, &grad, &detail)
                }
            }
        }
        try PhysStats.check(code, detail)
        return PropagationResultF32(outputs: out.map{ UncertainResultF32(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }, gradient: grad)
    }

    /// Call `rm_phys_stats_cls_from_q_u`.
    public static func clsFromQ(q: Measured, qAsimov: Measured) throws -> UncertainResult {
        var out = [rm_measured_out](repeating: rm_measured_out(), count: 1)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_phys_stats_cls_from_q_u(rm_measured(value: q.value, std_dev: q.stdDev), rm_measured(value: qAsimov.value, std_dev: qAsimov.stdDev), &out, &detail)
        try PhysStats.check(code, detail)
        return out.map{ UncertainResult(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }[0]
    }

    /// Call `rm_phys_stats_cls_from_q_propagate`.
    public static func clsFromQPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagationResult {
        guard values.count == 2 else {
            throw PhysStatsError.lengthMismatch("value")
        }
        guard stdDevs.count == 2 else {
            throw PhysStatsError.lengthMismatch("std_dev")
        }
        guard correlation == nil || correlation?.count == 4 else {
            throw PhysStatsError.lengthMismatch("corr")
        }
        var out = [rm_measured_out](repeating: rm_measured_out(), count: 1)
        var grad = [Double](repeating: 0, count: 2)
        var detail = RmPhysstatsErrorDetail()
        let code = values.withUnsafeBufferPointer { values in
            stdDevs.withUnsafeBufferPointer { stdDevs in
                withOptionalPointer(correlation) { correlation in
                    rm_phys_stats_cls_from_q_propagate(values.baseAddress, stdDevs.baseAddress, correlation, &out, &grad, &detail)
                }
            }
        }
        try PhysStats.check(code, detail)
        return PropagationResult(outputs: out.map{ UncertainResult(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }, gradient: grad)
    }

    /// Call `rm_phys_stats_cls_from_q_f32_u`.
    public static func clsFromQ(q: MeasuredF32, qAsimov: MeasuredF32) throws -> UncertainResultF32 {
        var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 1)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_phys_stats_cls_from_q_f32_u(rm_measured_f32(value: q.value, std_dev: q.stdDev), rm_measured_f32(value: qAsimov.value, std_dev: qAsimov.stdDev), &out, &detail)
        try PhysStats.check(code, detail)
        return out.map{ UncertainResultF32(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }[0]
    }

    /// Call `rm_phys_stats_cls_from_q_f32_propagate`.
    public static func clsFromQPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationResultF32 {
        guard values.count == 2 else {
            throw PhysStatsError.lengthMismatch("value")
        }
        guard stdDevs.count == 2 else {
            throw PhysStatsError.lengthMismatch("std_dev")
        }
        guard correlation == nil || correlation?.count == 4 else {
            throw PhysStatsError.lengthMismatch("corr")
        }
        var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 1)
        var grad = [Float](repeating: 0, count: 2)
        var detail = RmPhysstatsErrorDetail()
        let code = values.withUnsafeBufferPointer { values in
            stdDevs.withUnsafeBufferPointer { stdDevs in
                withOptionalPointer(correlation) { correlation in
                    rm_phys_stats_cls_from_q_f32_propagate(values.baseAddress, stdDevs.baseAddress, correlation, &out, &grad, &detail)
                }
            }
        }
        try PhysStats.check(code, detail)
        return PropagationResultF32(outputs: out.map{ UncertainResultF32(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }, gradient: grad)
    }

    /// Call `rm_phys_stats_expected_cls_limit_u`.
    public static func expectedClsLimit(sigma: Measured, cl: Measured, nSigma: Measured) throws -> UncertainResult {
        var out = [rm_measured_out](repeating: rm_measured_out(), count: 1)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_phys_stats_expected_cls_limit_u(rm_measured(value: sigma.value, std_dev: sigma.stdDev), rm_measured(value: cl.value, std_dev: cl.stdDev), rm_measured(value: nSigma.value, std_dev: nSigma.stdDev), &out, &detail)
        try PhysStats.check(code, detail)
        return out.map{ UncertainResult(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }[0]
    }

    /// Call `rm_phys_stats_expected_cls_limit_propagate`.
    public static func expectedClsLimitPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagationResult {
        guard values.count == 3 else {
            throw PhysStatsError.lengthMismatch("value")
        }
        guard stdDevs.count == 3 else {
            throw PhysStatsError.lengthMismatch("std_dev")
        }
        guard correlation == nil || correlation?.count == 9 else {
            throw PhysStatsError.lengthMismatch("corr")
        }
        var out = [rm_measured_out](repeating: rm_measured_out(), count: 1)
        var grad = [Double](repeating: 0, count: 3)
        var detail = RmPhysstatsErrorDetail()
        let code = values.withUnsafeBufferPointer { values in
            stdDevs.withUnsafeBufferPointer { stdDevs in
                withOptionalPointer(correlation) { correlation in
                    rm_phys_stats_expected_cls_limit_propagate(values.baseAddress, stdDevs.baseAddress, correlation, &out, &grad, &detail)
                }
            }
        }
        try PhysStats.check(code, detail)
        return PropagationResult(outputs: out.map{ UncertainResult(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }, gradient: grad)
    }

    /// Call `rm_phys_stats_expected_cls_limit_f32_u`.
    public static func expectedClsLimit(sigma: MeasuredF32, cl: MeasuredF32, nSigma: MeasuredF32) throws -> UncertainResultF32 {
        var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 1)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_phys_stats_expected_cls_limit_f32_u(rm_measured_f32(value: sigma.value, std_dev: sigma.stdDev), rm_measured_f32(value: cl.value, std_dev: cl.stdDev), rm_measured_f32(value: nSigma.value, std_dev: nSigma.stdDev), &out, &detail)
        try PhysStats.check(code, detail)
        return out.map{ UncertainResultF32(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }[0]
    }

    /// Call `rm_phys_stats_expected_cls_limit_f32_propagate`.
    public static func expectedClsLimitPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationResultF32 {
        guard values.count == 3 else {
            throw PhysStatsError.lengthMismatch("value")
        }
        guard stdDevs.count == 3 else {
            throw PhysStatsError.lengthMismatch("std_dev")
        }
        guard correlation == nil || correlation?.count == 9 else {
            throw PhysStatsError.lengthMismatch("corr")
        }
        var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 1)
        var grad = [Float](repeating: 0, count: 3)
        var detail = RmPhysstatsErrorDetail()
        let code = values.withUnsafeBufferPointer { values in
            stdDevs.withUnsafeBufferPointer { stdDevs in
                withOptionalPointer(correlation) { correlation in
                    rm_phys_stats_expected_cls_limit_f32_propagate(values.baseAddress, stdDevs.baseAddress, correlation, &out, &grad, &detail)
                }
            }
        }
        try PhysStats.check(code, detail)
        return PropagationResultF32(outputs: out.map{ UncertainResultF32(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }, gradient: grad)
    }

    /// Call `rm_phys_stats_gross_vitells_p_global_u`.
    public static func grossVitellsPGlobal(q: Measured, nRef: Measured, qRef: Measured) throws -> UncertainResult {
        var out = [rm_measured_out](repeating: rm_measured_out(), count: 1)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_phys_stats_gross_vitells_p_global_u(rm_measured(value: q.value, std_dev: q.stdDev), rm_measured(value: nRef.value, std_dev: nRef.stdDev), rm_measured(value: qRef.value, std_dev: qRef.stdDev), &out, &detail)
        try PhysStats.check(code, detail)
        return out.map{ UncertainResult(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }[0]
    }

    /// Call `rm_phys_stats_gross_vitells_p_global_propagate`.
    public static func grossVitellsPGlobalPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagationResult {
        guard values.count == 3 else {
            throw PhysStatsError.lengthMismatch("value")
        }
        guard stdDevs.count == 3 else {
            throw PhysStatsError.lengthMismatch("std_dev")
        }
        guard correlation == nil || correlation?.count == 9 else {
            throw PhysStatsError.lengthMismatch("corr")
        }
        var out = [rm_measured_out](repeating: rm_measured_out(), count: 1)
        var grad = [Double](repeating: 0, count: 3)
        var detail = RmPhysstatsErrorDetail()
        let code = values.withUnsafeBufferPointer { values in
            stdDevs.withUnsafeBufferPointer { stdDevs in
                withOptionalPointer(correlation) { correlation in
                    rm_phys_stats_gross_vitells_p_global_propagate(values.baseAddress, stdDevs.baseAddress, correlation, &out, &grad, &detail)
                }
            }
        }
        try PhysStats.check(code, detail)
        return PropagationResult(outputs: out.map{ UncertainResult(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }, gradient: grad)
    }

    /// Call `rm_phys_stats_gross_vitells_p_global_f32_u`.
    public static func grossVitellsPGlobal(q: MeasuredF32, nRef: MeasuredF32, qRef: MeasuredF32) throws -> UncertainResultF32 {
        var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 1)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_phys_stats_gross_vitells_p_global_f32_u(rm_measured_f32(value: q.value, std_dev: q.stdDev), rm_measured_f32(value: nRef.value, std_dev: nRef.stdDev), rm_measured_f32(value: qRef.value, std_dev: qRef.stdDev), &out, &detail)
        try PhysStats.check(code, detail)
        return out.map{ UncertainResultF32(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }[0]
    }

    /// Call `rm_phys_stats_gross_vitells_p_global_f32_propagate`.
    public static func grossVitellsPGlobalPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationResultF32 {
        guard values.count == 3 else {
            throw PhysStatsError.lengthMismatch("value")
        }
        guard stdDevs.count == 3 else {
            throw PhysStatsError.lengthMismatch("std_dev")
        }
        guard correlation == nil || correlation?.count == 9 else {
            throw PhysStatsError.lengthMismatch("corr")
        }
        var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 1)
        var grad = [Float](repeating: 0, count: 3)
        var detail = RmPhysstatsErrorDetail()
        let code = values.withUnsafeBufferPointer { values in
            stdDevs.withUnsafeBufferPointer { stdDevs in
                withOptionalPointer(correlation) { correlation in
                    rm_phys_stats_gross_vitells_p_global_f32_propagate(values.baseAddress, stdDevs.baseAddress, correlation, &out, &grad, &detail)
                }
            }
        }
        try PhysStats.check(code, detail)
        return PropagationResultF32(outputs: out.map{ UncertainResultF32(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }, gradient: grad)
    }

    /// Call `rm_phys_stats_trials_factor_u`.
    public static func trialsFactor(q: Measured, nRef: Measured, qRef: Measured) throws -> UncertainResult {
        var out = [rm_measured_out](repeating: rm_measured_out(), count: 1)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_phys_stats_trials_factor_u(rm_measured(value: q.value, std_dev: q.stdDev), rm_measured(value: nRef.value, std_dev: nRef.stdDev), rm_measured(value: qRef.value, std_dev: qRef.stdDev), &out, &detail)
        try PhysStats.check(code, detail)
        return out.map{ UncertainResult(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }[0]
    }

    /// Call `rm_phys_stats_trials_factor_propagate`.
    public static func trialsFactorPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagationResult {
        guard values.count == 3 else {
            throw PhysStatsError.lengthMismatch("value")
        }
        guard stdDevs.count == 3 else {
            throw PhysStatsError.lengthMismatch("std_dev")
        }
        guard correlation == nil || correlation?.count == 9 else {
            throw PhysStatsError.lengthMismatch("corr")
        }
        var out = [rm_measured_out](repeating: rm_measured_out(), count: 1)
        var grad = [Double](repeating: 0, count: 3)
        var detail = RmPhysstatsErrorDetail()
        let code = values.withUnsafeBufferPointer { values in
            stdDevs.withUnsafeBufferPointer { stdDevs in
                withOptionalPointer(correlation) { correlation in
                    rm_phys_stats_trials_factor_propagate(values.baseAddress, stdDevs.baseAddress, correlation, &out, &grad, &detail)
                }
            }
        }
        try PhysStats.check(code, detail)
        return PropagationResult(outputs: out.map{ UncertainResult(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }, gradient: grad)
    }

    /// Call `rm_phys_stats_trials_factor_f32_u`.
    public static func trialsFactor(q: MeasuredF32, nRef: MeasuredF32, qRef: MeasuredF32) throws -> UncertainResultF32 {
        var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 1)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_phys_stats_trials_factor_f32_u(rm_measured_f32(value: q.value, std_dev: q.stdDev), rm_measured_f32(value: nRef.value, std_dev: nRef.stdDev), rm_measured_f32(value: qRef.value, std_dev: qRef.stdDev), &out, &detail)
        try PhysStats.check(code, detail)
        return out.map{ UncertainResultF32(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }[0]
    }

    /// Call `rm_phys_stats_trials_factor_f32_propagate`.
    public static func trialsFactorPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationResultF32 {
        guard values.count == 3 else {
            throw PhysStatsError.lengthMismatch("value")
        }
        guard stdDevs.count == 3 else {
            throw PhysStatsError.lengthMismatch("std_dev")
        }
        guard correlation == nil || correlation?.count == 9 else {
            throw PhysStatsError.lengthMismatch("corr")
        }
        var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 1)
        var grad = [Float](repeating: 0, count: 3)
        var detail = RmPhysstatsErrorDetail()
        let code = values.withUnsafeBufferPointer { values in
            stdDevs.withUnsafeBufferPointer { stdDevs in
                withOptionalPointer(correlation) { correlation in
                    rm_phys_stats_trials_factor_f32_propagate(values.baseAddress, stdDevs.baseAddress, correlation, &out, &grad, &detail)
                }
            }
        }
        try PhysStats.check(code, detail)
        return PropagationResultF32(outputs: out.map{ UncertainResultF32(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }, gradient: grad)
    }

    /// Call `rm_phys_stats_sidak_p_global_u`.
    public static func sidakPGlobal(pLocal: Measured, trials: Measured) throws -> UncertainResult {
        var out = [rm_measured_out](repeating: rm_measured_out(), count: 1)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_phys_stats_sidak_p_global_u(rm_measured(value: pLocal.value, std_dev: pLocal.stdDev), rm_measured(value: trials.value, std_dev: trials.stdDev), &out, &detail)
        try PhysStats.check(code, detail)
        return out.map{ UncertainResult(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }[0]
    }

    /// Call `rm_phys_stats_sidak_p_global_propagate`.
    public static func sidakPGlobalPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagationResult {
        guard values.count == 2 else {
            throw PhysStatsError.lengthMismatch("value")
        }
        guard stdDevs.count == 2 else {
            throw PhysStatsError.lengthMismatch("std_dev")
        }
        guard correlation == nil || correlation?.count == 4 else {
            throw PhysStatsError.lengthMismatch("corr")
        }
        var out = [rm_measured_out](repeating: rm_measured_out(), count: 1)
        var grad = [Double](repeating: 0, count: 2)
        var detail = RmPhysstatsErrorDetail()
        let code = values.withUnsafeBufferPointer { values in
            stdDevs.withUnsafeBufferPointer { stdDevs in
                withOptionalPointer(correlation) { correlation in
                    rm_phys_stats_sidak_p_global_propagate(values.baseAddress, stdDevs.baseAddress, correlation, &out, &grad, &detail)
                }
            }
        }
        try PhysStats.check(code, detail)
        return PropagationResult(outputs: out.map{ UncertainResult(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }, gradient: grad)
    }

    /// Call `rm_phys_stats_sidak_p_global_f32_u`.
    public static func sidakPGlobal(pLocal: MeasuredF32, trials: MeasuredF32) throws -> UncertainResultF32 {
        var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 1)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_phys_stats_sidak_p_global_f32_u(rm_measured_f32(value: pLocal.value, std_dev: pLocal.stdDev), rm_measured_f32(value: trials.value, std_dev: trials.stdDev), &out, &detail)
        try PhysStats.check(code, detail)
        return out.map{ UncertainResultF32(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }[0]
    }

    /// Call `rm_phys_stats_sidak_p_global_f32_propagate`.
    public static func sidakPGlobalPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationResultF32 {
        guard values.count == 2 else {
            throw PhysStatsError.lengthMismatch("value")
        }
        guard stdDevs.count == 2 else {
            throw PhysStatsError.lengthMismatch("std_dev")
        }
        guard correlation == nil || correlation?.count == 4 else {
            throw PhysStatsError.lengthMismatch("corr")
        }
        var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 1)
        var grad = [Float](repeating: 0, count: 2)
        var detail = RmPhysstatsErrorDetail()
        let code = values.withUnsafeBufferPointer { values in
            stdDevs.withUnsafeBufferPointer { stdDevs in
                withOptionalPointer(correlation) { correlation in
                    rm_phys_stats_sidak_p_global_f32_propagate(values.baseAddress, stdDevs.baseAddress, correlation, &out, &grad, &detail)
                }
            }
        }
        try PhysStats.check(code, detail)
        return PropagationResultF32(outputs: out.map{ UncertainResultF32(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }, gradient: grad)
    }

    /// Call `rm_phys_stats_li_ma_z_u`.
    public static func liMaZ(nOn: UInt32, nOff: UInt32, alpha: Measured) throws -> UncertainResult {
        var out = [rm_measured_out](repeating: rm_measured_out(), count: 1)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_phys_stats_li_ma_z_u(nOn, nOff, rm_measured(value: alpha.value, std_dev: alpha.stdDev), &out, &detail)
        try PhysStats.check(code, detail)
        return out.map{ UncertainResult(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }[0]
    }

    /// Call `rm_phys_stats_li_ma_z_propagate`.
    public static func liMaZPropagate(nOn: UInt32, nOff: UInt32, values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagationResult {
        guard values.count == 1 else {
            throw PhysStatsError.lengthMismatch("value")
        }
        guard stdDevs.count == 1 else {
            throw PhysStatsError.lengthMismatch("std_dev")
        }
        guard correlation == nil || correlation?.count == 1 else {
            throw PhysStatsError.lengthMismatch("corr")
        }
        var out = [rm_measured_out](repeating: rm_measured_out(), count: 1)
        var grad = [Double](repeating: 0, count: 1)
        var detail = RmPhysstatsErrorDetail()
        let code = values.withUnsafeBufferPointer { values in
            stdDevs.withUnsafeBufferPointer { stdDevs in
                withOptionalPointer(correlation) { correlation in
                    rm_phys_stats_li_ma_z_propagate(nOn, nOff, values.baseAddress, stdDevs.baseAddress, correlation, &out, &grad, &detail)
                }
            }
        }
        try PhysStats.check(code, detail)
        return PropagationResult(outputs: out.map{ UncertainResult(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }, gradient: grad)
    }

    /// Call `rm_phys_stats_li_ma_z_f32_u`.
    public static func liMaZ(nOn: UInt32, nOff: UInt32, alpha: MeasuredF32) throws -> UncertainResultF32 {
        var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 1)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_phys_stats_li_ma_z_f32_u(nOn, nOff, rm_measured_f32(value: alpha.value, std_dev: alpha.stdDev), &out, &detail)
        try PhysStats.check(code, detail)
        return out.map{ UncertainResultF32(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }[0]
    }

    /// Call `rm_phys_stats_li_ma_z_f32_propagate`.
    public static func liMaZPropagate(nOn: UInt32, nOff: UInt32, values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationResultF32 {
        guard values.count == 1 else {
            throw PhysStatsError.lengthMismatch("value")
        }
        guard stdDevs.count == 1 else {
            throw PhysStatsError.lengthMismatch("std_dev")
        }
        guard correlation == nil || correlation?.count == 1 else {
            throw PhysStatsError.lengthMismatch("corr")
        }
        var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 1)
        var grad = [Float](repeating: 0, count: 1)
        var detail = RmPhysstatsErrorDetail()
        let code = values.withUnsafeBufferPointer { values in
            stdDevs.withUnsafeBufferPointer { stdDevs in
                withOptionalPointer(correlation) { correlation in
                    rm_phys_stats_li_ma_z_f32_propagate(nOn, nOff, values.baseAddress, stdDevs.baseAddress, correlation, &out, &grad, &detail)
                }
            }
        }
        try PhysStats.check(code, detail)
        return PropagationResultF32(outputs: out.map{ UncertainResultF32(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }, gradient: grad)
    }

    /// Call `rm_phys_stats_onoff_profile_b_u`.
    public static func onoffProfileB(nOn: UInt32, nOff: UInt32, tau: Measured, s: Measured) throws -> UncertainResult {
        var out = [rm_measured_out](repeating: rm_measured_out(), count: 1)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_phys_stats_onoff_profile_b_u(nOn, nOff, rm_measured(value: tau.value, std_dev: tau.stdDev), rm_measured(value: s.value, std_dev: s.stdDev), &out, &detail)
        try PhysStats.check(code, detail)
        return out.map{ UncertainResult(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }[0]
    }

    /// Call `rm_phys_stats_onoff_profile_b_propagate`.
    public static func onoffProfileBPropagate(nOn: UInt32, nOff: UInt32, values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagationResult {
        guard values.count == 2 else {
            throw PhysStatsError.lengthMismatch("value")
        }
        guard stdDevs.count == 2 else {
            throw PhysStatsError.lengthMismatch("std_dev")
        }
        guard correlation == nil || correlation?.count == 4 else {
            throw PhysStatsError.lengthMismatch("corr")
        }
        var out = [rm_measured_out](repeating: rm_measured_out(), count: 1)
        var grad = [Double](repeating: 0, count: 2)
        var detail = RmPhysstatsErrorDetail()
        let code = values.withUnsafeBufferPointer { values in
            stdDevs.withUnsafeBufferPointer { stdDevs in
                withOptionalPointer(correlation) { correlation in
                    rm_phys_stats_onoff_profile_b_propagate(nOn, nOff, values.baseAddress, stdDevs.baseAddress, correlation, &out, &grad, &detail)
                }
            }
        }
        try PhysStats.check(code, detail)
        return PropagationResult(outputs: out.map{ UncertainResult(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }, gradient: grad)
    }

    /// Call `rm_phys_stats_onoff_profile_b_f32_u`.
    public static func onoffProfileB(nOn: UInt32, nOff: UInt32, tau: MeasuredF32, s: MeasuredF32) throws -> UncertainResultF32 {
        var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 1)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_phys_stats_onoff_profile_b_f32_u(nOn, nOff, rm_measured_f32(value: tau.value, std_dev: tau.stdDev), rm_measured_f32(value: s.value, std_dev: s.stdDev), &out, &detail)
        try PhysStats.check(code, detail)
        return out.map{ UncertainResultF32(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }[0]
    }

    /// Call `rm_phys_stats_onoff_profile_b_f32_propagate`.
    public static func onoffProfileBPropagate(nOn: UInt32, nOff: UInt32, values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationResultF32 {
        guard values.count == 2 else {
            throw PhysStatsError.lengthMismatch("value")
        }
        guard stdDevs.count == 2 else {
            throw PhysStatsError.lengthMismatch("std_dev")
        }
        guard correlation == nil || correlation?.count == 4 else {
            throw PhysStatsError.lengthMismatch("corr")
        }
        var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 1)
        var grad = [Float](repeating: 0, count: 2)
        var detail = RmPhysstatsErrorDetail()
        let code = values.withUnsafeBufferPointer { values in
            stdDevs.withUnsafeBufferPointer { stdDevs in
                withOptionalPointer(correlation) { correlation in
                    rm_phys_stats_onoff_profile_b_f32_propagate(nOn, nOff, values.baseAddress, stdDevs.baseAddress, correlation, &out, &grad, &detail)
                }
            }
        }
        try PhysStats.check(code, detail)
        return PropagationResultF32(outputs: out.map{ UncertainResultF32(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }, gradient: grad)
    }

    /// Call `rm_phys_stats_onoff_q_u`.
    public static func onoffQ(nOn: UInt32, nOff: UInt32, tau: Measured, s: Measured) throws -> UncertainResult {
        var out = [rm_measured_out](repeating: rm_measured_out(), count: 1)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_phys_stats_onoff_q_u(nOn, nOff, rm_measured(value: tau.value, std_dev: tau.stdDev), rm_measured(value: s.value, std_dev: s.stdDev), &out, &detail)
        try PhysStats.check(code, detail)
        return out.map{ UncertainResult(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }[0]
    }

    /// Call `rm_phys_stats_onoff_q_propagate`.
    public static func onoffQPropagate(nOn: UInt32, nOff: UInt32, values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagationResult {
        guard values.count == 2 else {
            throw PhysStatsError.lengthMismatch("value")
        }
        guard stdDevs.count == 2 else {
            throw PhysStatsError.lengthMismatch("std_dev")
        }
        guard correlation == nil || correlation?.count == 4 else {
            throw PhysStatsError.lengthMismatch("corr")
        }
        var out = [rm_measured_out](repeating: rm_measured_out(), count: 1)
        var grad = [Double](repeating: 0, count: 2)
        var detail = RmPhysstatsErrorDetail()
        let code = values.withUnsafeBufferPointer { values in
            stdDevs.withUnsafeBufferPointer { stdDevs in
                withOptionalPointer(correlation) { correlation in
                    rm_phys_stats_onoff_q_propagate(nOn, nOff, values.baseAddress, stdDevs.baseAddress, correlation, &out, &grad, &detail)
                }
            }
        }
        try PhysStats.check(code, detail)
        return PropagationResult(outputs: out.map{ UncertainResult(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }, gradient: grad)
    }

    /// Call `rm_phys_stats_onoff_q_f32_u`.
    public static func onoffQ(nOn: UInt32, nOff: UInt32, tau: MeasuredF32, s: MeasuredF32) throws -> UncertainResultF32 {
        var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 1)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_phys_stats_onoff_q_f32_u(nOn, nOff, rm_measured_f32(value: tau.value, std_dev: tau.stdDev), rm_measured_f32(value: s.value, std_dev: s.stdDev), &out, &detail)
        try PhysStats.check(code, detail)
        return out.map{ UncertainResultF32(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }[0]
    }

    /// Call `rm_phys_stats_onoff_q_f32_propagate`.
    public static func onoffQPropagate(nOn: UInt32, nOff: UInt32, values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationResultF32 {
        guard values.count == 2 else {
            throw PhysStatsError.lengthMismatch("value")
        }
        guard stdDevs.count == 2 else {
            throw PhysStatsError.lengthMismatch("std_dev")
        }
        guard correlation == nil || correlation?.count == 4 else {
            throw PhysStatsError.lengthMismatch("corr")
        }
        var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 1)
        var grad = [Float](repeating: 0, count: 2)
        var detail = RmPhysstatsErrorDetail()
        let code = values.withUnsafeBufferPointer { values in
            stdDevs.withUnsafeBufferPointer { stdDevs in
                withOptionalPointer(correlation) { correlation in
                    rm_phys_stats_onoff_q_f32_propagate(nOn, nOff, values.baseAddress, stdDevs.baseAddress, correlation, &out, &grad, &detail)
                }
            }
        }
        try PhysStats.check(code, detail)
        return PropagationResultF32(outputs: out.map{ UncertainResultF32(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }, gradient: grad)
    }

    /// Call `rm_phys_stats_poisson_pmf_u`.
    public static func poissonPmf(n: UInt32, mu: Measured) throws -> UncertainResult {
        var out = [rm_measured_out](repeating: rm_measured_out(), count: 1)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_phys_stats_poisson_pmf_u(n, rm_measured(value: mu.value, std_dev: mu.stdDev), &out, &detail)
        try PhysStats.check(code, detail)
        return out.map{ UncertainResult(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }[0]
    }

    /// Call `rm_phys_stats_poisson_pmf_propagate`.
    public static func poissonPmfPropagate(n: UInt32, values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagationResult {
        guard values.count == 1 else {
            throw PhysStatsError.lengthMismatch("value")
        }
        guard stdDevs.count == 1 else {
            throw PhysStatsError.lengthMismatch("std_dev")
        }
        guard correlation == nil || correlation?.count == 1 else {
            throw PhysStatsError.lengthMismatch("corr")
        }
        var out = [rm_measured_out](repeating: rm_measured_out(), count: 1)
        var grad = [Double](repeating: 0, count: 1)
        var detail = RmPhysstatsErrorDetail()
        let code = values.withUnsafeBufferPointer { values in
            stdDevs.withUnsafeBufferPointer { stdDevs in
                withOptionalPointer(correlation) { correlation in
                    rm_phys_stats_poisson_pmf_propagate(n, values.baseAddress, stdDevs.baseAddress, correlation, &out, &grad, &detail)
                }
            }
        }
        try PhysStats.check(code, detail)
        return PropagationResult(outputs: out.map{ UncertainResult(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }, gradient: grad)
    }

    /// Call `rm_phys_stats_poisson_pmf_f32_u`.
    public static func poissonPmf(n: UInt32, mu: MeasuredF32) throws -> UncertainResultF32 {
        var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 1)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_phys_stats_poisson_pmf_f32_u(n, rm_measured_f32(value: mu.value, std_dev: mu.stdDev), &out, &detail)
        try PhysStats.check(code, detail)
        return out.map{ UncertainResultF32(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }[0]
    }

    /// Call `rm_phys_stats_poisson_pmf_f32_propagate`.
    public static func poissonPmfPropagate(n: UInt32, values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationResultF32 {
        guard values.count == 1 else {
            throw PhysStatsError.lengthMismatch("value")
        }
        guard stdDevs.count == 1 else {
            throw PhysStatsError.lengthMismatch("std_dev")
        }
        guard correlation == nil || correlation?.count == 1 else {
            throw PhysStatsError.lengthMismatch("corr")
        }
        var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 1)
        var grad = [Float](repeating: 0, count: 1)
        var detail = RmPhysstatsErrorDetail()
        let code = values.withUnsafeBufferPointer { values in
            stdDevs.withUnsafeBufferPointer { stdDevs in
                withOptionalPointer(correlation) { correlation in
                    rm_phys_stats_poisson_pmf_f32_propagate(n, values.baseAddress, stdDevs.baseAddress, correlation, &out, &grad, &detail)
                }
            }
        }
        try PhysStats.check(code, detail)
        return PropagationResultF32(outputs: out.map{ UncertainResultF32(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }, gradient: grad)
    }

    /// Call `rm_phys_stats_poisson_cdf_u`.
    public static func poissonCdf(n: UInt32, mu: Measured) throws -> UncertainResult {
        var out = [rm_measured_out](repeating: rm_measured_out(), count: 1)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_phys_stats_poisson_cdf_u(n, rm_measured(value: mu.value, std_dev: mu.stdDev), &out, &detail)
        try PhysStats.check(code, detail)
        return out.map{ UncertainResult(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }[0]
    }

    /// Call `rm_phys_stats_poisson_cdf_propagate`.
    public static func poissonCdfPropagate(n: UInt32, values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagationResult {
        guard values.count == 1 else {
            throw PhysStatsError.lengthMismatch("value")
        }
        guard stdDevs.count == 1 else {
            throw PhysStatsError.lengthMismatch("std_dev")
        }
        guard correlation == nil || correlation?.count == 1 else {
            throw PhysStatsError.lengthMismatch("corr")
        }
        var out = [rm_measured_out](repeating: rm_measured_out(), count: 1)
        var grad = [Double](repeating: 0, count: 1)
        var detail = RmPhysstatsErrorDetail()
        let code = values.withUnsafeBufferPointer { values in
            stdDevs.withUnsafeBufferPointer { stdDevs in
                withOptionalPointer(correlation) { correlation in
                    rm_phys_stats_poisson_cdf_propagate(n, values.baseAddress, stdDevs.baseAddress, correlation, &out, &grad, &detail)
                }
            }
        }
        try PhysStats.check(code, detail)
        return PropagationResult(outputs: out.map{ UncertainResult(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }, gradient: grad)
    }

    /// Call `rm_phys_stats_poisson_cdf_f32_u`.
    public static func poissonCdf(n: UInt32, mu: MeasuredF32) throws -> UncertainResultF32 {
        var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 1)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_phys_stats_poisson_cdf_f32_u(n, rm_measured_f32(value: mu.value, std_dev: mu.stdDev), &out, &detail)
        try PhysStats.check(code, detail)
        return out.map{ UncertainResultF32(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }[0]
    }

    /// Call `rm_phys_stats_poisson_cdf_f32_propagate`.
    public static func poissonCdfPropagate(n: UInt32, values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationResultF32 {
        guard values.count == 1 else {
            throw PhysStatsError.lengthMismatch("value")
        }
        guard stdDevs.count == 1 else {
            throw PhysStatsError.lengthMismatch("std_dev")
        }
        guard correlation == nil || correlation?.count == 1 else {
            throw PhysStatsError.lengthMismatch("corr")
        }
        var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 1)
        var grad = [Float](repeating: 0, count: 1)
        var detail = RmPhysstatsErrorDetail()
        let code = values.withUnsafeBufferPointer { values in
            stdDevs.withUnsafeBufferPointer { stdDevs in
                withOptionalPointer(correlation) { correlation in
                    rm_phys_stats_poisson_cdf_f32_propagate(n, values.baseAddress, stdDevs.baseAddress, correlation, &out, &grad, &detail)
                }
            }
        }
        try PhysStats.check(code, detail)
        return PropagationResultF32(outputs: out.map{ UncertainResultF32(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }, gradient: grad)
    }

    /// Call `rm_phys_stats_poisson_sf_u`.
    public static func poissonSf(n: UInt32, mu: Measured) throws -> UncertainResult {
        var out = [rm_measured_out](repeating: rm_measured_out(), count: 1)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_phys_stats_poisson_sf_u(n, rm_measured(value: mu.value, std_dev: mu.stdDev), &out, &detail)
        try PhysStats.check(code, detail)
        return out.map{ UncertainResult(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }[0]
    }

    /// Call `rm_phys_stats_poisson_sf_propagate`.
    public static func poissonSfPropagate(n: UInt32, values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagationResult {
        guard values.count == 1 else {
            throw PhysStatsError.lengthMismatch("value")
        }
        guard stdDevs.count == 1 else {
            throw PhysStatsError.lengthMismatch("std_dev")
        }
        guard correlation == nil || correlation?.count == 1 else {
            throw PhysStatsError.lengthMismatch("corr")
        }
        var out = [rm_measured_out](repeating: rm_measured_out(), count: 1)
        var grad = [Double](repeating: 0, count: 1)
        var detail = RmPhysstatsErrorDetail()
        let code = values.withUnsafeBufferPointer { values in
            stdDevs.withUnsafeBufferPointer { stdDevs in
                withOptionalPointer(correlation) { correlation in
                    rm_phys_stats_poisson_sf_propagate(n, values.baseAddress, stdDevs.baseAddress, correlation, &out, &grad, &detail)
                }
            }
        }
        try PhysStats.check(code, detail)
        return PropagationResult(outputs: out.map{ UncertainResult(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }, gradient: grad)
    }

    /// Call `rm_phys_stats_poisson_sf_f32_u`.
    public static func poissonSf(n: UInt32, mu: MeasuredF32) throws -> UncertainResultF32 {
        var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 1)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_phys_stats_poisson_sf_f32_u(n, rm_measured_f32(value: mu.value, std_dev: mu.stdDev), &out, &detail)
        try PhysStats.check(code, detail)
        return out.map{ UncertainResultF32(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }[0]
    }

    /// Call `rm_phys_stats_poisson_sf_f32_propagate`.
    public static func poissonSfPropagate(n: UInt32, values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationResultF32 {
        guard values.count == 1 else {
            throw PhysStatsError.lengthMismatch("value")
        }
        guard stdDevs.count == 1 else {
            throw PhysStatsError.lengthMismatch("std_dev")
        }
        guard correlation == nil || correlation?.count == 1 else {
            throw PhysStatsError.lengthMismatch("corr")
        }
        var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 1)
        var grad = [Float](repeating: 0, count: 1)
        var detail = RmPhysstatsErrorDetail()
        let code = values.withUnsafeBufferPointer { values in
            stdDevs.withUnsafeBufferPointer { stdDevs in
                withOptionalPointer(correlation) { correlation in
                    rm_phys_stats_poisson_sf_f32_propagate(n, values.baseAddress, stdDevs.baseAddress, correlation, &out, &grad, &detail)
                }
            }
        }
        try PhysStats.check(code, detail)
        return PropagationResultF32(outputs: out.map{ UncertainResultF32(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }, gradient: grad)
    }

    /// Call `rm_phys_stats_cls_upper_limit_u`.
    public static func clsUpperLimit(n: UInt32, b: Measured, cl: Measured) throws -> UncertainResult {
        var out = [rm_measured_out](repeating: rm_measured_out(), count: 1)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_phys_stats_cls_upper_limit_u(n, rm_measured(value: b.value, std_dev: b.stdDev), rm_measured(value: cl.value, std_dev: cl.stdDev), &out, &detail)
        try PhysStats.check(code, detail)
        return out.map{ UncertainResult(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }[0]
    }

    /// Call `rm_phys_stats_cls_upper_limit_propagate`.
    public static func clsUpperLimitPropagate(n: UInt32, values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagationResult {
        guard values.count == 2 else {
            throw PhysStatsError.lengthMismatch("value")
        }
        guard stdDevs.count == 2 else {
            throw PhysStatsError.lengthMismatch("std_dev")
        }
        guard correlation == nil || correlation?.count == 4 else {
            throw PhysStatsError.lengthMismatch("corr")
        }
        var out = [rm_measured_out](repeating: rm_measured_out(), count: 1)
        var grad = [Double](repeating: 0, count: 2)
        var detail = RmPhysstatsErrorDetail()
        let code = values.withUnsafeBufferPointer { values in
            stdDevs.withUnsafeBufferPointer { stdDevs in
                withOptionalPointer(correlation) { correlation in
                    rm_phys_stats_cls_upper_limit_propagate(n, values.baseAddress, stdDevs.baseAddress, correlation, &out, &grad, &detail)
                }
            }
        }
        try PhysStats.check(code, detail)
        return PropagationResult(outputs: out.map{ UncertainResult(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }, gradient: grad)
    }

    /// Call `rm_phys_stats_cls_upper_limit_f32_u`.
    public static func clsUpperLimit(n: UInt32, b: MeasuredF32, cl: MeasuredF32) throws -> UncertainResultF32 {
        var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 1)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_phys_stats_cls_upper_limit_f32_u(n, rm_measured_f32(value: b.value, std_dev: b.stdDev), rm_measured_f32(value: cl.value, std_dev: cl.stdDev), &out, &detail)
        try PhysStats.check(code, detail)
        return out.map{ UncertainResultF32(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }[0]
    }

    /// Call `rm_phys_stats_cls_upper_limit_f32_propagate`.
    public static func clsUpperLimitPropagate(n: UInt32, values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationResultF32 {
        guard values.count == 2 else {
            throw PhysStatsError.lengthMismatch("value")
        }
        guard stdDevs.count == 2 else {
            throw PhysStatsError.lengthMismatch("std_dev")
        }
        guard correlation == nil || correlation?.count == 4 else {
            throw PhysStatsError.lengthMismatch("corr")
        }
        var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 1)
        var grad = [Float](repeating: 0, count: 2)
        var detail = RmPhysstatsErrorDetail()
        let code = values.withUnsafeBufferPointer { values in
            stdDevs.withUnsafeBufferPointer { stdDevs in
                withOptionalPointer(correlation) { correlation in
                    rm_phys_stats_cls_upper_limit_f32_propagate(n, values.baseAddress, stdDevs.baseAddress, correlation, &out, &grad, &detail)
                }
            }
        }
        try PhysStats.check(code, detail)
        return PropagationResultF32(outputs: out.map{ UncertainResultF32(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }, gradient: grad)
    }

    /// Call `rm_phys_stats_lr_discovery_z_u`.
    public static func lrDiscoveryZ(n: UInt32, b: Measured) throws -> UncertainResult {
        var out = [rm_measured_out](repeating: rm_measured_out(), count: 1)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_phys_stats_lr_discovery_z_u(n, rm_measured(value: b.value, std_dev: b.stdDev), &out, &detail)
        try PhysStats.check(code, detail)
        return out.map{ UncertainResult(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }[0]
    }

    /// Call `rm_phys_stats_lr_discovery_z_propagate`.
    public static func lrDiscoveryZPropagate(n: UInt32, values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagationResult {
        guard values.count == 1 else {
            throw PhysStatsError.lengthMismatch("value")
        }
        guard stdDevs.count == 1 else {
            throw PhysStatsError.lengthMismatch("std_dev")
        }
        guard correlation == nil || correlation?.count == 1 else {
            throw PhysStatsError.lengthMismatch("corr")
        }
        var out = [rm_measured_out](repeating: rm_measured_out(), count: 1)
        var grad = [Double](repeating: 0, count: 1)
        var detail = RmPhysstatsErrorDetail()
        let code = values.withUnsafeBufferPointer { values in
            stdDevs.withUnsafeBufferPointer { stdDevs in
                withOptionalPointer(correlation) { correlation in
                    rm_phys_stats_lr_discovery_z_propagate(n, values.baseAddress, stdDevs.baseAddress, correlation, &out, &grad, &detail)
                }
            }
        }
        try PhysStats.check(code, detail)
        return PropagationResult(outputs: out.map{ UncertainResult(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }, gradient: grad)
    }

    /// Call `rm_phys_stats_lr_discovery_z_f32_u`.
    public static func lrDiscoveryZ(n: UInt32, b: MeasuredF32) throws -> UncertainResultF32 {
        var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 1)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_phys_stats_lr_discovery_z_f32_u(n, rm_measured_f32(value: b.value, std_dev: b.stdDev), &out, &detail)
        try PhysStats.check(code, detail)
        return out.map{ UncertainResultF32(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }[0]
    }

    /// Call `rm_phys_stats_lr_discovery_z_f32_propagate`.
    public static func lrDiscoveryZPropagate(n: UInt32, values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationResultF32 {
        guard values.count == 1 else {
            throw PhysStatsError.lengthMismatch("value")
        }
        guard stdDevs.count == 1 else {
            throw PhysStatsError.lengthMismatch("std_dev")
        }
        guard correlation == nil || correlation?.count == 1 else {
            throw PhysStatsError.lengthMismatch("corr")
        }
        var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 1)
        var grad = [Float](repeating: 0, count: 1)
        var detail = RmPhysstatsErrorDetail()
        let code = values.withUnsafeBufferPointer { values in
            stdDevs.withUnsafeBufferPointer { stdDevs in
                withOptionalPointer(correlation) { correlation in
                    rm_phys_stats_lr_discovery_z_f32_propagate(n, values.baseAddress, stdDevs.baseAddress, correlation, &out, &grad, &detail)
                }
            }
        }
        try PhysStats.check(code, detail)
        return PropagationResultF32(outputs: out.map{ UncertainResultF32(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }, gradient: grad)
    }

    /// Call `rm_phys_stats_upper_limit_u`.
    public static func upperLimit(n: UInt32, cl: Measured) throws -> UncertainResult {
        var out = [rm_measured_out](repeating: rm_measured_out(), count: 1)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_phys_stats_upper_limit_u(n, rm_measured(value: cl.value, std_dev: cl.stdDev), &out, &detail)
        try PhysStats.check(code, detail)
        return out.map{ UncertainResult(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }[0]
    }

    /// Call `rm_phys_stats_upper_limit_propagate`.
    public static func upperLimitPropagate(n: UInt32, values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagationResult {
        guard values.count == 1 else {
            throw PhysStatsError.lengthMismatch("value")
        }
        guard stdDevs.count == 1 else {
            throw PhysStatsError.lengthMismatch("std_dev")
        }
        guard correlation == nil || correlation?.count == 1 else {
            throw PhysStatsError.lengthMismatch("corr")
        }
        var out = [rm_measured_out](repeating: rm_measured_out(), count: 1)
        var grad = [Double](repeating: 0, count: 1)
        var detail = RmPhysstatsErrorDetail()
        let code = values.withUnsafeBufferPointer { values in
            stdDevs.withUnsafeBufferPointer { stdDevs in
                withOptionalPointer(correlation) { correlation in
                    rm_phys_stats_upper_limit_propagate(n, values.baseAddress, stdDevs.baseAddress, correlation, &out, &grad, &detail)
                }
            }
        }
        try PhysStats.check(code, detail)
        return PropagationResult(outputs: out.map{ UncertainResult(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }, gradient: grad)
    }

    /// Call `rm_phys_stats_upper_limit_f32_u`.
    public static func upperLimit(n: UInt32, cl: MeasuredF32) throws -> UncertainResultF32 {
        var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 1)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_phys_stats_upper_limit_f32_u(n, rm_measured_f32(value: cl.value, std_dev: cl.stdDev), &out, &detail)
        try PhysStats.check(code, detail)
        return out.map{ UncertainResultF32(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }[0]
    }

    /// Call `rm_phys_stats_upper_limit_f32_propagate`.
    public static func upperLimitPropagate(n: UInt32, values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationResultF32 {
        guard values.count == 1 else {
            throw PhysStatsError.lengthMismatch("value")
        }
        guard stdDevs.count == 1 else {
            throw PhysStatsError.lengthMismatch("std_dev")
        }
        guard correlation == nil || correlation?.count == 1 else {
            throw PhysStatsError.lengthMismatch("corr")
        }
        var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 1)
        var grad = [Float](repeating: 0, count: 1)
        var detail = RmPhysstatsErrorDetail()
        let code = values.withUnsafeBufferPointer { values in
            stdDevs.withUnsafeBufferPointer { stdDevs in
                withOptionalPointer(correlation) { correlation in
                    rm_phys_stats_upper_limit_f32_propagate(n, values.baseAddress, stdDevs.baseAddress, correlation, &out, &grad, &detail)
                }
            }
        }
        try PhysStats.check(code, detail)
        return PropagationResultF32(outputs: out.map{ UncertainResultF32(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }, gradient: grad)
    }

    /// Call `rm_phys_stats_lower_limit_u`.
    public static func lowerLimit(n: UInt32, cl: Measured) throws -> UncertainResult {
        var out = [rm_measured_out](repeating: rm_measured_out(), count: 1)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_phys_stats_lower_limit_u(n, rm_measured(value: cl.value, std_dev: cl.stdDev), &out, &detail)
        try PhysStats.check(code, detail)
        return out.map{ UncertainResult(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }[0]
    }

    /// Call `rm_phys_stats_lower_limit_propagate`.
    public static func lowerLimitPropagate(n: UInt32, values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagationResult {
        guard values.count == 1 else {
            throw PhysStatsError.lengthMismatch("value")
        }
        guard stdDevs.count == 1 else {
            throw PhysStatsError.lengthMismatch("std_dev")
        }
        guard correlation == nil || correlation?.count == 1 else {
            throw PhysStatsError.lengthMismatch("corr")
        }
        var out = [rm_measured_out](repeating: rm_measured_out(), count: 1)
        var grad = [Double](repeating: 0, count: 1)
        var detail = RmPhysstatsErrorDetail()
        let code = values.withUnsafeBufferPointer { values in
            stdDevs.withUnsafeBufferPointer { stdDevs in
                withOptionalPointer(correlation) { correlation in
                    rm_phys_stats_lower_limit_propagate(n, values.baseAddress, stdDevs.baseAddress, correlation, &out, &grad, &detail)
                }
            }
        }
        try PhysStats.check(code, detail)
        return PropagationResult(outputs: out.map{ UncertainResult(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }, gradient: grad)
    }

    /// Call `rm_phys_stats_lower_limit_f32_u`.
    public static func lowerLimit(n: UInt32, cl: MeasuredF32) throws -> UncertainResultF32 {
        var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 1)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_phys_stats_lower_limit_f32_u(n, rm_measured_f32(value: cl.value, std_dev: cl.stdDev), &out, &detail)
        try PhysStats.check(code, detail)
        return out.map{ UncertainResultF32(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }[0]
    }

    /// Call `rm_phys_stats_lower_limit_f32_propagate`.
    public static func lowerLimitPropagate(n: UInt32, values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationResultF32 {
        guard values.count == 1 else {
            throw PhysStatsError.lengthMismatch("value")
        }
        guard stdDevs.count == 1 else {
            throw PhysStatsError.lengthMismatch("std_dev")
        }
        guard correlation == nil || correlation?.count == 1 else {
            throw PhysStatsError.lengthMismatch("corr")
        }
        var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 1)
        var grad = [Float](repeating: 0, count: 1)
        var detail = RmPhysstatsErrorDetail()
        let code = values.withUnsafeBufferPointer { values in
            stdDevs.withUnsafeBufferPointer { stdDevs in
                withOptionalPointer(correlation) { correlation in
                    rm_phys_stats_lower_limit_f32_propagate(n, values.baseAddress, stdDevs.baseAddress, correlation, &out, &grad, &detail)
                }
            }
        }
        try PhysStats.check(code, detail)
        return PropagationResultF32(outputs: out.map{ UncertainResultF32(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }, gradient: grad)
    }

    /// Call `rm_phys_stats_p_value_from_q_u`.
    public static func pValueFromQ(q: Measured) throws -> [UncertainResult] {
        var out = [rm_measured_out](repeating: rm_measured_out(), count: 2)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_phys_stats_p_value_from_q_u(rm_measured(value: q.value, std_dev: q.stdDev), &out, &detail)
        try PhysStats.check(code, detail)
        return out.map{ UncertainResult(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }
    }

    /// Call `rm_phys_stats_p_value_from_q_propagate`.
    public static func pValueFromQPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagationResult {
        guard values.count == 1 else {
            throw PhysStatsError.lengthMismatch("value")
        }
        guard stdDevs.count == 1 else {
            throw PhysStatsError.lengthMismatch("std_dev")
        }
        guard correlation == nil || correlation?.count == 1 else {
            throw PhysStatsError.lengthMismatch("corr")
        }
        var out = [rm_measured_out](repeating: rm_measured_out(), count: 2)
        var grad = [Double](repeating: 0, count: 2)
        var detail = RmPhysstatsErrorDetail()
        let code = values.withUnsafeBufferPointer { values in
            stdDevs.withUnsafeBufferPointer { stdDevs in
                withOptionalPointer(correlation) { correlation in
                    rm_phys_stats_p_value_from_q_propagate(values.baseAddress, stdDevs.baseAddress, correlation, &out, &grad, &detail)
                }
            }
        }
        try PhysStats.check(code, detail)
        return PropagationResult(outputs: out.map{ UncertainResult(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }, gradient: grad)
    }

    /// Call `rm_phys_stats_p_value_from_q_f32_u`.
    public static func pValueFromQ(q: MeasuredF32) throws -> [UncertainResultF32] {
        var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 2)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_phys_stats_p_value_from_q_f32_u(rm_measured_f32(value: q.value, std_dev: q.stdDev), &out, &detail)
        try PhysStats.check(code, detail)
        return out.map{ UncertainResultF32(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }
    }

    /// Call `rm_phys_stats_p_value_from_q_f32_propagate`.
    public static func pValueFromQPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationResultF32 {
        guard values.count == 1 else {
            throw PhysStatsError.lengthMismatch("value")
        }
        guard stdDevs.count == 1 else {
            throw PhysStatsError.lengthMismatch("std_dev")
        }
        guard correlation == nil || correlation?.count == 1 else {
            throw PhysStatsError.lengthMismatch("corr")
        }
        var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 2)
        var grad = [Float](repeating: 0, count: 2)
        var detail = RmPhysstatsErrorDetail()
        let code = values.withUnsafeBufferPointer { values in
            stdDevs.withUnsafeBufferPointer { stdDevs in
                withOptionalPointer(correlation) { correlation in
                    rm_phys_stats_p_value_from_q_f32_propagate(values.baseAddress, stdDevs.baseAddress, correlation, &out, &grad, &detail)
                }
            }
        }
        try PhysStats.check(code, detail)
        return PropagationResultF32(outputs: out.map{ UncertainResultF32(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }, gradient: grad)
    }

    /// Call `rm_phys_stats_p_value_q_tilde_u`.
    public static func pValueQTilde(q: Measured, muOverSigma: Measured) throws -> [UncertainResult] {
        var out = [rm_measured_out](repeating: rm_measured_out(), count: 2)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_phys_stats_p_value_q_tilde_u(rm_measured(value: q.value, std_dev: q.stdDev), rm_measured(value: muOverSigma.value, std_dev: muOverSigma.stdDev), &out, &detail)
        try PhysStats.check(code, detail)
        return out.map{ UncertainResult(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }
    }

    /// Call `rm_phys_stats_p_value_q_tilde_propagate`.
    public static func pValueQTildePropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagationResult {
        guard values.count == 2 else {
            throw PhysStatsError.lengthMismatch("value")
        }
        guard stdDevs.count == 2 else {
            throw PhysStatsError.lengthMismatch("std_dev")
        }
        guard correlation == nil || correlation?.count == 4 else {
            throw PhysStatsError.lengthMismatch("corr")
        }
        var out = [rm_measured_out](repeating: rm_measured_out(), count: 2)
        var grad = [Double](repeating: 0, count: 4)
        var detail = RmPhysstatsErrorDetail()
        let code = values.withUnsafeBufferPointer { values in
            stdDevs.withUnsafeBufferPointer { stdDevs in
                withOptionalPointer(correlation) { correlation in
                    rm_phys_stats_p_value_q_tilde_propagate(values.baseAddress, stdDevs.baseAddress, correlation, &out, &grad, &detail)
                }
            }
        }
        try PhysStats.check(code, detail)
        return PropagationResult(outputs: out.map{ UncertainResult(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }, gradient: grad)
    }

    /// Call `rm_phys_stats_p_value_q_tilde_f32_u`.
    public static func pValueQTilde(q: MeasuredF32, muOverSigma: MeasuredF32) throws -> [UncertainResultF32] {
        var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 2)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_phys_stats_p_value_q_tilde_f32_u(rm_measured_f32(value: q.value, std_dev: q.stdDev), rm_measured_f32(value: muOverSigma.value, std_dev: muOverSigma.stdDev), &out, &detail)
        try PhysStats.check(code, detail)
        return out.map{ UncertainResultF32(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }
    }

    /// Call `rm_phys_stats_p_value_q_tilde_f32_propagate`.
    public static func pValueQTildePropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationResultF32 {
        guard values.count == 2 else {
            throw PhysStatsError.lengthMismatch("value")
        }
        guard stdDevs.count == 2 else {
            throw PhysStatsError.lengthMismatch("std_dev")
        }
        guard correlation == nil || correlation?.count == 4 else {
            throw PhysStatsError.lengthMismatch("corr")
        }
        var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 2)
        var grad = [Float](repeating: 0, count: 4)
        var detail = RmPhysstatsErrorDetail()
        let code = values.withUnsafeBufferPointer { values in
            stdDevs.withUnsafeBufferPointer { stdDevs in
                withOptionalPointer(correlation) { correlation in
                    rm_phys_stats_p_value_q_tilde_f32_propagate(values.baseAddress, stdDevs.baseAddress, correlation, &out, &grad, &detail)
                }
            }
        }
        try PhysStats.check(code, detail)
        return PropagationResultF32(outputs: out.map{ UncertainResultF32(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }, gradient: grad)
    }

    /// Call `rm_phys_stats_discovery_p_value_u`.
    public static func discoveryPValue(n: UInt32, b: Measured) throws -> [UncertainResult] {
        var out = [rm_measured_out](repeating: rm_measured_out(), count: 2)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_phys_stats_discovery_p_value_u(n, rm_measured(value: b.value, std_dev: b.stdDev), &out, &detail)
        try PhysStats.check(code, detail)
        return out.map{ UncertainResult(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }
    }

    /// Call `rm_phys_stats_discovery_p_value_propagate`.
    public static func discoveryPValuePropagate(n: UInt32, values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagationResult {
        guard values.count == 1 else {
            throw PhysStatsError.lengthMismatch("value")
        }
        guard stdDevs.count == 1 else {
            throw PhysStatsError.lengthMismatch("std_dev")
        }
        guard correlation == nil || correlation?.count == 1 else {
            throw PhysStatsError.lengthMismatch("corr")
        }
        var out = [rm_measured_out](repeating: rm_measured_out(), count: 2)
        var grad = [Double](repeating: 0, count: 2)
        var detail = RmPhysstatsErrorDetail()
        let code = values.withUnsafeBufferPointer { values in
            stdDevs.withUnsafeBufferPointer { stdDevs in
                withOptionalPointer(correlation) { correlation in
                    rm_phys_stats_discovery_p_value_propagate(n, values.baseAddress, stdDevs.baseAddress, correlation, &out, &grad, &detail)
                }
            }
        }
        try PhysStats.check(code, detail)
        return PropagationResult(outputs: out.map{ UncertainResult(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }, gradient: grad)
    }

    /// Call `rm_phys_stats_discovery_p_value_f32_u`.
    public static func discoveryPValue(n: UInt32, b: MeasuredF32) throws -> [UncertainResultF32] {
        var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 2)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_phys_stats_discovery_p_value_f32_u(n, rm_measured_f32(value: b.value, std_dev: b.stdDev), &out, &detail)
        try PhysStats.check(code, detail)
        return out.map{ UncertainResultF32(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }
    }

    /// Call `rm_phys_stats_discovery_p_value_f32_propagate`.
    public static func discoveryPValuePropagate(n: UInt32, values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationResultF32 {
        guard values.count == 1 else {
            throw PhysStatsError.lengthMismatch("value")
        }
        guard stdDevs.count == 1 else {
            throw PhysStatsError.lengthMismatch("std_dev")
        }
        guard correlation == nil || correlation?.count == 1 else {
            throw PhysStatsError.lengthMismatch("corr")
        }
        var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 2)
        var grad = [Float](repeating: 0, count: 2)
        var detail = RmPhysstatsErrorDetail()
        let code = values.withUnsafeBufferPointer { values in
            stdDevs.withUnsafeBufferPointer { stdDevs in
                withOptionalPointer(correlation) { correlation in
                    rm_phys_stats_discovery_p_value_f32_propagate(n, values.baseAddress, stdDevs.baseAddress, correlation, &out, &grad, &detail)
                }
            }
        }
        try PhysStats.check(code, detail)
        return PropagationResultF32(outputs: out.map{ UncertainResultF32(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }, gradient: grad)
    }

    /// Call `rm_phys_stats_fc_interval_u`.
    public static func fcInterval(n: UInt32, b: Measured, cl: Measured, step: Measured, muMax: Measured) throws -> [UncertainResult] {
        var out = [rm_measured_out](repeating: rm_measured_out(), count: 2)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_phys_stats_fc_interval_u(n, rm_measured(value: b.value, std_dev: b.stdDev), rm_measured(value: cl.value, std_dev: cl.stdDev), rm_measured(value: step.value, std_dev: step.stdDev), rm_measured(value: muMax.value, std_dev: muMax.stdDev), &out, &detail)
        try PhysStats.check(code, detail)
        return out.map{ UncertainResult(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }
    }

    /// Call `rm_phys_stats_fc_interval_propagate`.
    public static func fcIntervalPropagate(n: UInt32, values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagationResult {
        guard values.count == 4 else {
            throw PhysStatsError.lengthMismatch("value")
        }
        guard stdDevs.count == 4 else {
            throw PhysStatsError.lengthMismatch("std_dev")
        }
        guard correlation == nil || correlation?.count == 16 else {
            throw PhysStatsError.lengthMismatch("corr")
        }
        var out = [rm_measured_out](repeating: rm_measured_out(), count: 2)
        var grad = [Double](repeating: 0, count: 8)
        var detail = RmPhysstatsErrorDetail()
        let code = values.withUnsafeBufferPointer { values in
            stdDevs.withUnsafeBufferPointer { stdDevs in
                withOptionalPointer(correlation) { correlation in
                    rm_phys_stats_fc_interval_propagate(n, values.baseAddress, stdDevs.baseAddress, correlation, &out, &grad, &detail)
                }
            }
        }
        try PhysStats.check(code, detail)
        return PropagationResult(outputs: out.map{ UncertainResult(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }, gradient: grad)
    }

    /// Call `rm_phys_stats_fc_interval_f32_u`.
    public static func fcInterval(n: UInt32, b: MeasuredF32, cl: MeasuredF32, step: MeasuredF32, muMax: MeasuredF32) throws -> [UncertainResultF32] {
        var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 2)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_phys_stats_fc_interval_f32_u(n, rm_measured_f32(value: b.value, std_dev: b.stdDev), rm_measured_f32(value: cl.value, std_dev: cl.stdDev), rm_measured_f32(value: step.value, std_dev: step.stdDev), rm_measured_f32(value: muMax.value, std_dev: muMax.stdDev), &out, &detail)
        try PhysStats.check(code, detail)
        return out.map{ UncertainResultF32(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }
    }

    /// Call `rm_phys_stats_fc_interval_f32_propagate`.
    public static func fcIntervalPropagate(n: UInt32, values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationResultF32 {
        guard values.count == 4 else {
            throw PhysStatsError.lengthMismatch("value")
        }
        guard stdDevs.count == 4 else {
            throw PhysStatsError.lengthMismatch("std_dev")
        }
        guard correlation == nil || correlation?.count == 16 else {
            throw PhysStatsError.lengthMismatch("corr")
        }
        var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 2)
        var grad = [Float](repeating: 0, count: 8)
        var detail = RmPhysstatsErrorDetail()
        let code = values.withUnsafeBufferPointer { values in
            stdDevs.withUnsafeBufferPointer { stdDevs in
                withOptionalPointer(correlation) { correlation in
                    rm_phys_stats_fc_interval_f32_propagate(n, values.baseAddress, stdDevs.baseAddress, correlation, &out, &grad, &detail)
                }
            }
        }
        try PhysStats.check(code, detail)
        return PropagationResultF32(outputs: out.map{ UncertainResultF32(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }, gradient: grad)
    }

    /// Call `rm_phys_stats_central_interval_u`.
    public static func centralInterval(n: UInt32, cl: Measured) throws -> [UncertainResult] {
        var out = [rm_measured_out](repeating: rm_measured_out(), count: 2)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_phys_stats_central_interval_u(n, rm_measured(value: cl.value, std_dev: cl.stdDev), &out, &detail)
        try PhysStats.check(code, detail)
        return out.map{ UncertainResult(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }
    }

    /// Call `rm_phys_stats_central_interval_propagate`.
    public static func centralIntervalPropagate(n: UInt32, values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagationResult {
        guard values.count == 1 else {
            throw PhysStatsError.lengthMismatch("value")
        }
        guard stdDevs.count == 1 else {
            throw PhysStatsError.lengthMismatch("std_dev")
        }
        guard correlation == nil || correlation?.count == 1 else {
            throw PhysStatsError.lengthMismatch("corr")
        }
        var out = [rm_measured_out](repeating: rm_measured_out(), count: 2)
        var grad = [Double](repeating: 0, count: 2)
        var detail = RmPhysstatsErrorDetail()
        let code = values.withUnsafeBufferPointer { values in
            stdDevs.withUnsafeBufferPointer { stdDevs in
                withOptionalPointer(correlation) { correlation in
                    rm_phys_stats_central_interval_propagate(n, values.baseAddress, stdDevs.baseAddress, correlation, &out, &grad, &detail)
                }
            }
        }
        try PhysStats.check(code, detail)
        return PropagationResult(outputs: out.map{ UncertainResult(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }, gradient: grad)
    }

    /// Call `rm_phys_stats_central_interval_f32_u`.
    public static func centralInterval(n: UInt32, cl: MeasuredF32) throws -> [UncertainResultF32] {
        var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 2)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_phys_stats_central_interval_f32_u(n, rm_measured_f32(value: cl.value, std_dev: cl.stdDev), &out, &detail)
        try PhysStats.check(code, detail)
        return out.map{ UncertainResultF32(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }
    }

    /// Call `rm_phys_stats_central_interval_f32_propagate`.
    public static func centralIntervalPropagate(n: UInt32, values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationResultF32 {
        guard values.count == 1 else {
            throw PhysStatsError.lengthMismatch("value")
        }
        guard stdDevs.count == 1 else {
            throw PhysStatsError.lengthMismatch("std_dev")
        }
        guard correlation == nil || correlation?.count == 1 else {
            throw PhysStatsError.lengthMismatch("corr")
        }
        var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 2)
        var grad = [Float](repeating: 0, count: 2)
        var detail = RmPhysstatsErrorDetail()
        let code = values.withUnsafeBufferPointer { values in
            stdDevs.withUnsafeBufferPointer { stdDevs in
                withOptionalPointer(correlation) { correlation in
                    rm_phys_stats_central_interval_f32_propagate(n, values.baseAddress, stdDevs.baseAddress, correlation, &out, &grad, &detail)
                }
            }
        }
        try PhysStats.check(code, detail)
        return PropagationResultF32(outputs: out.map{ UncertainResultF32(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }, gradient: grad)
    }

    /// Call `rm_phys_stats_cls_values_u`.
    public static func clsValues(n: UInt32, s: Measured, b: Measured) throws -> [UncertainResult] {
        var out = [rm_measured_out](repeating: rm_measured_out(), count: 3)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_phys_stats_cls_values_u(n, rm_measured(value: s.value, std_dev: s.stdDev), rm_measured(value: b.value, std_dev: b.stdDev), &out, &detail)
        try PhysStats.check(code, detail)
        return out.map{ UncertainResult(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }
    }

    /// Call `rm_phys_stats_cls_values_propagate`.
    public static func clsValuesPropagate(n: UInt32, values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagationResult {
        guard values.count == 2 else {
            throw PhysStatsError.lengthMismatch("value")
        }
        guard stdDevs.count == 2 else {
            throw PhysStatsError.lengthMismatch("std_dev")
        }
        guard correlation == nil || correlation?.count == 4 else {
            throw PhysStatsError.lengthMismatch("corr")
        }
        var out = [rm_measured_out](repeating: rm_measured_out(), count: 3)
        var grad = [Double](repeating: 0, count: 6)
        var detail = RmPhysstatsErrorDetail()
        let code = values.withUnsafeBufferPointer { values in
            stdDevs.withUnsafeBufferPointer { stdDevs in
                withOptionalPointer(correlation) { correlation in
                    rm_phys_stats_cls_values_propagate(n, values.baseAddress, stdDevs.baseAddress, correlation, &out, &grad, &detail)
                }
            }
        }
        try PhysStats.check(code, detail)
        return PropagationResult(outputs: out.map{ UncertainResult(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }, gradient: grad)
    }

    /// Call `rm_phys_stats_cls_values_f32_u`.
    public static func clsValues(n: UInt32, s: MeasuredF32, b: MeasuredF32) throws -> [UncertainResultF32] {
        var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 3)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_phys_stats_cls_values_f32_u(n, rm_measured_f32(value: s.value, std_dev: s.stdDev), rm_measured_f32(value: b.value, std_dev: b.stdDev), &out, &detail)
        try PhysStats.check(code, detail)
        return out.map{ UncertainResultF32(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }
    }

    /// Call `rm_phys_stats_cls_values_f32_propagate`.
    public static func clsValuesPropagate(n: UInt32, values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationResultF32 {
        guard values.count == 2 else {
            throw PhysStatsError.lengthMismatch("value")
        }
        guard stdDevs.count == 2 else {
            throw PhysStatsError.lengthMismatch("std_dev")
        }
        guard correlation == nil || correlation?.count == 4 else {
            throw PhysStatsError.lengthMismatch("corr")
        }
        var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 3)
        var grad = [Float](repeating: 0, count: 6)
        var detail = RmPhysstatsErrorDetail()
        let code = values.withUnsafeBufferPointer { values in
            stdDevs.withUnsafeBufferPointer { stdDevs in
                withOptionalPointer(correlation) { correlation in
                    rm_phys_stats_cls_values_f32_propagate(n, values.baseAddress, stdDevs.baseAddress, correlation, &out, &grad, &detail)
                }
            }
        }
        try PhysStats.check(code, detail)
        return PropagationResultF32(outputs: out.map{ UncertainResultF32(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }, gradient: grad)
    }

    /// Call `rm_phys_stats_cls_expected_limits_u`.
    public static func clsExpectedLimits(b: Measured, cl: Measured) throws -> [UncertainResult] {
        var out = [rm_measured_out](repeating: rm_measured_out(), count: 5)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_phys_stats_cls_expected_limits_u(rm_measured(value: b.value, std_dev: b.stdDev), rm_measured(value: cl.value, std_dev: cl.stdDev), &out, &detail)
        try PhysStats.check(code, detail)
        return out.map{ UncertainResult(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }
    }

    /// Call `rm_phys_stats_cls_expected_limits_propagate`.
    public static func clsExpectedLimitsPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagationResult {
        guard values.count == 2 else {
            throw PhysStatsError.lengthMismatch("value")
        }
        guard stdDevs.count == 2 else {
            throw PhysStatsError.lengthMismatch("std_dev")
        }
        guard correlation == nil || correlation?.count == 4 else {
            throw PhysStatsError.lengthMismatch("corr")
        }
        var out = [rm_measured_out](repeating: rm_measured_out(), count: 5)
        var grad = [Double](repeating: 0, count: 10)
        var detail = RmPhysstatsErrorDetail()
        let code = values.withUnsafeBufferPointer { values in
            stdDevs.withUnsafeBufferPointer { stdDevs in
                withOptionalPointer(correlation) { correlation in
                    rm_phys_stats_cls_expected_limits_propagate(values.baseAddress, stdDevs.baseAddress, correlation, &out, &grad, &detail)
                }
            }
        }
        try PhysStats.check(code, detail)
        return PropagationResult(outputs: out.map{ UncertainResult(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }, gradient: grad)
    }

    /// Call `rm_phys_stats_cls_expected_limits_f32_u`.
    public static func clsExpectedLimits(b: MeasuredF32, cl: MeasuredF32) throws -> [UncertainResultF32] {
        var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 5)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_phys_stats_cls_expected_limits_f32_u(rm_measured_f32(value: b.value, std_dev: b.stdDev), rm_measured_f32(value: cl.value, std_dev: cl.stdDev), &out, &detail)
        try PhysStats.check(code, detail)
        return out.map{ UncertainResultF32(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }
    }

    /// Call `rm_phys_stats_cls_expected_limits_f32_propagate`.
    public static func clsExpectedLimitsPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationResultF32 {
        guard values.count == 2 else {
            throw PhysStatsError.lengthMismatch("value")
        }
        guard stdDevs.count == 2 else {
            throw PhysStatsError.lengthMismatch("std_dev")
        }
        guard correlation == nil || correlation?.count == 4 else {
            throw PhysStatsError.lengthMismatch("corr")
        }
        var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 5)
        var grad = [Float](repeating: 0, count: 10)
        var detail = RmPhysstatsErrorDetail()
        let code = values.withUnsafeBufferPointer { values in
            stdDevs.withUnsafeBufferPointer { stdDevs in
                withOptionalPointer(correlation) { correlation in
                    rm_phys_stats_cls_expected_limits_f32_propagate(values.baseAddress, stdDevs.baseAddress, correlation, &out, &grad, &detail)
                }
            }
        }
        try PhysStats.check(code, detail)
        return PropagationResultF32(outputs: out.map{ UncertainResultF32(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }, gradient: grad)
    }
}
