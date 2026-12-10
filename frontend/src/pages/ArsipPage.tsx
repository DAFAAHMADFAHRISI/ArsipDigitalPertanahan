import React, { useEffect, useState } from 'react';
import { Link } from 'react-router-dom';
import { Eye, Plus, ChevronLeft, ChevronRight } from 'lucide-react';
import { documentService } from '../services/api';
import type { DocumentListItem } from '../types';
import { useAuth } from '../hooks/useAuth';
import { EmptyState, LoadingSpinner } from '../components/EmptyState';
import {
  canUploadOrEdit,
  formatBytes,
  formatDateTime,
  formatDocumentType,
  formatStatus,
} from '../utils/format';

export const ArsipPage: React.FC = () => {
  const { user } = useAuth();
  const [items, setItems] = useState<DocumentListItem[]>([]);
  const [page, setPage] = useState(1);
  const [totalPages, setTotalPages] = useState(1);
  const [total, setTotal] = useState(0);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    const load = async () => {
      setLoading(true);
      try {
        const res = await documentService.list({ page, per_page: 10 });
        setItems(res.items);
        setTotalPages(res.total_pages);
        setTotal(res.total);
      } finally {
        setLoading(false);
      }
    };
    void load();
  }, [page]);

  return (
    <div className="space-y-6">
      <div className="flex flex-wrap items-center justify-between gap-4">
        <div>
          <h2 className="text-2xl font-bold text-slate-900">Data Arsip Dokumen</h2>
          <p className="text-sm text-slate-500 mt-1">
            Total {total} arsip dokumen pertanahan terdaftar di sistem.
          </p>
        </div>
        {canUploadOrEdit(user?.role) && (
          <Link
            to="/upload"
            className="inline-flex items-center gap-2 px-4 py-2.5 bg-brand-700 hover:bg-brand-800 text-white text-sm font-semibold rounded-lg transition-colors"
          >
            <Plus className="w-4 h-4" />
            Upload Dokumen
          </Link>
        )}
      </div>

      {loading ? (
        <LoadingSpinner />
      ) : items.length === 0 ? (
        <EmptyState
          title="Belum Ada Dokumen Arsip"
          description="Unggah dokumen Surat Ukur atau Gambar Ukur pertama untuk mulai mengelola arsip digital."
        />
      ) : (
        <div className="bg-white rounded-xl border border-slate-200 shadow-sm overflow-hidden">
          <div className="overflow-x-auto">
            <table className="w-full text-sm text-left">
              <thead className="bg-slate-50 text-slate-600 border-b border-slate-200">
                <tr>
                  <th className="py-3.5 px-4 font-semibold">Kode / Berkas</th>
                  <th className="py-3.5 px-4 font-semibold">Jenis</th>
                  <th className="py-3.5 px-4 font-semibold">No. Hak / NIB</th>
                  <th className="py-3.5 px-4 font-semibold">No. Surat Ukur</th>
                  <th className="py-3.5 px-4 font-semibold">Pemegang Hak</th>
                  <th className="py-3.5 px-4 font-semibold">Status</th>
                  <th className="py-3.5 px-4 font-semibold">Aksi</th>
                </tr>
              </thead>
              <tbody className="divide-y divide-slate-100">
                {items.map((doc) => {
                  const st = formatStatus(doc.status);
                  return (
                    <tr key={doc.id} className="hover:bg-slate-50">
                      <td className="py-3.5 px-4">
                        <p className="font-semibold text-brand-800">{doc.document_code}</p>
                        <p className="text-xs text-slate-500">
                          {doc.original_file_name} ({formatBytes(doc.file_size)})
                        </p>
                      </td>
                      <td className="py-3.5 px-4 text-slate-700">
                        {formatDocumentType(doc.document_type)}
                      </td>
                      <td className="py-3.5 px-4">
                        <p className="text-slate-800">
                          {doc.jenis_hak ? `${doc.jenis_hak} ` : ''}
                          {doc.nomor_hak || '-'}
                        </p>
                        <p className="text-xs text-slate-500">NIB: {doc.nib || '-'}</p>
                      </td>
                      <td className="py-3.5 px-4 text-slate-700">
                        {doc.nomor_surat_ukur || '-'}{' '}
                        {doc.tahun_surat_ukur ? `(${doc.tahun_surat_ukur})` : ''}
                      </td>
                      <td className="py-3.5 px-4 text-slate-700">
                        <p>{doc.nama_pemegang_hak || '-'}</p>
                        <p className="text-xs text-slate-400">
                          {formatDateTime(doc.created_at)}
                        </p>
                      </td>
                      <td className="py-3.5 px-4">
                        <span
                          className={`inline-flex px-2.5 py-0.5 text-xs font-medium rounded-full border ${st.badgeClass}`}
                        >
                          {st.label}
                        </span>
                      </td>
                      <td className="py-3.5 px-4">
                        <Link
                          to={`/arsip/${doc.id}`}
                          className="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-lg text-xs font-medium bg-brand-50 text-brand-800 hover:bg-brand-100 border border-brand-200"
                        >
                          <Eye className="w-3.5 h-3.5" />
                          Preview & Detail
                        </Link>
                      </td>
                    </tr>
                  );
                })}
              </tbody>
            </table>
          </div>

          <div className="flex items-center justify-between px-4 py-3 border-t border-slate-200 bg-slate-50">
            <span className="text-xs text-slate-600">
              Halaman {page} dari {totalPages}
            </span>
            <div className="flex items-center gap-2">
              <button
                type="button"
                disabled={page <= 1}
                onClick={() => setPage((p) => p - 1)}
                className="p-1.5 rounded border border-slate-300 bg-white hover:bg-slate-100 disabled:opacity-40"
              >
                <ChevronLeft className="w-4 h-4" />
              </button>
              <button
                type="button"
                disabled={page >= totalPages}
                onClick={() => setPage((p) => p + 1)}
                className="p-1.5 rounded border border-slate-300 bg-white hover:bg-slate-100 disabled:opacity-40"
              >
                <ChevronRight className="w-4 h-4" />
              </button>
            </div>
          </div>
        </div>
      )}
    </div>
  );
};
