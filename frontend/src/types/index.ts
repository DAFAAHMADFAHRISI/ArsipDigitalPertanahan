export type UserRole = 'admin' | 'petugas' | 'verifikator' | 'pengguna';

export type DocumentType = 'SURAT_UKUR' | 'GAMBAR_UKUR' | 'LAINNYA';

export type DocumentStatus =
  | 'PENDING_OCR'
  | 'PENDING_VERIFICATION'
  | 'VERIFIED'
  | 'REJECTED';

export interface UserProfile {
  id: number;
  name: string;
  email: string;
  role: UserRole;
  is_active: boolean;
}

export interface UserWithRole extends UserProfile {
  role_id: number;
  role_name: UserRole;
  created_at: string;
  updated_at: string;
}

export interface RoleItem {
  id: number;
  name: UserRole;
  description?: string;
}

export interface ApiResponse<T> {
  success: boolean;
  message: string;
  data: T;
}

export interface PaginatedResponse<T> {
  items: T[];
  total: number;
  page: number;
  per_page: number;
  total_pages: number;
}

export interface DocumentMetadataInput {
  nomor_hak?: string;
  jenis_hak?: string;
  nib?: string;
  nomor_surat_ukur?: string;
  tahun_surat_ukur?: number;
  desa_kelurahan?: string;
  kecamatan?: string;
  kabupaten_kota?: string;
  nama_pemegang_hak?: string;
  keterangan?: string;
}

export interface DocumentListItem {
  id: number;
  document_code: string;
  document_type: DocumentType;
  status: DocumentStatus;
  current_version_id?: number;
  version_number?: number;
  original_file_name?: string;
  mime_type?: string;
  file_size?: number;
  uploaded_by: number;
  uploader_name: string;
  nomor_hak?: string;
  jenis_hak?: string;
  nib?: string;
  nomor_surat_ukur?: string;
  tahun_surat_ukur?: number;
  desa_kelurahan?: string;
  kecamatan?: string;
  kabupaten_kota?: string;
  nama_pemegang_hak?: string;
  keterangan?: string;
  confidence_score?: number;
  created_at: string;
  updated_at: string;
}

export interface DocumentVersionItem {
  id: number;
  document_id: number;
  version_number: number;
  stored_file_name: string;
  original_file_name: string;
  file_path: string;
  mime_type: string;
  file_size: number;
  sha256_hash: string;
  metadata_snapshot?: DocumentMetadataInput;
  change_note?: string;
  created_by: number;
  creator_name: string;
  created_at: string;
}

export interface UploadDocumentResult {
  document_id: number;
  document_code: string;
  original_file_name: string;
  predicted_type: DocumentType;
  confidence_score: number;
  status: DocumentStatus;
  needs_verification: boolean;
}

export interface ClassificationQueueItem {
  classification_id: number;
  document_id: number;
  document_code: string;
  version_id: number;
  original_file_name: string;
  mime_type: string;
  ocr_text?: string;
  extracted_entities?: Record<string, unknown>;
  predicted_type: DocumentType;
  confidence_score: number;
  classifier_engine: string;
  needs_verification: boolean;
  status: string;
  created_at: string;
}

export interface AuditLogItem {
  id: number;
  user_id?: number;
  user_name?: string;
  user_email?: string;
  action: string;
  entity_type: string;
  entity_id?: number;
  old_values?: Record<string, unknown>;
  new_values?: Record<string, unknown>;
  created_at: string;
}

export interface DashboardStatistics {
  total_documents: number;
  total_surat_ukur: number;
  total_gambar_ukur: number;
  pending_verification: number;
  documents_by_type_year: {
    year: number;
    surat_ukur: number;
    gambar_ukur: number;
    lainnya: number;
  }[];
  recent_uploads: {
    id: number;
    document_code: string;
    document_type: DocumentType;
    status: DocumentStatus;
    original_file_name?: string;
    uploader_name: string;
    created_at: string;
  }[];
  user_activity_stats: {
    user_name: string;
    role_name: string;
    total_actions: number;
  }[];
}
