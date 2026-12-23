// Prints the text of a PDF, one page per line: page number, tab, text.
// Usage: swift tools/pdf/pages.swift FILE.pdf > pages.tsv
import PDFKit

guard CommandLine.arguments.count == 2, let doc = PDFDocument(url: URL(fileURLWithPath: CommandLine.arguments[1])) else {
    print("usage: pages.swift FILE.pdf")
    exit(1)
}
for i in 0..<doc.pageCount {
    let text = (doc.page(at: i)?.string ?? "").split(whereSeparator: \.isWhitespace).joined(separator: " ")
    print("\(i + 1)\t\(text)")
}
