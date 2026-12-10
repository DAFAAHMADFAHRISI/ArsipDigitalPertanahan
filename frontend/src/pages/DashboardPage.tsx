import React, { useEffect, useState } from 'react';
import { Link } from 'react-router-dom';
import {
  BarChart,
  Bar,
  XAxis,
  YAxis,
  CartesianGrid,
  Tooltip,
  Legend,
  ResponsiveContainer,
} from 'recharts';
import { Clock, FileCheck2, FileText, FolderArchive, Map } from 'lucide-react';
import { dashboardService } from '../services/api';
import type { DashboardStatistics } from '../types';
import { StatCard } from '../components/StatCard';
import { LoadingSpinner } from '../components/EmptyState';
import { formatDateTime, formatDocumentType, formatStatus } from '../utils/format';

export const DashboardPage: React.FC = () => {
  const [stats, setStats] = useState<DashboardStatistics | null>(null);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    const load = async () => {
      try {
        const data = await dashboardService.getStatistics();
        setStats(data);
      } finally {
        setLoading(false);
      }
    };
    void load();
  }, []);

  if (loading) return <LoadingSpinner label="Memuat statistik dashboard..." />;

  return (
    <div className="space-y-6">
      <div>
        <h2 className="text-2xl font-bold text-slate-900">Dashboard Arsip Pertanahan</h2>
        <p className="text-sm text-slate-500 mt-1">
          Ringkasan seluruh dokumen Surat Ukur, Gambar Ukur, antrean verifikasi, dan aktivitas sistem.
        </p>
      </div>

      {/* Stat Cards */}
      <div className="grid grid-cols-1 sm:grid-cols-2 xl:grid-cols-4 gap-4">
        <StatCard
          title="Total Seluruh Dokumen"
          value={stats?.total_documents ?? 0}
          subtitle="Arsip tersimpan di sistem"
          icon={FolderArchive}
          accent="green"
        />
        <StatCard
          title="Total Surat Ukur"
          value={stats?.total_surat_ukur ?? 0}
          subtitle="Dokumen Surat Ukur (DI 207)"
          icon={FileText}
          accent="emerald"
        />
        <StatCard
          title="Total Gambar Ukur"
          value={stats?.total_gambar_ukur ?? 0}
          subtitle="Dokumen Gambar Ukur (DI 107)"
          icon={Map}
          accent="slate"
        />
        <StatCard
          title="Menunggu Verifikasi"
          value={stats?.pending_verification ?? 0}
          subtitle="Butuh pemeriksaan petugas"
          icon={Clock}
          accent="amber"
        />
      </div>

      {/* Charts + User Activity */}
      <div className="grid grid-cols-1 lg:grid-cols-3 gap-6">
        <div className="lg:col-span-2 bg-white rounded-xl border border-slate-200 p-5 shadow-sm">
          <h3 className="text-base font-semibold text-slate-900 mb-4">
            Grafik Dokumen Berdasarkan Jenis & Tahun
          </h3>
          {stats && stats.documents_by_type_year.length > 0 ? (
            <div className="h-72">
              <ResponsiveContainer width="100%" height="100%">
                <BarChart data={stats.documents_by_type_year}>
                  <CartesianGrid strokeDasharray="3 3" stroke="#e2e8f0" />
                  <XAxis dataKey="year" tick={{ fontSize: 12 }} />
                  <YAxis allowDecimals={false} tick={{ fontSize: 12 }} />
                  <Tooltip />
                  <Legend />
                  <Bar dataKey="surat_ukur" name="Surat Ukur" fill="#145139" radius={[4, 4, 0, 0]} />
                  <Bar dataKey="gambar_ukur" name="Gambar Ukur" fill="#489f78" radius={[4, 4, 0, 0]} />
                  <Bar dataKey="lainnya" name="Lainnya" fill="#94a3b8" radius={[4, 4, 0, 0]} />
                </BarChart>
              </ResponsiveContainer>
            </div>
          ) : (
            <div className="h-72 flex items-center justify-center text-sm text-slate-400">
              Belum ada data dokumen untuk ditampilkan pada grafik.
            </div>
          )}
        </div>

        <div className="bg-white rounded-xl border border-slate-200 p-5 shadow-sm">
          <h3 className="text-base font-semibold text-slate-900 mb-4">
            Statistik Aktivitas Pengguna
          </h3>
          <div className="space-y-3">
            {stats?.user_activity_stats.length ? (
              stats.user_activity_stats.map((item, i) => (
                <div
                  key={i}
                  className="flex items-center justify-between p-3 rounded-lg bg-slate-50 border border-slate-100"
                >
                  <div>
                    <p className="text-sm font-medium text-slate-800">{item.user_name}</p>
                    <p className="text-xs text-slate-500 uppercase">{item.role_name}</p>
                  </div>
                  <span className="px-2.5 py-1 text-xs font-semibold rounded-full bg-brand-100 text-brand-800">
                    {item.total_actions} aksi
                  </span>
                </div>
              ))
            ) : (
              <p className="text-sm text-slate-400">Belum ada aktivitas tercatat.</p>
            )}
          </div>
        </div>
      </div>

      {/* Recent Uploads */}
      <div className="bg-white rounded-xl border border-slate-200 p-5 shadow-sm">
        <div className="flex items-center justify-between mb-4">
          <h3 className="text-base font-semibold text-slate-900 flex items-center gap-2">
            <FileCheck2 className="w-5 h-5 text-brand-700" />
            Aktivitas Upload Terbaru
          </h3>
          <Link to="/arsip" className="text-sm font-medium text-brand-700 hover:underline">
            Lihat Semua Arsip
          </Link>
        </div>

        <div className="overflow-x-auto">
          <table className="w-full text-sm text-left">
            <thead className="bg-slate-50 text-slate-600 border-b border-slate-200">
              <tr>
                <th className="py-3 px-4 font-semibold">Kode Dokumen</th>
                <th className="py-3 px-4 font-semibold">Nama Berkas</th>
                <th className="py-3 px-4 font-semibold">Jenis</th>
                <th className="py-3 px-4 font-semibold">Status</th>
                <th className="py-3 px-4 font-semibold">Pengunggah</th>
                <th className="py-3 px-4 font-semibold">Waktu</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-slate-100">
              {stats?.recent_uploads.length ? (
                stats.recent_uploads.map((doc) => {
                  const st = formatStatus(doc.status);
                  return (
                    <tr key={doc.id} className="hover:bg-slate-50">
                      <td className="py-3 px-4 font-medium text-brand-800">
                        <Link to={`/arsip/${doc.id}`} className="hover:underline">
                          {doc.document_code}
                        </Link>
                      </td>
                      <td className="py-3 px-4 text-slate-700">
                        {doc.original_file_name || '-'}
                      </td>
                      <td className="py-3 px-4 text-slate-700">
                        {formatDocumentType(doc.document_type)}
                      </td>
                      <td className="py-3 px-4">
                        <span
                          className={`inline-flex px-2.5 py-0.5 text-xs font-medium rounded-full border ${st.badgeClass}`}
                        >
                          {st.label}
                        </span>
                      </td>
                      <td className="py-3 px-4 text-slate-600">{doc.uploader_name}</td>
                      <td className="py-3 px-4 text-slate-500">{formatDateTime(doc.created_at)}</td>
                    </tr>
                  );
                })
              ) : (
                <tr>
                  <td colSpan={6} className="py-8 text-center text-slate-400">
                    Belum ada dokumen yang diunggah.
                  </td>
                </tr>
              )}
            </tbody>
          </table>
        </div>
      </div>
    </div>
  );
};
