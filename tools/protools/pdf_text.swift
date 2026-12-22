// Prints the text of a PDF, one page per block, with a "=== page N ===" line before each page.
// Usage: swift tools/protools/pdf_text.swift GUIDE.pdf > guide.txt
// Uses PDFKit, which is part of macOS, so nothing needs installing.
import Foundation
import PDFKit

guard CommandLine.arguments.count == 2, let doc = PDFDocument(url: URL(fileURLWithPath: CommandLine.arguments[1])) else {
    FileHandle.standardError.write("usage: pdf_text.swift GUIDE.pdf\n".data(using: .utf8)!)
    exit(2)
}
for i in 0..<doc.pageCount {
    print("=== page \(i + 1) ===")
    print(doc.page(at: i)?.string ?? "")
}
