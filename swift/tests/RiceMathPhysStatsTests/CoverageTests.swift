import Foundation
import XCTest

/// Each C function of the headers has a Swift call or a line with a reason in the list.
final class CoverageTests: XCTestCase {
    private func headerNames() throws -> [String] {
        let pattern = try NSRegularExpression(
            pattern: #"^(?:int32_t|const char \*)\s*(rm_\w+)\("#, options: [.anchorsMatchLines])
        var names: [String] = []
        for header in ["ricemath_physstats.h", "ricemath_phys_stats_uncertain.h"] {
            let text = try lines(of: "capi/include/" + header).joined(separator: "\n")
            let range = NSRange(text.startIndex..., in: text)
            for match in pattern.matches(in: text, range: range) {
                if let r = Range(match.range(at: 1), in: text) { names.append(String(text[r])) }
            }
        }
        return names
    }

    private func wrapperText() throws -> String {
        let folder = repoRoot.appendingPathComponent("swift/Sources/RiceMathPhysStats")
        let files = try FileManager.default.contentsOfDirectory(atPath: folder.path)
        return try files.filter { $0.hasSuffix(".swift") }.sorted()
            .map { try String(contentsOf: folder.appendingPathComponent($0), encoding: .utf8) }
            .joined(separator: "\n")
    }

    private func listed() throws -> [String: String] {
        var result: [String: String] = [:]
        for line in try lines(of: "swift/not-in-this-package.tsv") where !line.isEmpty {
            let cells = line.split(separator: "\t", omittingEmptySubsequences: false)
            XCTAssertEqual(cells.count, 2, "a line of not-in-this-package.tsv needs a tab: \(line)")
            if cells.count == 2 {
                XCTAssertFalse(cells[1].isEmpty, "a reason is needed for \(cells[0])")
                result[String(cells[0])] = String(cells[1])
            }
        }
        return result
    }

    func testEachHeaderFunctionHasACallOrAReason() throws {
        let names = try headerNames()
        XCTAssertFalse(names.isEmpty, "no function name was found in the C headers")
        let text = try wrapperText()
        let reasons = try listed()
        var missing: [String] = []
        for name in names where !text.contains(name + "(") && reasons[name] == nil {
            missing.append(name)
        }
        XCTAssertEqual(missing, [], "functions with no Swift call and no reason: \(missing)")
        for name in reasons.keys {
            XCTAssertTrue(names.contains(name), "not-in-this-package.tsv names an unknown function \(name)")
        }
        print("Swift coverage: \(names.count) C functions read from the headers, \(reasons.count) with a reason")
    }
}
