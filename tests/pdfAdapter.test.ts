// @vitest-environment jsdom
import { beforeEach, describe, expect, it, vi } from "vitest";

const mocks = vi.hoisted(() => ({ getDocument: vi.fn() }));
vi.mock("pdfjs-dist", () => ({ GlobalWorkerOptions: { workerSrc: "" }, getDocument: mocks.getDocument }));

import { extractPdf } from "../web/src/pdfAdapter";

function pdfFile(name = "story.pdf"): File {
  return {
    size: 4,
    type: "application/pdf",
    name,
    arrayBuffer: vi.fn().mockResolvedValue(new ArrayBuffer(4)),
  } as unknown as File;
}

describe("PDF.js adapter", () => {
  beforeEach(() => mocks.getDocument.mockReset());

  it("extracts bounded text locally through the Mozilla runtime", async () => {
    const paragraph = "A bounded locally extracted sentence with enough detail to form one accepted paragraph for the story current. ";
    const destroy = vi.fn().mockResolvedValue(undefined);
    mocks.getDocument.mockReturnValue({
      promise: Promise.resolve({
        numPages: 1,
        getPage: vi.fn().mockResolvedValue({
          getTextContent: vi.fn().mockResolvedValue({
            items: [
              { str: paragraph, hasEOL: true },
              { str: paragraph, hasEOL: true },
              { str: paragraph, hasEOL: true },
            ],
          }),
        }),
      }),
      destroy,
    });
    const text = await extractPdf(pdfFile());
    expect(text.split("\n\n")).toHaveLength(3);
    expect(destroy).toHaveBeenCalledOnce();
  });

  it("rejects wrong types before PDF.js sees bytes", async () => {
    await expect(extractPdf(new File(["plain"], "story.txt", { type: "text/plain" }))).rejects.toThrow("Choose a PDF");
    expect(mocks.getDocument).not.toHaveBeenCalled();
  });

  it("rejects oversized input before reading or invoking PDF.js", async () => {
    const arrayBuffer = vi.fn();
    const oversized = {
      size: 4 * 1024 * 1024 + 1,
      type: "application/pdf",
      name: "large.pdf",
      arrayBuffer,
    } as unknown as File;
    await expect(extractPdf(oversized)).rejects.toThrow("4 MiB");
    expect(arrayBuffer).not.toHaveBeenCalled();
    expect(mocks.getDocument).not.toHaveBeenCalled();
  });

  it("rejects over-limit page counts and textless documents", async () => {
    const destroy = vi.fn().mockResolvedValue(undefined);
    mocks.getDocument.mockReturnValueOnce({
      promise: Promise.resolve({ numPages: 25 }),
      destroy,
    });
    await expect(extractPdf(pdfFile("pages.pdf"))).rejects.toThrow("limit is 24");
    expect(destroy).toHaveBeenCalledOnce();

    const destroyTextless = vi.fn().mockResolvedValue(undefined);
    mocks.getDocument.mockReturnValueOnce({
      promise: Promise.resolve({
        numPages: 1,
        getPage: vi.fn().mockResolvedValue({
          getTextContent: vi.fn().mockResolvedValue({ items: [] }),
        }),
      }),
      destroy: destroyTextless,
    });
    await expect(extractPdf(pdfFile("textless.pdf"))).rejects.toThrow("no extractable text");
    expect(destroyTextless).toHaveBeenCalledOnce();
  });

  it("propagates malformed PDF rejection and destroys the loading task", async () => {
    const destroy = vi.fn().mockResolvedValue(undefined);
    mocks.getDocument.mockReturnValue({ promise: Promise.reject(new Error("Invalid PDF structure")), destroy });
    await expect(extractPdf(pdfFile("bad.pdf"))).rejects.toThrow("Invalid PDF structure");
    expect(destroy).toHaveBeenCalledOnce();
  });
});
