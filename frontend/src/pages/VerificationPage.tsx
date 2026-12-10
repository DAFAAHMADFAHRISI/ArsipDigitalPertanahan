import React, { useEffect, useState } from 'react';
import { Link } from 'react-router-dom';
import { CheckCircle2, Eye, FileText } from 'lucide-react';
import { classificationService } from '../services/api';
import type { ClassificationQueueItem, DocumentType } from '../types';
import { useToast } from '../hooks/useToast';
import { EmptyState, LoadingSpinner } from '../components/EmptyState';
import { formatDateTime, formatDocumentType } from '../utils/format';

export const VerificationPage: React.FC = () => {
  const { showToast } = useToast();
  const [queue, setQueue] = useState<ClassificationQueueItem[]>([]);
  const [selected, setSelected] = useState<ClassificationQueueItem | null>(null);
  const [correctedType, setCorrectedType] = useState<DocumentType>('SURAT_UKUR');
  const [notes, setNotes] = useState('');
  const [loading, setLoading] = useState(true);
  const [submitting, setSubmitting] = useState(false);

  const loadQueue = async () => {
    setLoading(true);
    try {
      const items = await classificationService.listPending();
      setQueue(items);
      if (items.length > 0) {
        setSelected(items[0]);
        setCorrectedType(items[0].predicted_type);
      } else {
        setSelected(null);
      }
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => {
    void loadQueue();
  }, []);

  const handleVerify = async (isApproved: boolean) => {
    if (!selected) return;
    setSubmitting(true);
    try {
      await classificationService.verify(selected.classification_id, {
        is_approved: isApproved,
        corrected_type: correctedType,
        notes: notes.trim() || undefined,
      });
      showToast('Hasil verifikasi klasifikasi berhasil disimpan.', 'success');
      setNotes('');
      await loadQueue();
    } catch {
      showToast('Gagal menyimpan verifikasi.', 'error');
    } finally {
      setSubmitting(false);
    }
  };

  if (loading) return <LoadingSpinner label="Memuat antrean verifikasi..." />;

  return (
    <div className="space-y-6">
      <div>
        <h2 className="text-2xl font-bold text-slate-900">Verifikasi Klasifikasi Dokumen</h2>
        <p className="text-sm text-slate-500 mt-1">
          Periksa dokumen dengan skor keyakinan rendah, tinjau hasil OCR, lalu terima atau koreksi
          jenis dokumen.
        </p>
      </div>

      {queue.length === 0 ? (
        <EmptyState
          title="Antrean Verifikasi Kosong"
          description="Seluruh dokumen telah terverifikasi atau lolos ambang batas klasifikasi otomatis."
        />
      ) : (
        <div className="grid grid-cols-1 lg:grid-cols-3 gap-6">
          {/* Daftar antrean */}
          <div className="bg-white rounded-xl border border-slate-200 p-4 shadow-sm space-y-2 max-h-[75vh] overflow-y-auto">
            <p className="text-xs font-semibold text-slate-500 uppercase px-2 pb-1">
              Antrean ({queue.length})
            </p>
            {queue.map((item) => (
              <button
                key={item.classification_id}
                type="button"
                onClick={() => {
                  setSelected(item);
                  setCorrectedType(item.predicted_type);
                }}
                className={`w-full text-left p-3 rounded-lg border transition-colors ${
                  selected?.classification_id === item.classification_id
                    ? 'border-brand-700 bg-brand-50'
                    : 'border-slate-200 hover:bg-slate-50'
                }`}
              >
                <div className="flex items-center justify-between">
                  <span className="text-sm font-semibold text-brand-900">
                    {item.document_code}
                  </span>
                  <span className="text-xs font-bold text-amber-700">
                    {(item.confidence_score * 100).toFixed(0)}%
                  </span>
                </div>
                <p className="text-xs text-slate-600 truncate mt-1">{item.original_file_name}</p>
                <p className="text-[11px] text-slate-400 mt-1">
                  Prediksi: {formatDocumentType(item.predicted_type)}
                </p>
              </button>
            ))}
          </div>

          {/* Detail pemeriksaan */}
          {selected && (
            <div className="lg:col-span-2 bg-white rounded-xl border border-slate-200 p-6 shadow-sm space-y-5">
              <div className="flex flex-wrap items-center justify-between gap-3 border-b border-slate-100 pb-4">
                <div>
                  <h3 className="text-lg font-bold text-slate-900">{selected.document_code}</h3>
                  <p className="text-xs text-slate-500">
                    Diunggah {formatDateTime(selected.created_at)} • Engine:{' '}
                    {selected.classifier_engine}
                  </p>
                </div>
                <Link
                  to={`/arsip/${selected.document_id}`}
                  className="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-lg text-xs font-semibold bg-slate-100 hover:bg-slate-200 text-slate-800"
                >
                  <Eye className="w-4 h-4" />
                  Buka Preview Dokumen
                </Link>
              </div>

              <div className="grid grid-cols-1 sm:grid-cols-2 gap-4">
                <div className="p-4 rounded-lg bg-slate-50 border border-slate-200">
                  <p className="text-xs font-semibold text-slate-500 uppercase">Hasil Prediksi</p>
                  <p className="text-base font-bold text-brand-900 mt-1">
                    {formatDocumentType(selected.predicted_type)}
                  </p>
                </div>
                <div className="p-4 rounded-lg bg-slate-50 border border-slate-200">
                  <p className="text-xs font-semibold text-slate-500 uppercase">Skor Keyakinan</p>
                  <p className="text-base font-bold text-amber-700 mt-1">
                    {(selected.confidence_score * 100).toFixed(2)}%
                  </p>
                </div>
              </div>

              <div>
                <label className="block text-xs font-semibold text-slate-600 uppercase mb-2 flex items-center gap-1.5">
                  <FileText className="w-4 h-4" />
                  Teks Hasil Pembacaan OCR (Tesseract)
                </label>
                <pre className="p-4 rounded-lg bg-slate-900 text-slate-100 text-xs max-h-48 overflow-y-auto whitespace-pre-wrap font-mono">
                  {selected.ocr_text?.trim()
                    ? selected.ocr_text
                    : '(Tidak ada teks OCR yang terbaca atau Tesseract belum terpasang di server)'}
                </pre>
              </div>

              <div className="grid grid-cols-1 sm:grid-cols-2 gap-4 pt-2 border-t border-slate-100">
                <div>
                  <label className="block text-xs font-semibold text-slate-700 mb-1">
                    Klasifikasi Final
                  </label>
                  <select
                    value={correctedType}
                    onChange={(e) => setCorrectedType(e.target.value as DocumentType)}
                    className="w-full px-3 py-2 border border-slate-300 rounded-lg text-sm bg-white"
                  >
                    <option value="SURAT_UKUR">Surat Ukur</option>
                    <option value="GAMBAR_UKUR">Gambar Ukur</option>
                    <option value="LAINNYA">Dokumen Lainnya</option>
                  </select>
                </div>
                <div>
                  <label className="block text-xs font-semibold text-slate-700 mb-1">
                    Catatan Verifikator
                  </label>
                  <input
                    type="text"
                    value={notes}
                    onChange={(e) => setNotes(e.target.value)}
                    placeholder="Alasan koreksi atau catatan..."
                    className="w-full px-3 py-2 border border-slate-300 rounded-lg text-sm"
                  />
                </div>
              </div>

              <div className="flex flex-wrap justify-end gap-3 pt-2">
                <button
                  type="button"
                  disabled={submitting}
                  onClick={() => handleVerify(correctedType === selected.predicted_type)}
                  className="inline-flex items-center gap-2 px-5 py-2.5 bg-brand-700 hover:bg-brand-800 text-white text-sm font-semibold rounded-lg disabled:opacity-50"
                >
                  <CheckCircle2 className="w-4 h-4" />
                  {correctedType === selected.predicted_type
                    ? 'Terima & Setujui Klasifikasi'
                    : 'Simpan Koreksi Klasifikasi'}
                </button>
              </div>
            </div>
          )}
        </div>
      )}
    </div>
  );
};
