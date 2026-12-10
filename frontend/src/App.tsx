import React from 'react';
import { BrowserRouter, Navigate, Route, Routes } from 'react-router-dom';
import { AuthProvider } from './hooks/useAuth';
import { ToastProvider } from './hooks/useToast';
import { DashboardLayout } from './layouts/DashboardLayout';
import { ProtectedRoute } from './routes/ProtectedRoute';
import { LoginPage } from './pages/LoginPage';
import { DashboardPage } from './pages/DashboardPage';
import { ArsipPage } from './pages/ArsipPage';
import { UploadPage } from './pages/UploadPage';
import { SearchPage } from './pages/SearchPage';
import { PreviewPage } from './pages/PreviewPage';
import { VerificationPage } from './pages/VerificationPage';
import { HistoryPage } from './pages/HistoryPage';
import { UsersPage } from './pages/UsersPage';
import { SettingsPage } from './pages/SettingsPage';

export const App: React.FC = () => {
  return (
    <ToastProvider>
      <AuthProvider>
        <BrowserRouter>
          <Routes>
            <Route path="/login" element={<LoginPage />} />

            <Route
              path="/"
              element={
                <ProtectedRoute>
                  <DashboardLayout />
                </ProtectedRoute>
              }
            >
              <Route index element={<DashboardPage />} />
              <Route path="arsip" element={<ArsipPage />} />
              <Route path="arsip/:id" element={<PreviewPage />} />
              <Route
                path="upload"
                element={
                  <ProtectedRoute allowedRoles={['admin', 'petugas']}>
                    <UploadPage />
                  </ProtectedRoute>
                }
              />
              <Route path="pencarian" element={<SearchPage />} />
              <Route
                path="verifikasi"
                element={
                  <ProtectedRoute allowedRoles={['admin', 'verifikator']}>
                    <VerificationPage />
                  </ProtectedRoute>
                }
              />
              <Route
                path="riwayat"
                element={
                  <ProtectedRoute allowedRoles={['admin', 'verifikator']}>
                    <HistoryPage />
                  </ProtectedRoute>
                }
              />
              <Route
                path="pengguna"
                element={
                  <ProtectedRoute allowedRoles={['admin']}>
                    <UsersPage />
                  </ProtectedRoute>
                }
              />
              <Route path="pengaturan" element={<SettingsPage />} />
            </Route>

            <Route path="*" element={<Navigate to="/" replace />} />
          </Routes>
        </BrowserRouter>
      </AuthProvider>
    </ToastProvider>
  );
};

export default App;
