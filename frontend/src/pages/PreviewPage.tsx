import React, { useEffect, useState } from 'react';
import { useParams } from 'react-router-dom';
import { Download, History, RotateCcw, Save, Upload } from 'lucide-react';
import { documentService } from '../services/api';
import type { DocumentListItem, DocumentMetadataInput, DocumentVersionItem } from '../types';
import { useAuth } from '../hooks/useAuth';
import { useToast } from '../hooks/useToast';
import { PdfViewer } from '../components/PdfViewer';
import { ConfirmModal } from '../components/ConfirmModal';
import { LoadingSpinner } from '../components/EmptyState';
import {
  canDownloadDocument,
  canUploadOrEdit,
  formatBytes,
  formatDateTime,
  formatDocumentType,
  formatStatus,
} from '../utils/format';

export const PreviewPage: React.FC = () => {
  const { id } = useParams<{ id: string }>();
  const docId = Number(id);
  const { user } = useAuth();
  const { showToast } = useToast();

  const [doc, setDoc] = useState<DocumentListItem | null>(null);
  const [versions, setVersions] = useState<DocumentVersionItem[]>([]);
  const [blob, setBlob] = useState<Blob | null>(null);
  const [loading, setLoading] = useState(true);
  const [metaForm, setMetaForm] = useState<DocumentMetadataInput>({});
  const [savingMeta, setSavingMeta] = useState(false);

  const [newFile, setNewFile] = useState<File | null>(null);
  const [changeNote, setChangeNote] = useState('');
  const [uploadingVersion, setUploadingVersion] = useState(false);
  const [restoreTarget, setRestoreTarget] = useState<DocumentVersionItem | null>(null);
  const [restoring, setRestoring] = useState(false);

  const loadAll = async () => {
    setLoading(true);
    try {
      const [detail, vers, fileBlob] = await Promise.all([
        documentService.getById(docId),
        documentService.listVersions(docId),
        documentService.fetchPreviewBlob(docId, false),
      ]);
      setDoc(detail);
      setVersions(vers);
      setBlob(fileBlob);
      setMetaForm({
        nomor_hak: detail.nomor_hak || '',
        jenis_hak: detail.jenis_hak || '',
        nib: detail.nib || '',
        nomor_surat_ukur: detail.nomor_surat_ukur || '',
        tahun_surat_ukur: detail.tahun_surat_ukur,
        desa_kelurahan: detail.desa_kelurahan || '',
        kecamatan: detail.kecamatan || '',
        kabupaten_kota: detail.kabupaten_kota || '',
        nama_pemegang_hak: detail.nama_pemegang_hak || '',
        keterangan: detail.keterangan || '',
      });
    } catch {
      showToast('Gagal memuat dokumen.', 'error');
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => {
    if (docId) void loadAll();
  }, [docId]);

  const handleDownload = async () => {
    try {
      const dlBlob = await documentService.fetchPreviewBlob(docId, true);
      const url = URL.createObjectURL(dlBlob);
      const a = document.createElement('a');
      a.href = url;
      a.download = doc?.original_file_name || `${doc?.document_code}.pdf`;
      a.click();
      URL.revokeObjectURL(url);
    } catch {
      showToast('Anda tidak memiliki izin download atau file gagal diunduh.', 'error');
    }
  };

  const handleSaveMetadata = async (e: React.FormEvent) => {
    e.preventDefault();
    setSavingMeta(true);
    try {
      const updated = await documentService.updateMetadata(docId, metaForm);
      setDoc(updated);
      showToast('Metadata dokumen berhasil diperbarui.', 'success');
    } catch {
      showToast('Gagal menyimpan metadata.', 'error');
    } finally {
      setSavingMeta(false);
    }
  };

  const handleUploadNewVersion = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!newFile) return;
    setUploadingVersion(true);
    try {
      await documentService.uploadVersion(docId, newFile, changeNote);
      setNewFile(null);
      setChangeNote('');
      showToast('Versi baru berhasil ditambahkan.', 'success');
      await loadAll();
    } catch {
      showToast('Gagal mengunggah versi baru.', 'error');
    } finally {
      setUploadingVersion(false);
    }
  };

  const handleConfirmRestore = async () => {
    if (!restoreTarget) return;
    setRestoring(true);
    try {
      await documentService.restoreVersion(docId, restoreTarget.id);
      showToast(`Versi v${restoreTarget.version_number} dipulihkan sebagai versi baru.`, 'success');
      setRestoreTarget(null);
      await loadAll();
    } catch {
      showToast('Gagal memulihkan versi.', 'error');
    } finally {
      setRestoring(false);
    }
  };

  if (loading) return <LoadingSpinner label="Memuat preview dokumen..." />;
  if (!doc) return <p className="text-slate-500">Dokumen tidak ditemukan.</p>;

  const st = formatStatus(doc.status);

  return (
    <div className="space-y-6">
      <div className="flex flex-wrap items-center justify-between gap-4">
        <div>
          <div className="flex items-center gap-3">
            <h2 className="text-2xl font-bold text-slate-900">{doc.document_code}</h2>
            <span
              className={`inline-flex px-2.5 py-0.5 text-xs font-medium rounded-full border ${st.badgeClass}`}
            >
              {st.label}
            </span>
          </div>
          <p className="text-sm text-slate-500 mt-1">
            {formatDocumentType(doc.document_type)} • Versi aktif v{doc.version_number ?? 1} •{' '}
            {doc.original_file_name}
          </p>
        </div>

        {canDownloadDocument(user?.role) && (
          <button
            type="button"
            onClick={handleDownload}
            className="inline-flex items-center gap-2 px-4 py-2 bg-brand-700 hover:bg-brand-800 text-white text-sm font-semibold rounded-lg"
          >
            <Download className="w-4 h-4" />
            Unduh Dokumen
          </button>
        )}
      </div>

      <div className="grid grid-cols-1 xl:grid-cols-3 gap-6">
        {/* Viewer PDF / Gambar */}
        <div className="xl:col-span-2">
          {blob ? (
            <PdfViewer blob={blob} mimeType={doc.mime_type} />
          ) : (
            <div className="p-8 bg-white rounded-xl border border-slate-200 text-center text-slate-400">
              Preview file tidak tersedia.
            </div>
          )}
        </div>

        {/* Metadata + Riwayat Versi */}
        <div className="space-y-6">
          <form
            onSubmit={handleSaveMetadata}
            className="bg-white rounded-xl border border-slate-200 p-5 shadow-sm space-y-3"
          >
            <h3 className="text-base font-semibold text-slate-900 border-b border-slate-100 pb-2">
              Metadata Dokumen
            </h3>
            <div className="grid grid-cols-2 gap-3 text-sm">
              <div>
                <label className="text-xs font-medium text-slate-500">Nomor Hak</label>
                <input
                  type="text"
                  disabled={!canUploadOrEdit(user?.role)}
                  value={metaForm.nomor_hak || ''}
                  onChange={(e) => setMetaForm({ ...metaForm, nomor_hak: e.target.value })}
                  className="w-full mt-1 px-2.5 py-1.5 border border-slate-300 rounded-md disabled:bg-slate-50"
                />
              </div>
              <div>
                <label className="text-xs font-medium text-slate-500">Jenis Hak</label>
                <input
                  type="text"
                  disabled={!canUploadOrEdit(user?.role)}
                  value={metaForm.jenis_hak || ''}
                  onChange={(e) => setMetaForm({ ...metaForm, jenis_hak: e.target.value })}
                  className="w-full mt-1 px-2.5 py-1.5 border border-slate-300 rounded-md disabled:bg-slate-50"
                />
              </div>
              <div className="col-span-2">
                <label className="text-xs font-medium text-slate-500">NIB / Nomor Bidang</label>
                <input
                  type="text"
                  disabled={!canUploadOrEdit(user?.role)}
                  value={metaForm.nib || ''}
                  onChange={(e) => setMetaForm({ ...metaForm, nib: e.target.value })}
                  className="w-full mt-1 px-2.5 py-1.5 border border-slate-300 rounded-md disabled:bg-slate-50"
                />
              </div>
              <div>
                <label className="text-xs font-medium text-slate-500">No. Surat Ukur</label>
                <input
                  type="text"
                  disabled={!canUploadOrEdit(user?.role)}
                  value={metaForm.nomor_surat_ukur || ''}
                  onChange={(e) => setMetaForm({ ...metaForm, nomor_surat_ukur: e.target.value })}
                  className="w-full mt-1 px-2.5 py-1.5 border border-slate-300 rounded-md disabled:bg-slate-50"
                />
              </div>
              <div>
                <label className="text-xs font-medium text-slate-500">Tahun</label>
                <input
                  type="number"
                  disabled={!canUploadOrEdit(user?.role)}
                  value={metaForm.tahun_surat_ukur || ''}
                  onChange={(e) =>
                    setMetaForm({
                      ...metaForm,
                      tahun_surat_ukur: e.target.value ? Number(e.target.value) : undefined,
                    })
                  }
                  className="w-full mt-1 px-2.5 py-1.5 border border-slate-300 rounded-md disabled:bg-slate-50"
                />
              </div>
              <div className="col-span-2">
                <label className="text-xs font-medium text-slate-500">Pemegang Hak</label>
                <input
                  type="text"
                  disabled={!canUploadOrEdit(user?.role)}
                  value={metaForm.nama_pemegang_hak || ''}
                  onChange={(e) => setMetaForm({ ...metaForm, nama_pemegang_hak: e.target.value })}
                  className="w-full mt-1 px-2.5 py-1.5 border border-slate-300 rounded-md disabled:bg-slate-50"
                />
              </div>
              <div>
                <label className="text-xs font-medium text-slate-500">Desa/Kelurahan</label>
                <input
                  type="text"
                  disabled={!canUploadOrEdit(user?.role)}
                  value={metaForm.desa_kelurahan || ''}
                  onChange={(e) => setMetaForm({ ...metaForm, desa_kelurahan: e.target.value })}
                  className="w-full mt-1 px-2.5 py-1.5 border border-slate-300 rounded-md disabled:bg-slate-50"
                />
              </div>
              <div>
                <label className="text-xs font-medium text-slate-500">Kecamatan</label>
                <input
                  type="text"
                  disabled={!canUploadOrEdit(user?.role)}
                  value={metaForm.kecamatan || ''}
                  onChange={(e) => setMetaForm({ ...metaForm, kecamatan: e.target.value })}
                  className="w-full mt-1 px-2.5 py-1.5 border border-slate-300 rounded-md disabled:bg-slate-50"
                />
              </div>
            </div>

            {canUploadOrEdit(user?.role) && (
              <button
                type="submit"
                disabled={savingMeta}
                className="w-full mt-2 inline-flex items-center justify-center gap-2 py-2 bg-brand-700 hover:bg-brand-800 text-white text-xs font-semibold rounded-lg"
              >
                <Save className="w-4 h-4" />
                {savingMeta ? 'Menyimpan...' : 'Simpan Perubahan Metadata'}
              </button>
            )}
          </form>

          {/* Upload versi baru */}
          {canUploadOrEdit(user?.role) && (
            <form
              onSubmit={handleUploadNewVersion}
              className="bg-white rounded-xl border border-slate-200 p-5 shadow-sm space-y-3"
            >
              <h3 className="text-base font-semibold text-slate-900 flex items-center gap-2">
                <Upload className="w-4 h-4 text-brand-700" />
                Unggah Versi Baru
              </h3>
              <input
                type="file"
                accept=".pdf,.jpg,.jpeg,.png"
                onChange={(e) => setNewFile(e.target.files?.[0] || null)}
                className="block w-full text-xs text-slate-600"
              />
              <input
                type="text"
                placeholder="Catatan perubahan versi..."
                value={changeNote}
                onChange={(e) => setChangeNote(e.target.value)}
                className="w-full px-3 py-1.5 border border-slate-300 rounded-md text-xs"
              />
              <button
                type="submit"
                disabled={!newFile || uploadingVersion}
                className="w-full py-2 bg-slate-800 hover:bg-slate-900 text-white text-xs font-semibold rounded-lg disabled:opacity-40"
              >
                {uploadingVersion ? 'Mengunggah...' : 'Simpan Sebagai Versi Baru'}
              </button>
            </form>
          )}

          {/* Riwayat versi */}
          <div className="bg-white rounded-xl border border-slate-200 p-5 shadow-sm space-y-3">
            <h3 className="text-base font-semibold text-slate-900 flex items-center gap-2">
              <History className="w-4 h-4 text-brand-700" />
              Riwayat Versi ({versions.length})
            </h3>
            <div className="space-y-2.5 max-h-72 overflow-y-auto">
              {versions.map((ver) => (
                <div
                  key={ver.id}
                  className="p-3 rounded-lg bg-slate-50 border border-slate-200 text-xs space-y-1"
                >
                  <div className="flex items-center justify-between">
                    <span className="font-bold text-brand-800">
                      Versi v{ver.version_number}
                      {ver.id === doc.current_version_id && ' (Aktif)'}
                    </span>
                    <span className="text-slate-500">{formatBytes(ver.file_size)}</span>
                  </div>
                  <p className="text-slate-700">{ver.change_note || 'Pembaruan file'}</p>
                  <p className="text-slate-500">
                    Oleh {ver.creator_name} • {formatDateTime(ver.created_at)}
                  </p>
                  {canUploadOrEdit(user?.role) && ver.id !== doc.current_version_id && (
                    <button
                      type="button"
                      onClick={() => setRestoreTarget(ver)}
                      className="mt-1 inline-flex items-center gap-1 text-brand-700 font-semibold hover:underline"
                    >
                      <RotateCcw className="w-3 h-3" />
                      Pulihkan Versi Ini
                    </button>
                  )}
                </div>
              ))}
            </div>
          </div>
        </div>
      </div>

      <ConfirmModal
        open={!!restoreTarget}
        title="Pulihkan Versi Dokumen"
        description={`Apakah Anda yakin ingin memulihkan Versi v${restoreTarget?.version_number}? Sistem akan membuat versi baru tanpa menimpa riwayat yang ada.`}
        confirmLabel="Ya, Pulihkan"
        loading={restoring}
        onConfirm={handleConfirmRestore}
        onCancel={() => setRestoreTarget(null)}
      />
    </div>
  );
};
