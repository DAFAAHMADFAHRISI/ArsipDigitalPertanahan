import React, { useEffect, useState } from 'react';
import { UserPlus } from 'lucide-react';
import { userService } from '../services/api';
import type { RoleItem, UserWithRole } from '../types';
import { useToast } from '../hooks/useToast';
import { LoadingSpinner } from '../components/EmptyState';

export const UsersPage: React.FC = () => {
  const { showToast } = useToast();
  const [users, setUsers] = useState<UserWithRole[]>([]);
  const [roles, setRoles] = useState<RoleItem[]>([]);
  const [loading, setLoading] = useState(true);

  const [name, setName] = useState('');
  const [email, setEmail] = useState('');
  const [password, setPassword] = useState('');
  const [role, setRole] = useState('petugas');
  const [creating, setCreating] = useState(false);

  const loadData = async () => {
    setLoading(true);
    try {
      const [u, r] = await Promise.all([userService.list(), userService.listRoles()]);
      setUsers(u);
      setRoles(r);
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => {
    void loadData();
  }, []);

  const handleCreateUser = async (e: React.FormEvent) => {
    e.preventDefault();
    setCreating(true);
    try {
      await userService.create({ name, email, password, role });
      showToast('Pengguna baru berhasil ditambahkan.', 'success');
      setName('');
      setEmail('');
      setPassword('');
      await loadData();
    } catch (err: unknown) {
      const msg =
        (err as { response?: { data?: { message?: string } } })?.response?.data?.message ||
        'Gagal menambah pengguna.';
      showToast(msg, 'error');
    } finally {
      setCreating(false);
    }
  };

  const handleRoleChange = async (userId: number, roleId: number, isActive: boolean) => {
    try {
      await userService.updateRole(userId, { role_id: roleId, is_active: isActive });
      showToast('Role pengguna berhasil diperbarui.', 'success');
      await loadData();
    } catch {
      showToast('Gagal memperbarui pengguna.', 'error');
    }
  };

  if (loading) return <LoadingSpinner />;

  return (
    <div className="space-y-6">
      <div>
        <h2 className="text-2xl font-bold text-slate-900">Manajemen Pengguna & RBAC</h2>
        <p className="text-sm text-slate-500 mt-1">
          Kelola akun petugas, verifikator, admin, dan hak akses pengguna.
        </p>
      </div>

      <form
        onSubmit={handleCreateUser}
        className="bg-white rounded-xl border border-slate-200 p-5 shadow-sm"
      >
        <h3 className="text-sm font-semibold text-slate-800 mb-3 flex items-center gap-2">
          <UserPlus className="w-4 h-4 text-brand-700" />
          Tambah Pengguna Baru
        </h3>
        <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-5 gap-3">
          <input
            type="text"
            required
            placeholder="Nama lengkap"
            value={name}
            onChange={(e) => setName(e.target.value)}
            className="px-3 py-2 border border-slate-300 rounded-lg text-sm"
          />
          <input
            type="email"
            required
            placeholder="Email"
            value={email}
            onChange={(e) => setEmail(e.target.value)}
            className="px-3 py-2 border border-slate-300 rounded-lg text-sm"
          />
          <input
            type="password"
            required
            minLength={8}
            placeholder="Password (min. 8)"
            value={password}
            onChange={(e) => setPassword(e.target.value)}
            className="px-3 py-2 border border-slate-300 rounded-lg text-sm"
          />
          <select
            value={role}
            onChange={(e) => setRole(e.target.value)}
            className="px-3 py-2 border border-slate-300 rounded-lg text-sm bg-white"
          >
            {roles.map((r) => (
              <option key={r.id} value={r.name}>
                {r.name.toUpperCase()}
              </option>
            ))}
          </select>
          <button
            type="submit"
            disabled={creating}
            className="px-4 py-2 bg-brand-700 hover:bg-brand-800 text-white text-sm font-semibold rounded-lg"
          >
            {creating ? 'Menyimpan...' : 'Tambah Akun'}
          </button>
        </div>
      </form>

      <div className="bg-white rounded-xl border border-slate-200 shadow-sm overflow-x-auto">
        <table className="w-full text-sm text-left">
          <thead className="bg-slate-50 text-slate-600 border-b border-slate-200">
            <tr>
              <th className="py-3 px-4 font-semibold">Nama</th>
              <th className="py-3 px-4 font-semibold">Email</th>
              <th className="py-3 px-4 font-semibold">Role</th>
              <th className="py-3 px-4 font-semibold">Status</th>
            </tr>
          </thead>
          <tbody className="divide-y divide-slate-100">
            {users.map((u) => (
              <tr key={u.id} className="hover:bg-slate-50">
                <td className="py-3 px-4 font-medium text-slate-900">{u.name}</td>
                <td className="py-3 px-4 text-slate-600">{u.email}</td>
                <td className="py-3 px-4">
                  <select
                    value={u.role_id}
                    onChange={(e) => handleRoleChange(u.id, Number(e.target.value), u.is_active)}
                    className="px-2.5 py-1.5 border border-slate-300 rounded-md text-xs bg-white uppercase font-semibold"
                  >
                    {roles.map((r) => (
                      <option key={r.id} value={r.id}>
                        {r.name}
                      </option>
                    ))}
                  </select>
                </td>
                <td className="py-3 px-4">
                  <button
                    type="button"
                    onClick={() => handleRoleChange(u.id, u.role_id, !u.is_active)}
                    className={`px-2.5 py-1 rounded-full text-xs font-semibold border ${
                      u.is_active
                        ? 'bg-emerald-50 text-emerald-700 border-emerald-200'
                        : 'bg-rose-50 text-rose-700 border-rose-200'
                    }`}
                  >
                    {u.is_active ? 'Aktif' : 'Nonaktif'}
                  </button>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </div>
  );
};
