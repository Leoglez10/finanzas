// Prints the window number of the first on-screen window of the process with id argv[1], so two checkouts can be captured at once.
import CoreGraphics
import Foundation
let owner = Int(CommandLine.arguments[1])
let list = CGWindowListCopyWindowInfo([.optionOnScreenOnly], kCGNullWindowID) as? [[String: Any]] ?? []
for w in list {
    let pid = w[kCGWindowOwnerPID as String] as? Int
    let layer = w[kCGWindowLayer as String] as? Int ?? 1
    if pid == owner && layer == 0, let id = w[kCGWindowNumber as String] as? Int { print(id); exit(0) }
}
exit(1)
