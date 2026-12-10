import React, { useState } from 'react';
import { Link } from 'react-router-dom';
import { Search, Eye } from 'lucide-react';
import { documentService } from '../services/api';
import type { DocumentListItem } from '../types';
import { formatDocumentType, formatStatus } from '../utils/format';
import { EmptyState, LoadingSpinner } from '../components/EmptyState';

export const SearchPage: React.FC = () => {
  const [filters, setFilters] = useState({
    q: '',
    nomor_hak: '',
    nib: '',
    nomor_surat_ukur: '',
    nama_pemegang_hak: '',
    document_type: '',
    jenis_hak: '',
    tahun: '',
    desa_kelurahan: '',
    kecamatan: '',
  });
  const [results, setResults] = useState<DocumentListItem[]>([]);
  const [searched, setSearched] = useState(false);
  const [loading, setLoading] = useState(false);

  const handleSearch = async (e: React.FormEvent) => {
    e.preventDefault();
    setLoading(true);
    setSearched(true);
    try {
      const res = await documentService.list({
        ...filters,
        tahun: filters.tahun ? Number(filters.tahun) : undefined,
        per_page: 50,
      });
      setResults(res.items);
    } finally {
      setLoading(false);
    }
  };

  return (
    <div className="space-y-6">
      <div>
        <h2 className="text-2xl font-bold text-slate-900">Pencarian Arsip Pertanahan</h2>
        <p className="text-sm text-slate-500 mt-1">
          Cari arsip berdasarkan Nomor Hak, NIB, Nomor Surat Ukur, Pemegang Hak, dan filter wilayah.
        </p>
      </div>

      <form
        onSubmit={handleSearch}
        className="bg-white rounded-xl border border-slate-200 p-5 shadow-sm space-y-4"
      >
        <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-3">
          <input
            type="text"
            placeholder="Kata kunci bebas (Kode, Hak, NIB, Nama)"
            value={filters.q}
            onChange={(e) => setFilters({ ...filters, q: e.target.value })}
            className="sm:col-span-2 px-3 py-2 border border-slate-300 rounded-lg text-sm"
          />
          <input
            type="text"
            placeholder="Nomor Hak"
            value={filters.nomor_hak}
            onChange={(e) => setFilters({ ...filters, nomor_hak: e.target.value })}
            className="px-3 py-2 border border-slate-300 rounded-lg text-sm"
          />
          <input
            type="text"
            placeholder="NIB / Nomor Bidang"
            value={filters.nib}
            onChange={(e) => setFilters({ ...filters, nib: e.target.value })}
            className="px-3 py-2 border border-slate-300 rounded-lg text-sm"
          />
          <input
            type="text"
            placeholder="Nomor Surat Ukur"
            value={filters.nomor_surat_ukur}
            onChange={(e) => setFilters({ ...filters, nomor_surat_ukur: e.target.value })}
            className="px-3 py-2 border border-slate-300 rounded-lg text-sm"
          />
          <input
            type="text"
            placeholder="Nama Pemegang Hak"
            value={filters.nama_pemegang_hak}
            onChange={(e) => setFilters({ ...filters, nama_pemegang_hak: e.target.value })}
            className="px-3 py-2 border border-slate-300 rounded-lg text-sm"
          />
          <select
            value={filters.document_type}
            onChange={(e) => setFilters({ ...filters, document_type: e.target.value })}
            className="px-3 py-2 border border-slate-300 rounded-lg text-sm bg-white"
          >
            <option value="">Semua Jenis Dokumen</option>
            <option value="SURAT_UKUR">Surat Ukur</option>
            <option value="GAMBAR_UKUR">Gambar Ukur</option>
            <option value="LAINNYA">Lainnya</option>
          </select>
          <select
            value={filters.jenis_hak}
            onChange={(e) => setFilters({ ...filters, jenis_hak: e.target.value })}
            className="px-3 py-2 border border-slate-300 rounded-lg text-sm bg-white"
          >
            <option value="">Semua Jenis Hak</option>
            <option value="HM">HM</option>
            <option value="HGB">HGB</option>
            <option value="HP">HP</option>
            <option value="HGU">HGU</option>
          </select>
          <input
            type="number"
            placeholder="Tahun (mis. 2024)"
            value={filters.tahun}
            onChange={(e) => setFilters({ ...filters, tahun: e.target.value })}
            className="px-3 py-2 border border-slate-300 rounded-lg text-sm"
          />
          <input
            type="text"
            placeholder="Desa / Kelurahan"
            value={filters.desa_kelurahan}
            onChange={(e) => setFilters({ ...filters, desa_kelurahan: e.target.value })}
            className="px-3 py-2 border border-slate-300 rounded-lg text-sm"
          />
          <input
            type="text"
            placeholder="Kecamatan"
            value={filters.kecamatan}
            onChange={(e) => setFilters({ ...filters, kecamatan: e.target.value })}
            className="px-3 py-2 border border-slate-300 rounded-lg text-sm"
          />
          <button
            type="submit"
            className="inline-flex items-center justify-center gap-2 px-4 py-2 bg-brand-700 hover:bg-brand-800 text-white font-semibold rounded-lg text-sm transition-colors"
          >
            <Search className="w-4 h-4" />
            Cari Arsip
          </button>
        </div>
      </form>

      {loading ? (
        <LoadingSpinner label="Mencari arsip..." />
      ) : searched && results.length === 0 ? (
        <EmptyState
          title="Dokumen Tidak Ditemukan"
          description="Coba ubah atau longgarkan filter pencarian Anda."
        />
      ) : results.length > 0 ? (
        <div className="bg-white rounded-xl border border-slate-200 shadow-sm overflow-x-auto">
          <table className="w-full text-sm text-left">
            <thead className="bg-slate-50 text-slate-600 border-b border-slate-200">
              <tr>
                <th className="py-3 px-4 font-semibold">Kode</th>
                <th className="py-3 px-4 font-semibold">Jenis</th>
                <th className="py-3 px-4 font-semibold">No. Hak</th>
                <th className="py-3 px-4 font-semibold">NIB</th>
                <th className="py-3 px-4 font-semibold">No. SU</th>
                <th className="py-3 px-4 font-semibold">Wilayah</th>
                <th className="py-3 px-4 font-semibold">Pemegang Hak</th>
                <th className="py-3 px-4 font-semibold">Status</th>
                <th className="py-3 px-4 font-semibold">Aksi</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-slate-100">
              {results.map((doc) => {
                const st = formatStatus(doc.status);
                return (
                  <tr key={doc.id} className="hover:bg-slate-50">
                    <td className="py-3 px-4 font-semibold text-brand-800">{doc.document_code}</td>
                    <td className="py-3 px-4">{formatDocumentType(doc.document_type)}</td>
                    <td className="py-3 px-4">
                      {doc.jenis_hak ? `${doc.jenis_hak} ` : ''}
                      {doc.nomor_hak || '-'}
                    </td>
                    <td className="py-3 px-4">{doc.nib || '-'}</td>
                    <td className="py-3 px-4">
                      {doc.nomor_surat_ukur || '-'}{' '}
                      {doc.tahun_surat_ukur ? `(${doc.tahun_surat_ukur})` : ''}
                    </td>
                    <td className="py-3 px-4 text-xs text-slate-600">
                      {[doc.desa_kelurahan, doc.kecamatan].filter(Boolean).join(', ') || '-'}
                    </td>
                    <td className="py-3 px-4">{doc.nama_pemegang_hak || '-'}</td>
                    <td className="py-3 px-4">
                      <span
                        className={`inline-flex px-2 py-0.5 text-xs font-medium rounded-full border ${st.badgeClass}`}
                      >
                        {st.label}
                      </span>
                    </td>
                    <td className="py-3 px-4">
                      <Link
                        to={`/arsip/${doc.id}`}
                        className="inline-flex items-center gap-1 text-xs font-medium text-brand-700 hover:underline"
                      >
                        <Eye className="w-3.5 h-3.5" />
                        Buka
                      </Link>
                    </td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        </div>
      ) : null}
    </div>
  );
};
