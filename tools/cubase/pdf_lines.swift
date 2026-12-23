// Prints the two columns of the "Default Key Commands" tables of Cubase's Operation Manual, with positions.
// One line per text line, tab separated: page, column (0 function, 1 key command), x, top (from the page top), text.
// Usage: swift tools/cubase/pdf_lines.swift MANUAL.pdf FIRST LAST > lines.tsv     (PDF pages, from 1)
// Uses PDFKit (part of macOS). PDFKit joins the two cells of a row, so each column is read on its own.
import Foundation
import PDFKit

let args = CommandLine.arguments
guard args.count == 4, let doc = PDFDocument(url: URL(fileURLWithPath: args[1])),
      let first = Int(args[2]), let last = Int(args[3]), first >= 1, last <= doc.pageCount, first <= last else {
    FileHandle.standardError.write("usage: pdf_lines.swift MANUAL.pdf FIRST LAST\n".data(using: .utf8)!)
    exit(2)
}
let split = 314.0 // the key column starts at x = 318 in every table

for n in first...last {
    guard let page = doc.page(at: n - 1) else { continue }
    let box = page.bounds(for: .mediaBox)
    for (col, x0, x1) in [(0, 40.0, split), (1, split, Double(box.width))] {
        guard let sel = page.selection(for: CGRect(x: x0, y: 0, width: x1 - x0, height: box.height)) else { continue }
        for line in sel.selectionsByLine() {
            let b = line.bounds(for: page)
            let text = (line.string ?? "").components(separatedBy: .whitespacesAndNewlines).filter { !$0.isEmpty }.joined(separator: " ")
            if text.isEmpty { continue }
            print(String(format: "%d\t%d\t%.1f\t%.1f\t%@", n, col, b.minX, Double(box.height - b.maxY), text))
        }
    }
}
