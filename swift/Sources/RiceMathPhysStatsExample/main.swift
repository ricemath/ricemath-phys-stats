import RiceMathPhysStats

func show(_ text: String, _ value: Double, digits: Int = 4) -> String {
    let scaled = (value * 10_000).rounded() / 10_000
    return "\(text) = \(scaled)"
}

do {
    print("Normal upper tail at zero = \(try PhysStats.normalSf(z: 0.0))")
    let result = try PhysStats.discoveryPValue(n: 10, b: 3.2)
    print(show("p", result.p), show("Z", result.z))
    let wilson = try PhysStats.fractionIntervalWilson(k: 3, n: 10, cl: 0.9)
    print("Wilson interval = \(wilson.lower) to \(wilson.upper)")
    let cash = try PhysStats.cash(counts: [3, 0, 12, 5], model: [2.5, 1.25, 9.0, 6.5])
    print("Cash = \(cash)")
    let tail = try PhysStats.normalSf(z: Measured(value: 0.5, stdDev: 0.1))
    print("Tail with deviation = \(tail.value) +/- \(tail.stdDev), note: \(tail.note ?? "none")")
    _ = try PhysStats.zFromP(p: -1.0)
} catch let error as PhysStatsError {
    print("\(error.kind): \(error.detail.field)")
}
