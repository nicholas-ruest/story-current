import * as pdfjs from "pdfjs-dist";
import type { TextItem } from "pdfjs-dist/types/src/display/api";

const MAX_PDF_BYTES = 4 * 1024 * 1024;
const MAX_PAGES = 24;

pdfjs.GlobalWorkerOptions.workerSrc = new URL(
  "pdfjs-dist/build/pdf.worker.min.mjs",
  import.meta.url,
).toString();

function isTextItem(item: unknown): item is TextItem {
  return typeof item === "object" && item !== null && "str" in item && "hasEOL" in item;
}

export async function extractPdf(file: File): Promise<string> {
  if (file.size > MAX_PDF_BYTES) throw new Error("PDF exceeds the 4 MiB local extraction limit.");
  if (file.type !== "application/pdf" && !file.name.toLowerCase().endsWith(".pdf")) {
    throw new Error("Choose a PDF document.");
  }
  const bytes = new Uint8Array(await file.arrayBuffer());
  const loading = pdfjs.getDocument({ data: bytes });
  try {
    const document = await loading.promise;
    if (document.numPages > MAX_PAGES) throw new Error(`PDF has ${document.numPages} pages; the limit is ${MAX_PAGES}.`);
    const pages: string[] = [];
    for (let pageNumber = 1; pageNumber <= document.numPages; pageNumber += 1) {
      const page = await document.getPage(pageNumber);
      const content = await page.getTextContent();
      let current = "";
      const paragraphs: string[] = [];
      for (const raw of content.items) {
        if (!isTextItem(raw)) continue;
        current += `${raw.str} `;
        if (raw.hasEOL && current.trim().length >= 80) {
          paragraphs.push(current.trim());
          current = "";
        }
      }
      if (current.trim().length > 0) paragraphs.push(current.trim());
      if (paragraphs.length > 0) pages.push(paragraphs.join("\n\n"));
    }
    const text = pages.join("\n\n").trim();
    if (text.length === 0) throw new Error("The PDF contained no extractable text.");
    return text;
  } finally {
    await loading.destroy();
  }
}

