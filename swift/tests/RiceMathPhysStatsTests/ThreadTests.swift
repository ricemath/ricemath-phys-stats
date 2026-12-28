import Dispatch
import Foundation
import RiceMathPhysStats
import XCTest

private final class Failures: @unchecked Sendable {
    private let lock = NSLock()
    private var items: [String] = []

    func add(_ text: String) {
        lock.lock()
        items.append(text)
        lock.unlock()
    }

    var all: [String] {
        lock.lock()
        defer { lock.unlock() }
        return items
    }
}

final class ThreadTests: XCTestCase {
    func testFourThreadsGiveTheSameBitsAndOwnErrors() throws {
        let wanted = try PhysStats.poissonPmf(n: 12, mu: 4.0).bitPattern
        let wantedFloat = try PhysStats.asimovDiscoveryZ(s: Float(10), b: Float(100)).bitPattern
        let failures = Failures()
        DispatchQueue.concurrentPerform(iterations: 4) { thread in
            for _ in 0..<100 {
                do {
                    if try PhysStats.poissonPmf(n: 12, mu: 4.0).bitPattern != wanted {
                        failures.add("thread \(thread): f64 bits")
                    }
                    if try PhysStats.asimovDiscoveryZ(s: Float(10), b: Float(100)).bitPattern != wantedFloat {
                        failures.add("thread \(thread): f32 bits")
                    }
                    _ = try PhysStats.zFromP(p: -1.0)
                    failures.add("thread \(thread): no error")
                } catch let error as PhysStatsError {
                    if error.detail.field != "p" { failures.add("thread \(thread): field") }
                } catch {
                    failures.add("thread \(thread): \(error)")
                }
            }
        }
        XCTAssertEqual(failures.all, [])
    }
}
