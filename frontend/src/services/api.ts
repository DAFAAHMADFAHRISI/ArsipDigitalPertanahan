import axios from 'axios';
import type {
  ApiResponse,
  AuditLogItem,
  ClassificationQueueItem,
  DashboardStatistics,
  DocumentListItem,
  DocumentMetadataInput,
  DocumentVersionItem,
  PaginatedResponse,
  RoleItem,
  UploadDocumentResult,
  UserProfile,
  UserWithRole,
} from '../types';

const baseURL = import.meta.env.VITE_API_BASE_URL || '/api/v1';

export const api = axios.create({
  baseURL,
  headers: {
    'Content-Type': 'application/json',
  },
});

api.interceptors.request.use((config) => {
  const token = localStorage.getItem('arsip_token');
  if (token) {
    config.headers.Authorization = `Bearer ${token}`;
  }
  return config;
});

api.interceptors.response.use(
  (response) => response,
  (error) => {
    if (error.response?.status === 401) {
      localStorage.removeItem('arsip_token');
      localStorage.removeItem('arsip_user');
      if (!window.location.pathname.includes('/login')) {
        window.location.href = '/login';
      }
    }
    return Promise.reject(error);
  }
);

export const authService = {
  login: async (email: string, password: string) => {
    const { data } = await api.post<ApiResponse<{ token: string; user: UserProfile }>>(
      '/auth/login',
      { email, password }
    );
    return data.data;
  },
  register: async (name: string, email: string, password: string) => {
    const { data } = await api.post<ApiResponse<UserProfile>>('/auth/register', {
      name,
      email,
      password,
    });
    return data.data;
  },
  me: async () => {
    const { data } = await api.get<ApiResponse<UserProfile>>('/auth/me');
    return data.data;
  },
};

export const dashboardService = {
  getStatistics: async () => {
    const { data } = await api.get<ApiResponse<DashboardStatistics>>('/dashboard/statistics');
    return data.data;
  },
};

export const documentService = {
  list: async (params: Record<string, string | number | undefined>) => {
    const { data } = await api.get<ApiResponse<PaginatedResponse<DocumentListItem>>>(
      '/documents',
      { params }
    );
    return data.data;
  },
  getById: async (id: number) => {
    const { data } = await api.get<ApiResponse<DocumentListItem>>(`/documents/${id}`);
    return data.data;
  },
  upload: async (files: File[], metadata: DocumentMetadataInput) => {
    const formData = new FormData();
    files.forEach((file) => formData.append('files', file));
    formData.append('metadata', JSON.stringify(metadata));

    const { data } = await api.post<ApiResponse<UploadDocumentResult[]>>(
      '/documents/upload',
      formData,
      { headers: { 'Content-Type': 'multipart/form-data' } }
    );
    return data.data;
  },
  updateMetadata: async (id: number, metadata: DocumentMetadataInput) => {
    const { data } = await api.put<ApiResponse<DocumentListItem>>(
      `/documents/${id}/metadata`,
      metadata
    );
    return data.data;
  },
  fetchPreviewBlob: async (id: number, download = false) => {
    const { data } = await api.get(`/documents/${id}/preview`, {
      params: download ? { download: 'true' } : undefined,
      responseType: 'blob',
    });
    return data as Blob;
  },
  listVersions: async (id: number) => {
    const { data } = await api.get<ApiResponse<DocumentVersionItem[]>>(
      `/documents/${id}/versions`
    );
    return data.data;
  },
  uploadVersion: async (id: number, file: File, changeNote: string) => {
    const formData = new FormData();
    formData.append('file', file);
    if (changeNote.trim()) {
      formData.append('change_note', changeNote);
    }
    const { data } = await api.post<ApiResponse<{ version_id: number }>>(
      `/documents/${id}/versions`,
      formData,
      { headers: { 'Content-Type': 'multipart/form-data' } }
    );
    return data.data;
  },
  restoreVersion: async (id: number, versionId: number) => {
    const { data } = await api.post<ApiResponse<{ new_version_id: number }>>(
      `/documents/${id}/restore/${versionId}`
    );
    return data.data;
  },
};

export const classificationService = {
  listPending: async () => {
    const { data } = await api.get<ApiResponse<ClassificationQueueItem[]>>(
      '/classifications/pending'
    );
    return data.data;
  },
  verify: async (
    classificationId: number,
    payload: { is_approved: boolean; corrected_type: string; notes?: string }
  ) => {
    const { data } = await api.post<ApiResponse<unknown>>(
      `/classifications/${classificationId}/verify`,
      payload
    );
    return data;
  },
};

export const userService = {
  list: async () => {
    const { data } = await api.get<ApiResponse<UserWithRole[]>>('/users');
    return data.data;
  },
  listRoles: async () => {
    const { data } = await api.get<ApiResponse<RoleItem[]>>('/roles');
    return data.data;
  },
  create: async (payload: { name: string; email: string; password: string; role: string }) => {
    const { data } = await api.post<ApiResponse<UserProfile>>('/users', payload);
    return data.data;
  },
  updateRole: async (id: number, payload: { role_id: number; is_active?: boolean }) => {
    const { data } = await api.patch<ApiResponse<UserWithRole>>(`/users/${id}/role`, payload);
    return data.data;
  },
};

export const auditService = {
  list: async (page = 1, perPage = 20) => {
    const { data } = await api.get<ApiResponse<PaginatedResponse<AuditLogItem>>>('/audit-logs', {
      params: { page, per_page: perPage },
    });
    return data.data;
  },
};
