// A sample that tries the corners of Swift.
import Foundation
import UIKit

/// A doc comment.
@available(iOS 15, *)
public struct Point<T: Numeric>: Equatable, CustomStringConvertible {
    var x: T
    let y: T = 0
    public var description: String { "(\(x), \(y))" }

    mutating func move(by dx: T) throws -> Self {
        x += dx
        guard x != 0 else { throw NSError(domain: "x", code: 1) }
        return self
    }
}

enum Shape { case circle(radius: Double), square(Double) }

protocol Drawable: AnyObject { func draw() }

final class View: UIView, Drawable {
    private lazy var label = UILabel()
    override init(frame: CGRect) { super.init(frame: frame) }
    required init?(coder: NSCoder) { nil }
    func draw() {
        let numbers = [1, 0x1F, 0o17, 0b101, 1_000, 1.5e-3]
        let text = """
            Multi-line \(numbers.count)
            """
        let raw = #"raw "string" \(not)"#
        for (i, n) in numbers.enumerated() where i % 2 == 0 { print(n, terminator: "") }
        if case .circle(let r) = Shape.circle(radius: 1) { _ = r }
        DispatchQueue.main.async { [weak self] in self?.setNeedsLayout() }
        let opt: String? = nil
        _ = opt ?? text + raw
    }
}
