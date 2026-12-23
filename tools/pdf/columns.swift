// Prints the text lines of some columns of a PDF, with positions, for the make_source.py tools.
// One line per text line, tab separated: page, column (from 0), x, top (from the page top), text.
// Usage: swift tools/pdf/columns.swift FILE.pdf PAGES X0,X1,...,XN > lines.tsv
//   PAGES: 2 or 5-9 (from 1). X0..XN: the borders of the columns in points; column 0 is X0 to X1.
// Uses PDFKit (part of macOS). PDFKit joins the cells of a table row, so each column is read on its own.
import Foundation
import PDFKit

func fail(_ text: String) -> Never {
    FileHandle.standardError.write((text + "\n").data(using: .utf8)!)
    exit(2)
}
let args = CommandLine.arguments
guard args.count == 4, let doc = PDFDocument(url: URL(fileURLWithPath: args[1])) else { fail("usage: columns.swift FILE.pdf PAGES X0,X1,...") }
let range = args[2].split(separator: "-").compactMap { Int($0) }
let xs = args[3].split(separator: ",").compactMap { Double($0) }
guard let first = range.first, let last = range.last, first >= 1, first <= last, last <= doc.pageCount else { fail("bad pages") }
guard xs.count >= 2, xs == xs.sorted() else { fail("bad column borders") }

for n in first...last {
    guard let page = doc.page(at: n - 1) else { continue }
    let box = page.bounds(for: .mediaBox)
    for col in 0..<(xs.count - 1) {
        let cell = CGRect(x: xs[col], y: 0, width: xs[col + 1] - xs[col], height: box.height)
        guard let sel = page.selection(for: cell) else { continue }
        for line in sel.selectionsByLine() {
            let b = line.bounds(for: page)
            let text = (line.string ?? "").components(separatedBy: .whitespacesAndNewlines).filter { !$0.isEmpty }.joined(separator: " ")
            if text.isEmpty { continue }
            print(String(format: "%d\t%d\t%.1f\t%.1f\t%@", n, col, b.minX, Double(box.height - b.maxY), text))
        }
    }
}
