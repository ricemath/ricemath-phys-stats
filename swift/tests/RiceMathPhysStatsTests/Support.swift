import Foundation
import RiceMathPhysStats
import XCTest

/// The result of the measured form and of the propagate form of one reference row.
struct UncertainCase {
    let measured: [UncertainResult]
    let propagated: PropagationResult
    let output: Int
    let counts: Int
}

/// The root of the repository, found from the path of this file.
let repoRoot: URL = {
    var url = URL(fileURLWithPath: #filePath)
    for _ in 0..<4 { url.deleteLastPathComponent() }
    return url
}()

/// Read the lines of a text file of the repository; a missing file is an error.
func lines(of path: String) throws -> [String] {
    let text = try String(contentsOf: repoRoot.appendingPathComponent(path), encoding: .utf8)
    return text.split(separator: "\n", omittingEmptySubsequences: false).map(String.init)
}

/// Read the data rows of a tab separated file: no comment, no blank line.
func rows(of path: String) throws -> [[String]] {
    try lines(of: path).filter { !$0.isEmpty && !$0.hasPrefix("#") }
        .map { $0.split(separator: "\t", omittingEmptySubsequences: false).map(String.init) }
}

/// Read a number of a data file, with the words nan, inf and -inf.
func number(_ text: String) throws -> Double {
    switch text {
    case "nan": return Double.nan
    case "inf": return Double.infinity
    case "-inf": return -Double.infinity
    default:
        guard let value = Double(text) else { throw DataError.notANumber(text) }
        return value
    }
}

/// Read the numbers of a data cell that has a separator.
func numbers(_ text: String, _ separator: Character) throws -> [Double] {
    try text.split(separator: separator).map { try number(String($0)) }
}

enum DataError: Error {
    case notANumber(String)
    case wrongArity(String, Int)
}

func arity(_ name: String, _ got: Int) -> DataError { DataError.wrongArity(name, got) }

/// A number of a data file that is no count: the library would call it an invalid input.
struct NotACount: Error {
    let field: String
}

/// Turn a number of a data file into a count.
func count(_ value: Double, _ field: String) throws -> UInt32 {
    guard let result = UInt32(exactly: value) else { throw NotACount(field: field) }
    return result
}

/// Fail with a message when a call does not throw; return the error when it does.
func thrown<T>(_ what: String, _ call: () throws -> T) -> PhysStatsError? {
    do {
        _ = try call()
    } catch let error as PhysStatsError {
        return error
    } catch {
        XCTFail("\(what): unexpected error \(error)")
        return nil
    }
    XCTFail("\(what): no error")
    return nil
}
