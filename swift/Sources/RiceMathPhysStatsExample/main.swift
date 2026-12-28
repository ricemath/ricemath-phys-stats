import Foundation
import RiceMathPhysStats

do {
    print("Normal upper tail at zero = \(try PhysStats.normalSf(z: 0.0))")
    let result = try PhysStats.discoveryPValue(n: 10, b: 3.2)
    print(String(format: "p = %.6e", result.p))
    print(String(format: "Z = %.4f", result.z))
    let wilson = try PhysStats.fractionIntervalWilson(k: 3, n: 10, cl: 0.9)
    print(String(format: "Wilson interval = %.4f to %.4f", wilson.lower, wilson.upper))
    let cash = try PhysStats.cash(counts: [3, 0, 12, 5], model: [2.5, 1.25, 9.0, 6.5])
    print(String(format: "Cash = %.4f", cash))
    let tail = try PhysStats.normalSf(z: Measured(value: 0.5, stdDev: 0.1))
    print(String(format: "Tail with deviation = %.4f +/- %.4f", tail.value, tail.stdDev))
    _ = try PhysStats.zFromP(p: -1.0)
} catch let error as PhysStatsError {
    print("\(error.kind): \(error.detail.field)")
}
