import React from 'react';
import { FolderOpen } from 'lucide-react';

interface EmptyStateProps {
  title: string;
  description: string;
  action?: React.ReactNode;
}

export const EmptyState: React.FC<EmptyStateProps> = ({ title, description, action }) => (
  <div className="flex flex-col items-center justify-center py-14 px-6 text-center bg-white rounded-xl border border-dashed border-slate-300">
    <div className="p-3.5 rounded-full bg-slate-100 text-slate-500 mb-3">
      <FolderOpen className="w-7 h-7" />
    </div>
    <h3 className="text-base font-semibold text-slate-900">{title}</h3>
    <p className="text-sm text-slate-500 mt-1 max-w-md">{description}</p>
    {action && <div className="mt-5">{action}</div>}
  </div>
);

export const LoadingSpinner: React.FC<{ label?: string }> = ({ label = 'Memuat data...' }) => (
  <div className="flex flex-col items-center justify-center py-16 text-slate-500 gap-3">
    <div className="w-8 h-8 border-4 border-brand-200 border-t-brand-700 rounded-full animate-spin" />
    <span className="text-sm font-medium">{label}</span>
  </div>
);
