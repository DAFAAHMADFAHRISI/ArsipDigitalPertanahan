import React, { useState } from 'react';
import { Link, Outlet, useLocation, useNavigate } from 'react-router-dom';
import {
  Bell,
  CheckSquare,
  FileSearch,
  FolderArchive,
  History,
  LayoutDashboard,
  LogOut,
  Menu,
  Settings,
  ShieldCheck,
  UploadCloud,
  Users,
  X,
} from 'lucide-react';
import { useAuth } from '../hooks/useAuth';
import { canUploadOrEdit, canVerifyDocument } from '../utils/format';

export const DashboardLayout: React.FC = () => {
  const { user, logout } = useAuth();
  const location = useLocation();
  const navigate = useNavigate();
  const [sidebarOpen, setSidebarOpen] = useState(false);

  const navItems = [
    { to: '/', label: 'Dashboard', icon: LayoutDashboard, show: true },
    { to: '/arsip', label: 'Data Arsip', icon: FolderArchive, show: true },
    {
      to: '/upload',
      label: 'Upload Dokumen',
      icon: UploadCloud,
      show: canUploadOrEdit(user?.role),
    },
    { to: '/pencarian', label: 'Pencarian Arsip', icon: FileSearch, show: true },
    {
      to: '/verifikasi',
      label: 'Verifikasi Klasifikasi',
      icon: CheckSquare,
      show: canVerifyDocument(user?.role),
    },
    {
      to: '/riwayat',
      label: 'Riwayat & Audit Log',
      icon: History,
      show: user?.role === 'admin' || user?.role === 'verifikator',
    },
    {
      to: '/pengguna',
      label: 'Manajemen Pengguna',
      icon: Users,
      show: user?.role === 'admin',
    },
    { to: '/pengaturan', label: 'Pengaturan', icon: Settings, show: true },
  ].filter((item) => item.show);

  const handleLogout = () => {
    logout();
    navigate('/login');
  };

  return (
    <div className="min-h-screen flex bg-slate-50">
      {/* Mobile overlay */}
      {sidebarOpen && (
        <div
          className="fixed inset-0 z-30 bg-slate-900/50 lg:hidden"
          onClick={() => setSidebarOpen(false)}
        />
      )}

      {/* Sidebar Hijau Tua */}
      <aside
        className={`fixed inset-y-0 left-0 z-40 w-64 bg-brand-900 text-white flex flex-col transition-transform duration-200 lg:static lg:translate-x-0 ${
          sidebarOpen ? 'translate-x-0' : '-translate-x-full'
        }`}
      >
        <div className="h-16 px-5 flex items-center justify-between border-b border-brand-800">
          <div className="flex items-center gap-2.5">
            <div className="p-1.5 bg-white/10 rounded-lg">
              <ShieldCheck className="w-6 h-6 text-emerald-300" />
            </div>
            <div>
              <p className="text-sm font-bold leading-tight tracking-wide">ARSIP PERTANAHAN</p>
              <p className="text-[11px] text-brand-200">Manajemen Dokumen Digital</p>
            </div>
          </div>
          <button
            type="button"
            onClick={() => setSidebarOpen(false)}
            className="lg:hidden text-brand-200 hover:text-white"
          >
            <X className="w-5 h-5" />
          </button>
        </div>

        <nav className="flex-1 px-3 py-4 space-y-1 overflow-y-auto">
          {navItems.map((item) => {
            const Icon = item.icon;
            const active =
              item.to === '/'
                ? location.pathname === '/'
                : location.pathname.startsWith(item.to);
            return (
              <Link
                key={item.to}
                to={item.to}
                onClick={() => setSidebarOpen(false)}
                className={`flex items-center gap-3 px-3.5 py-2.5 rounded-lg text-sm font-medium transition-colors ${
                  active
                    ? 'bg-white text-brand-900 shadow-sm'
                    : 'text-brand-100 hover:bg-brand-800 hover:text-white'
                }`}
              >
                <Icon className="w-4 h-4 shrink-0" />
                <span>{item.label}</span>
              </Link>
            );
          })}
        </nav>

        <div className="p-4 border-t border-brand-800">
          <button
            type="button"
            onClick={handleLogout}
            className="w-full flex items-center justify-center gap-2 px-3 py-2 rounded-lg text-sm font-medium bg-brand-800 hover:bg-brand-700 text-white transition-colors"
          >
            <LogOut className="w-4 h-4" />
            Keluar Sistem
          </button>
        </div>
      </aside>

      {/* Main content */}
      <div className="flex-1 flex flex-col min-w-0">
        <header className="h-16 bg-white border-b border-slate-200 px-4 lg:px-8 flex items-center justify-between sticky top-0 z-20">
          <div className="flex items-center gap-3">
            <button
              type="button"
              onClick={() => setSidebarOpen(true)}
              className="lg:hidden p-2 rounded-lg text-slate-600 hover:bg-slate-100"
            >
              <Menu className="w-5 h-5" />
            </button>
            <h1 className="text-base sm:text-lg font-semibold text-slate-800 truncate">
              Sistem Manajemen Arsip Digital Pertanahan
            </h1>
          </div>

          <div className="flex items-center gap-4">
            <button
              type="button"
              onClick={() => navigate('/verifikasi')}
              className="relative p-2 rounded-full text-slate-500 hover:bg-slate-100 hover:text-brand-700"
              title="Antrean Verifikasi"
            >
              <Bell className="w-5 h-5" />
            </button>
            <div className="flex items-center gap-3 pl-3 border-l border-slate-200">
              <div className="w-9 h-9 rounded-full bg-brand-700 text-white flex items-center justify-center font-semibold text-sm">
                {user?.name?.charAt(0).toUpperCase() ?? 'U'}
              </div>
              <div className="hidden sm:block text-left">
                <p className="text-sm font-semibold text-slate-800 leading-tight">{user?.name}</p>
                <p className="text-xs text-slate-500 uppercase tracking-wider">{user?.role}</p>
              </div>
            </div>
          </div>
        </header>

        <main className="flex-1 p-4 lg:p-8 max-w-7xl w-full mx-auto">
          <Outlet />
        </main>
      </div>
    </div>
  );
};
