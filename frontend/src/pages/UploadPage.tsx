import React, { useState } from 'react';
import { Link } from 'react-router-dom';
import { FileUp, CheckCircle2, Trash2, AlertCircle } from 'lucide-react';
import { documentService } from '../services/api';
import { useToast } from '../hooks/useToast';
import type { DocumentMetadataInput, UploadDocumentResult } from '../types';
import { formatBytes, formatDocumentType } from '../utils/format';

export const UploadPage: React.FC = () => {
  const { showToast } = useToast();
  const [files, setFiles] = useState<File[]>([]);
  const [metadata, setMetadata] = useState<DocumentMetadataInput>({
    jenis_hak: 'HM',
  });
  const [uploading, setUploading] = useState(false);
  const [results, setResults] = useState<UploadDocumentResult[]>([]);

  const handleFileSelect = (e: React.ChangeEvent<HTMLInputElement>) => {
    const selected = Array.from(e.target.files || []);
    const valid = selected.filter((f) => {
      const okType = ['application/pdf', 'image/jpeg', 'image/jpg', 'image/png'].includes(f.type);
      const okSize = f.size <= 25 * 1024 * 1024;
      if (!okType) showToast(`Format file ${f.name} tidak didukung`, 'error');
      if (!okSize) showToast(`Ukuran file ${f.name} melebihi 25 MB`, 'error');
      return okType && okSize;
    });
    setFiles((prev) => [...prev, ...valid]);
  };

  const removeFile = (index: number) => {
    setFiles((prev) => prev.filter((_, i) => i !== index));
  };

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    if (files.length === 0) {
      showToast('Pilih minimal satu file dokumen terlebih dahulu.', 'error');
      return;
    }

    setUploading(true);
    try {
      const res = await documentService.upload(files, metadata);
      setResults(res);
      setFiles([]);
      showToast(`${res.length} dokumen berhasil diunggah dan diklasifikasi.`, 'success');
    } catch (err: unknown) {
      const message =
        (err as { response?: { data?: { message?: string } } })?.response?.data?.message ||
        'Gagal mengunggah dokumen.';
      showToast(message, 'error');
    } finally {
      setUploading(false);
    }
  };

  return (
    <div className="space-y-6">
      <div>
        <h2 className="text-2xl font-bold text-slate-900">Upload Dokumen Pertanahan</h2>
        <p className="text-sm text-slate-500 mt-1">
          Unggah dokumen Surat Ukur atau Gambar Ukur (PDF, JPG, JPEG, PNG). Sistem akan melakukan
          pengecekan duplikat SHA-256, OCR Tesseract, dan klasifikasi otomatis.
        </p>
      </div>

      <form onSubmit={handleSubmit} className="grid grid-cols-1 lg:grid-cols-3 gap-6">
        {/* Dropzone & Selected Files */}
        <div className="lg:col-span-1 space-y-4">
          <div className="bg-white rounded-xl border border-slate-200 p-5 shadow-sm">
            <label className="flex flex-col items-center justify-center border-2 border-dashed border-brand-300 rounded-xl p-6 text-center cursor-pointer hover:bg-brand-50/50 transition-colors">
              <FileUp className="w-10 h-10 text-brand-700 mb-2" />
              <span className="text-sm font-semibold text-slate-800">
                Pilih satu atau beberapa file
              </span>
              <span className="text-xs text-slate-500 mt-1">
                PDF, JPG, JPEG, PNG (Maks. 25 MB/file)
              </span>
              <input
                type="file"
                multiple
                accept=".pdf,.jpg,.jpeg,.png"
                onChange={handleFileSelect}
                className="hidden"
              />
            </label>

            {files.length > 0 && (
              <div className="mt-4 space-y-2">
                <p className="text-xs font-semibold text-slate-600 uppercase">
                  File Siap Unggah ({files.length})
                </p>
                {files.map((f, idx) => (
                  <div
                    key={idx}
                    className="flex items-center justify-between p-2.5 rounded-lg bg-slate-50 border border-slate-200 text-xs"
                  >
                    <div className="truncate pr-2">
                      <p className="font-medium text-slate-800 truncate">{f.name}</p>
                      <p className="text-slate-500">{formatBytes(f.size)}</p>
                    </div>
                    <button
                      type="button"
                      onClick={() => removeFile(idx)}
                      className="text-rose-600 hover:text-rose-800 p-1"
                    >
                      <Trash2 className="w-4 h-4" />
                    </button>
                  </div>
                ))}
              </div>
            )}
          </div>
        </div>

        {/* Metadata Form */}
        <div className="lg:col-span-2 bg-white rounded-xl border border-slate-200 p-6 shadow-sm space-y-4">
          <h3 className="text-base font-semibold text-slate-900 border-b border-slate-100 pb-3">
            Metadata Dokumen (Opsional — dilengkapi otomatis oleh OCR jika tersedia)
          </h3>

          <div className="grid grid-cols-1 sm:grid-cols-2 gap-4">
            <div>
              <label className="block text-xs font-semibold text-slate-700 mb-1">Nomor Hak</label>
              <input
                type="text"
                value={metadata.nomor_hak || ''}
                onChange={(e) => setMetadata({ ...metadata, nomor_hak: e.target.value })}
                placeholder="Contoh: 00125"
                className="w-full px-3 py-2 border border-slate-300 rounded-lg text-sm"
              />
            </div>

            <div>
              <label className="block text-xs font-semibold text-slate-700 mb-1">Jenis Hak</label>
              <select
                value={metadata.jenis_hak || 'HM'}
                onChange={(e) => setMetadata({ ...metadata, jenis_hak: e.target.value })}
                className="w-full px-3 py-2 border border-slate-300 rounded-lg text-sm bg-white"
              >
                <option value="HM">Hak Milik (HM)</option>
                <option value="HGB">Hak Guna Bangunan (HGB)</option>
                <option value="HP">Hak Pakai (HP)</option>
                <option value="HGU">Hak Guna Usaha (HGU)</option>
                <option value="LAINNYA">Lainnya</option>
              </select>
            </div>

            <div>
              <label className="block text-xs font-semibold text-slate-700 mb-1">
                NIB / Nomor Bidang
              </label>
              <input
                type="text"
                value={metadata.nib || ''}
                onChange={(e) => setMetadata({ ...metadata, nib: e.target.value })}
                placeholder="Contoh: 12.04.01.02.00451"
                className="w-full px-3 py-2 border border-slate-300 rounded-lg text-sm"
              />
            </div>

            <div>
              <label className="block text-xs font-semibold text-slate-700 mb-1">
                Nomor Surat Ukur
              </label>
              <input
                type="text"
                value={metadata.nomor_surat_ukur || ''}
                onChange={(e) => setMetadata({ ...metadata, nomor_surat_ukur: e.target.value })}
                placeholder="Contoh: 00312/SU/2023"
                className="w-full px-3 py-2 border border-slate-300 rounded-lg text-sm"
              />
            </div>

            <div>
              <label className="block text-xs font-semibold text-slate-700 mb-1">
                Tahun Surat Ukur
              </label>
              <input
                type="number"
                value={metadata.tahun_surat_ukur || ''}
                onChange={(e) =>
                  setMetadata({
                    ...metadata,
                    tahun_surat_ukur: e.target.value ? Number(e.target.value) : undefined,
                  })
                }
                placeholder="Contoh: 2024"
                className="w-full px-3 py-2 border border-slate-300 rounded-lg text-sm"
              />
            </div>

            <div>
              <label className="block text-xs font-semibold text-slate-700 mb-1">
                Nama Pemegang Hak
              </label>
              <input
                type="text"
                value={metadata.nama_pemegang_hak || ''}
                onChange={(e) => setMetadata({ ...metadata, nama_pemegang_hak: e.target.value })}
                placeholder="Nama lengkap pemegang hak"
                className="w-full px-3 py-2 border border-slate-300 rounded-lg text-sm"
              />
            </div>

            <div>
              <label className="block text-xs font-semibold text-slate-700 mb-1">
                Desa / Kelurahan
              </label>
              <input
                type="text"
                value={metadata.desa_kelurahan || ''}
                onChange={(e) => setMetadata({ ...metadata, desa_kelurahan: e.target.value })}
                className="w-full px-3 py-2 border border-slate-300 rounded-lg text-sm"
              />
            </div>

            <div>
              <label className="block text-xs font-semibold text-slate-700 mb-1">Kecamatan</label>
              <input
                type="text"
                value={metadata.kecamatan || ''}
                onChange={(e) => setMetadata({ ...metadata, kecamatan: e.target.value })}
                className="w-full px-3 py-2 border border-slate-300 rounded-lg text-sm"
              />
            </div>

            <div className="sm:col-span-2">
              <label className="block text-xs font-semibold text-slate-700 mb-1">
                Kabupaten / Kota
              </label>
              <input
                type="text"
                value={metadata.kabupaten_kota || ''}
                onChange={(e) => setMetadata({ ...metadata, kabupaten_kota: e.target.value })}
                className="w-full px-3 py-2 border border-slate-300 rounded-lg text-sm"
              />
            </div>

            <div className="sm:col-span-2">
              <label className="block text-xs font-semibold text-slate-700 mb-1">
                Keterangan Dokumen
              </label>
              <textarea
                rows={3}
                value={metadata.keterangan || ''}
                onChange={(e) => setMetadata({ ...metadata, keterangan: e.target.value })}
                className="w-full px-3 py-2 border border-slate-300 rounded-lg text-sm"
              />
            </div>
          </div>

          <div className="pt-2 flex justify-end">
            <button
              type="submit"
              disabled={uploading || files.length === 0}
              className="px-6 py-2.5 bg-brand-700 hover:bg-brand-800 text-white font-semibold rounded-lg text-sm transition-colors disabled:opacity-50"
            >
              {uploading ? 'Mengunggah & Memproses OCR...' : 'Unggah & Klasifikasi Dokumen'}
            </button>
          </div>
        </div>
      </form>

      {results.length > 0 && (
        <div className="bg-white rounded-xl border border-slate-200 p-5 shadow-sm space-y-3">
          <h3 className="text-base font-semibold text-slate-900">Hasil Pemrosesan Upload</h3>
          <div className="divide-y divide-slate-100">
            {results.map((r) => (
              <div key={r.document_id} className="py-3 flex flex-wrap items-center justify-between gap-3">
                <div className="flex items-center gap-3">
                  {r.needs_verification ? (
                    <AlertCircle className="w-5 h-5 text-amber-600" />
                  ) : (
                    <CheckCircle2 className="w-5 h-5 text-emerald-600" />
                  )}
                  <div>
                    <p className="text-sm font-semibold text-slate-800">
                      {r.document_code} — {r.original_file_name}
                    </p>
                    <p className="text-xs text-slate-500">
                      Prediksi: <strong>{formatDocumentType(r.predicted_type)}</strong> | Skor
                      Keyakinan: <strong>{(r.confidence_score * 100).toFixed(1)}%</strong>
                    </p>
                  </div>
                </div>
                <Link
                  to={`/arsip/${r.document_id}`}
                  className="text-xs font-semibold text-brand-700 hover:underline"
                >
                  Lihat Dokumen →
                </Link>
              </div>
            ))}
          </div>
        </div>
      )}
    </div>
  );
};
