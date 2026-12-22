// Prints the text lines of the table columns of a PDF page range, with their position. One line per row, tab separated:
// page, column (0 is the first), x, top, height, text. `top` is measured from the top of the page, in PDF points.
// Usage: swift tools/protools/pdf_lines.swift GUIDE.pdf FIRST LAST EDGE0 EDGE1 EDGE2 ... > lines.tsv
// The edges are x positions that cut the page into columns: column k holds the text between EDGEk and EDGEk+1.
// Pages count from 1 as in a PDF viewer (the guide's printed page number is 6 lower).
// PDFKit joins the cells of a one-line table row into one text line, so each column is read on its own.
import Foundation
import PDFKit

let args = CommandLine.arguments
guard args.count >= 6, let doc = PDFDocument(url: URL(fileURLWithPath: args[1])),
      let first = Int(args[2]), let last = Int(args[3]) else {
    FileHandle.standardError.write("usage: pdf_lines.swift GUIDE.pdf FIRST LAST EDGE0 EDGE1 [EDGE2 ...]\n".data(using: .utf8)!)
    exit(2)
}
let edges = args[4...].compactMap { Double($0) }
guard edges.count >= 2, first >= 1, last <= doc.pageCount, first <= last else { exit(2) }
for n in first...last {
    guard let page = doc.page(at: n - 1) else { continue }
    let box = page.bounds(for: .mediaBox)
    for k in 0..<(edges.count - 1) {
        let rect = CGRect(x: edges[k], y: box.minY, width: edges[k + 1] - edges[k], height: box.height)
        guard let sel = page.selection(for: rect) else { continue }
        for line in sel.selectionsByLine() {
            let b = line.bounds(for: page)
            let text = (line.string ?? "").replacingOccurrences(of: "\t", with: " ").replacingOccurrences(of: "\n", with: " ")
                .trimmingCharacters(in: .whitespaces)
            if text.isEmpty { continue }
            print(String(format: "%d\t%d\t%.1f\t%.1f\t%.1f\t%@", n, k, b.minX, Double(box.height - b.maxY), b.height, text))
        }
    }
}
