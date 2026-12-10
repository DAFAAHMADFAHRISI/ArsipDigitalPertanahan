import React, { useEffect, useRef, useState } from 'react';
import * as pdfjsLib from 'pdfjs-dist';
import pdfjsWorker from 'pdfjs-dist/build/pdf.worker.min.mjs?url';
import { ChevronLeft, ChevronRight, ZoomIn, ZoomOut } from 'lucide-react';

pdfjsLib.GlobalWorkerOptions.workerSrc = pdfjsWorker;

interface PdfViewerProps {
  blob: Blob;
  mimeType?: string;
}

export const PdfViewer: React.FC<PdfViewerProps> = ({ blob, mimeType }) => {
  const canvasRef = useRef<HTMLCanvasElement | null>(null);
  const [pdfDoc, setPdfDoc] = useState<pdfjsLib.PDFDocumentProxy | null>(null);
  const [pageNumber, setPageNumber] = useState(1);
  const [numPages, setNumPages] = useState(1);
  const [scale, setScale] = useState(1.2);
  const [thumbnails, setThumbnails] = useState<string[]>([]);
  const [imageUrl, setImageUrl] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  const isPdf = mimeType === 'application/pdf' || blob.type === 'application/pdf';

  useEffect(() => {
    setError(null);
    if (!isPdf) {
      const url = URL.createObjectURL(blob);
      setImageUrl(url);
      return () => URL.revokeObjectURL(url);
    }

    let cancelled = false;
    const loadPdf = async () => {
      try {
        const buffer = await blob.arrayBuffer();
        const doc = await pdfjsLib.getDocument({ data: buffer }).promise;
        if (cancelled) return;
        setPdfDoc(doc);
        setNumPages(doc.numPages);
        setPageNumber(1);

        // Render thumbnails untuk navigasi cepat (maks 12 halaman)
        const thumbs: string[] = [];
        const maxThumbs = Math.min(doc.numPages, 12);
        for (let i = 1; i <= maxThumbs; i++) {
          const page = await doc.getPage(i);
          const viewport = page.getViewport({ scale: 0.22 });
          const offCanvas = document.createElement('canvas');
          offCanvas.width = viewport.width;
          offCanvas.height = viewport.height;
          const ctx = offCanvas.getContext('2d');
          if (ctx) {
            await page.render({ canvasContext: ctx, viewport }).promise;
            thumbs.push(offCanvas.toDataURL());
          }
        }
        if (!cancelled) setThumbnails(thumbs);
      } catch {
        if (!cancelled) setError('Gagal merender dokumen PDF.');
      }
    };

    void loadPdf();
    return () => {
      cancelled = true;
    };
  }, [blob, isPdf]);

  useEffect(() => {
    if (!pdfDoc || !canvasRef.current) return;
    let cancelled = false;

    const renderPage = async () => {
      const page = await pdfDoc.getPage(pageNumber);
      if (cancelled || !canvasRef.current) return;
      const viewport = page.getViewport({ scale });
      const canvas = canvasRef.current;
      const ctx = canvas.getContext('2d');
      if (!ctx) return;

      canvas.height = viewport.height;
      canvas.width = viewport.width;
      await page.render({ canvasContext: ctx, viewport }).promise;
    };

    void renderPage();
    return () => {
      cancelled = true;
    };
  }, [pdfDoc, pageNumber, scale]);

  if (error) {
    return (
      <div className="p-8 text-center text-rose-600 bg-rose-50 rounded-xl border border-rose-200">
        {error}
      </div>
    );
  }

  if (!isPdf && imageUrl) {
    return (
      <div className="flex flex-col bg-slate-100 rounded-xl border border-slate-200 overflow-hidden">
        <div className="flex items-center justify-between px-4 py-2.5 bg-white border-b border-slate-200">
          <span className="text-xs font-medium text-slate-600">Preview Gambar</span>
          <div className="flex items-center gap-2">
            <button
              type="button"
              onClick={() => setScale((s) => Math.max(0.5, s - 0.2))}
              className="p-1.5 rounded hover:bg-slate-100 text-slate-700"
              title="Zoom Out"
            >
              <ZoomOut className="w-4 h-4" />
            </button>
            <span className="text-xs font-semibold text-slate-700 w-12 text-center">
              {Math.round(scale * 100)}%
            </span>
            <button
              type="button"
              onClick={() => setScale((s) => Math.min(2.5, s + 0.2))}
              className="p-1.5 rounded hover:bg-slate-100 text-slate-700"
              title="Zoom In"
            >
              <ZoomIn className="w-4 h-4" />
            </button>
          </div>
        </div>
        <div className="p-6 overflow-auto max-h-[70vh] flex justify-center">
          <img
            src={imageUrl}
            alt="Preview Dokumen"
            style={{ transform: `scale(${scale})`, transformOrigin: 'top center' }}
            className="max-w-full rounded shadow transition-transform"
          />
        </div>
      </div>
    );
  }

  return (
    <div className="flex flex-col bg-slate-100 rounded-xl border border-slate-200 overflow-hidden">
      <div className="flex flex-wrap items-center justify-between gap-3 px-4 py-2.5 bg-white border-b border-slate-200">
        <div className="flex items-center gap-2">
          <button
            type="button"
            disabled={pageNumber <= 1}
            onClick={() => setPageNumber((p) => Math.max(1, p - 1))}
            className="p-1.5 rounded border border-slate-200 hover:bg-slate-100 disabled:opacity-40"
          >
            <ChevronLeft className="w-4 h-4" />
          </button>
          <span className="text-xs font-medium text-slate-700">
            Halaman {pageNumber} dari {numPages}
          </span>
          <button
            type="button"
            disabled={pageNumber >= numPages}
            onClick={() => setPageNumber((p) => Math.min(numPages, p + 1))}
            className="p-1.5 rounded border border-slate-200 hover:bg-slate-100 disabled:opacity-40"
          >
            <ChevronRight className="w-4 h-4" />
          </button>
        </div>

        <div className="flex items-center gap-2">
          <button
            type="button"
            onClick={() => setScale((s) => Math.max(0.6, +(s - 0.2).toFixed(1)))}
            className="p-1.5 rounded border border-slate-200 hover:bg-slate-100 text-slate-700"
            title="Zoom Out"
          >
            <ZoomOut className="w-4 h-4" />
          </button>
          <span className="text-xs font-semibold text-slate-700 w-12 text-center">
            {Math.round(scale * 100)}%
          </span>
          <button
            type="button"
            onClick={() => setScale((s) => Math.min(2.6, +(s + 0.2).toFixed(1)))}
            className="p-1.5 rounded border border-slate-200 hover:bg-slate-100 text-slate-700"
            title="Zoom In"
          >
            <ZoomIn className="w-4 h-4" />
          </button>
        </div>
      </div>

      <div className="flex flex-1 min-h-[520px] max-h-[75vh]">
        {thumbnails.length > 0 && (
          <div className="hidden md:flex flex-col gap-2 w-28 p-2.5 bg-slate-200/70 border-r border-slate-200 overflow-y-auto">
            {thumbnails.map((src, idx) => (
              <button
                key={idx}
                type="button"
                onClick={() => setPageNumber(idx + 1)}
                className={`p-1 rounded border-2 transition-all ${
                  pageNumber === idx + 1
                    ? 'border-brand-700 bg-white shadow'
                    : 'border-transparent hover:border-slate-400'
                }`}
              >
                <img src={src} alt={`Hal ${idx + 1}`} className="w-full rounded-sm" />
                <span className="block text-[10px] font-medium text-slate-700 mt-1">
                  Hal {idx + 1}
                </span>
              </button>
            ))}
          </div>
        )}

        <div className="flex-1 overflow-auto p-6 flex justify-center items-start">
          <canvas ref={canvasRef} className="shadow-lg bg-white rounded" />
        </div>
      </div>
    </div>
  );
};
