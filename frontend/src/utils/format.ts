import type { DocumentStatus, DocumentType, UserRole } from '../types';

export function formatBytes(bytes?: number): string {
  if (!bytes || bytes === 0) return '0 B';
  const units = ['B', 'KB', 'MB', 'GB'];
  const i = Math.floor(Math.log(bytes) / Math.log(1024));
  return `${(bytes / Math.pow(1024, i)).toFixed(1)} ${units[i]}`;
}

export function formatDateTime(iso?: string): string {
  if (!iso) return '-';
  return new Intl.DateTimeFormat('id-ID', {
    dateStyle: 'medium',
    timeStyle: 'short',
  }).format(new Date(iso));
}

export function formatDocumentType(type: DocumentType | string): string {
  switch (type) {
    case 'SURAT_UKUR':
      return 'Surat Ukur';
    case 'GAMBAR_UKUR':
      return 'Gambar Ukur';
    default:
      return 'Dokumen Lainnya';
  }
}

export function formatStatus(status: DocumentStatus | string): {
  label: string;
  badgeClass: string;
} {
  switch (status) {
    case 'VERIFIED':
      return { label: 'Terverifikasi', badgeClass: 'bg-emerald-100 text-emerald-800 border-emerald-200' };
    case 'PENDING_VERIFICATION':
      return { label: 'Menunggu Verifikasi', badgeClass: 'bg-amber-100 text-amber-800 border-amber-200' };
    case 'PENDING_OCR':
      return { label: 'Proses OCR', badgeClass: 'bg-sky-100 text-sky-800 border-sky-200' };
    case 'REJECTED':
      return { label: 'Ditolak', badgeClass: 'bg-rose-100 text-rose-800 border-rose-200' };
    default:
      return { label: status, badgeClass: 'bg-slate-100 text-slate-700 border-slate-200' };
  }
}

export function canDownloadDocument(role?: UserRole): boolean {
  return role === 'admin' || role === 'petugas' || role === 'verifikator';
}

export function canUploadOrEdit(role?: UserRole): boolean {
  return role === 'admin' || role === 'petugas';
}

export function canVerifyDocument(role?: UserRole): boolean {
  return role === 'admin' || role === 'verifikator';
}
