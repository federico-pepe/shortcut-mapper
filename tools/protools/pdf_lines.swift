// Prints the text lines of the tables of a PDF page range, one column at a time, with their position.
// One line per row, tab separated: page, table, column (0 Action, 1 Mac, 2 Windows), x, top, height, text.
// `table` is the top of the table's header line and `top` is measured from the top of the page, in PDF points.
// Usage: swift tools/protools/pdf_lines.swift GUIDE.pdf FIRST LAST > lines.tsv
//        swift tools/protools/pdf_lines.swift GUIDE.pdf FIRST LAST WIDE > headings.tsv   (the page as one column)
// Pages count from 1 as in a PDF viewer (the guide's printed page number is 6 lower).
// The guide's tables do not share column positions, so each table's columns come from its own header line
// ("Action", "Mac", "Windows"). PDFKit joins the cells of a one-line row, so each column is read on its own.
import Foundation
import PDFKit

let args = CommandLine.arguments
guard args.count >= 4, let doc = PDFDocument(url: URL(fileURLWithPath: args[1])),
      let first = Int(args[2]), let last = Int(args[3]), first >= 1, last <= doc.pageCount, first <= last else {
    FileHandle.standardError.write("usage: pdf_lines.swift GUIDE.pdf FIRST LAST [WIDE]\n".data(using: .utf8)!)
    exit(2)
}
let wide = args.count > 4 && args[4] == "WIDE"

func words(_ w: String) -> [(page: Int, x: Double, top: Double, right: Double)] {
    var out: [(Int, Double, Double, Double)] = []
    for sel in doc.findString(w, withOptions: []) {
        guard let page = sel.pages.first else { continue }
        let n = doc.index(for: page) + 1
        let b = sel.bounds(for: page)
        let h = page.bounds(for: .mediaBox).height
        out.append((n, Double(b.minX), Double(h - b.maxY), Double(b.maxX)))
    }
    return out
}

func emit(_ page: PDFPage, _ n: Int, table: Double, col: Int, x0: Double, x1: Double, top: Double = 0, bottom: Double = 10000) {
    let box = page.bounds(for: .mediaBox)
    let lo = max(0, top - 2), hi = min(Double(box.height), bottom - 2)
    let rect = CGRect(x: x0, y: box.height - hi, width: x1 - x0, height: hi - lo)
    guard let sel = page.selection(for: rect) else { return }
    for line in sel.selectionsByLine() {
        let b = line.bounds(for: page)
        let text = (line.string ?? "").replacingOccurrences(of: "\t", with: " ").replacingOccurrences(of: "\n", with: " ")
            .trimmingCharacters(in: .whitespaces)
        if text.isEmpty { continue }
        print(String(format: "%d\t%.1f\t%d\t%.1f\t%.1f\t%.1f\t%@", n, table, col, b.minX, Double(box.height - b.maxY), b.height, text))
    }
}

if wide {
    for n in first...last {
        if let page = doc.page(at: n - 1) { emit(page, n, table: 0, col: 0, x0: 30, x1: 580) }
    }
    exit(0)
}

let actions = words("Action"), macs = words("Mac"), wins = words("Windows")
for n in first...last {
    guard let page = doc.page(at: n - 1) else { continue }
    // A header line has Action, Mac and Windows on one line, in that order.
    var headers: [(top: Double, a: Double, m: Double, w: Double)] = []
    for a in actions where a.page == n {
        guard let m = macs.first(where: { $0.page == n && abs($0.top - a.top) < 3 && $0.x > a.x }),
              let w = wins.first(where: { $0.page == n && abs($0.top - a.top) < 3 && $0.x > m.x }) else { continue }
        headers.append((a.top, a.x, m.x, w.x))
    }
    headers.sort { $0.top < $1.top }
    for (i, h) in headers.enumerated() {
        // A table runs from its header to the next header on the page, or to the bottom of the page.
        let end = i + 1 < headers.count ? headers[i + 1].top : 10000
        emit(page, n, table: h.top, col: 0, x0: h.a - 6, x1: h.m - 10, top: h.top, bottom: end)
        emit(page, n, table: h.top, col: 1, x0: h.m - 10, x1: h.w - 10, top: h.top, bottom: end)
        emit(page, n, table: h.top, col: 2, x0: h.w - 10, x1: 580, top: h.top, bottom: end)
    }
}
