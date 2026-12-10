import React from 'react';
import { Database, HardDrive, Shield } from 'lucide-react';
import { useAuth } from '../hooks/useAuth';

export const SettingsPage: React.FC = () => {
  const { user } = useAuth();

  return (
    <div className="space-y-6">
      <div>
        <h2 className="text-2xl font-bold text-slate-900">Pengaturan Sistem</h2>
        <p className="text-sm text-slate-500 mt-1">
          Informasi profil akun aktif, arsitektur penyimpanan, dan panduan pemeliharaan.
        </p>
      </div>

      <div className="grid grid-cols-1 md:grid-cols-3 gap-6">
        <div className="bg-white rounded-xl border border-slate-200 p-5 shadow-sm space-y-2">
          <div className="flex items-center gap-2 text-brand-800 font-semibold">
            <Shield className="w-5 h-5" />
            Profil & Sesi Aktif
          </div>
          <p className="text-sm text-slate-700">Nama: {user?.name}</p>
          <p className="text-sm text-slate-700">Email: {user?.email}</p>
          <p className="text-sm text-slate-700 uppercase">Role: {user?.role}</p>
        </div>

        <div className="bg-white rounded-xl border border-slate-200 p-5 shadow-sm space-y-2">
          <div className="flex items-center gap-2 text-brand-800 font-semibold">
            <HardDrive className="w-5 h-5" />
            Penyimpanan Dokumen
          </div>
          <p className="text-sm text-slate-600">
            Mode Development menggunakan <strong>Local Storage</strong> dengan abstraksi{' '}
            <code>StorageProvider</code> yang siap dimigrasikan ke MinIO atau AWS S3.
          </p>
        </div>

        <div className="bg-white rounded-xl border border-slate-200 p-5 shadow-sm space-y-2">
          <div className="flex items-center gap-2 text-brand-800 font-semibold">
            <Database className="w-5 h-5" />
            Backup Database & Arsip
          </div>
          <p className="text-sm text-slate-600">
            Jalankan skrip <code>database/scripts/backup.ps1</code> secara berkala untuk mencadangkan
            database MySQL <code>db_arsip_pertanahan</code> dan berkas fisik dokumen.
          </p>
        </div>
      </div>
    </div>
  );
};
