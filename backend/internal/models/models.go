package models

import (
	"encoding/json"
	"time"
)

type UserWithRole struct {
	ID           int64     `json:"id"`
	RoleID       int64     `json:"role_id"`
	RoleName     string    `json:"role_name"`
	Name         string    `json:"name"`
	Email        string    `json:"email"`
	PasswordHash string    `json:"-"`
	IsActive     bool      `json:"is_active"`
	CreatedAt    time.Time `json:"created_at"`
	UpdatedAt    time.Time `json:"updated_at"`
}

type UserProfile struct {
	ID       int64  `json:"id"`
	Name     string `json:"name"`
	Email    string `json:"email"`
	Role     string `json:"role"`
	IsActive bool   `json:"is_active"`
}

type RoleItem struct {
	ID          int64   `json:"id"`
	Name        string  `json:"name"`
	Description *string `json:"description,omitempty"`
}

type LoginRequest struct {
	Email    string `json:"email"`
	Password string `json:"password"`
}

type RegisterRequest struct {
	Name     string  `json:"name"`
	Email    string  `json:"email"`
	Password string  `json:"password"`
	Role     *string `json:"role,omitempty"`
}

type UpdateUserRoleRequest struct {
	RoleID   int64 `json:"role_id"`
	IsActive *bool `json:"is_active,omitempty"`
}

type AuthResponse struct {
	Token string      `json:"token"`
	User  UserProfile `json:"user"`
}

type DocumentMetadataInput struct {
	NomorHak        *string `json:"nomor_hak,omitempty"`
	JenisHak        *string `json:"jenis_hak,omitempty"`
	NIB             *string `json:"nib,omitempty"`
	NomorSuratUkur  *string `json:"nomor_surat_ukur,omitempty"`
	TahunSuratUkur  *int16  `json:"tahun_surat_ukur,omitempty"`
	DesaKelurahan   *string `json:"desa_kelurahan,omitempty"`
	Kecamatan       *string `json:"kecamatan,omitempty"`
	KabupatenKota   *string `json:"kabupaten_kota,omitempty"`
	NamaPemegangHak *string `json:"nama_pemegang_hak,omitempty"`
	Keterangan      *string `json:"keterangan,omitempty"`
}

type DocumentListItem struct {
	ID               int64     `json:"id"`
	DocumentCode     string    `json:"document_code"`
	DocumentType     string    `json:"document_type"`
	Status           string    `json:"status"`
	CurrentVersionID *int64    `json:"current_version_id,omitempty"`
	VersionNumber    *int32    `json:"version_number,omitempty"`
	OriginalFileName *string   `json:"original_file_name,omitempty"`
	MimeType         *string   `json:"mime_type,omitempty"`
	FileSize         *int64    `json:"file_size,omitempty"`
	UploadedBy       int64     `json:"uploaded_by"`
	UploaderName     string    `json:"uploader_name"`
	NomorHak         *string   `json:"nomor_hak,omitempty"`
	JenisHak         *string   `json:"jenis_hak,omitempty"`
	NIB              *string   `json:"nib,omitempty"`
	NomorSuratUkur   *string   `json:"nomor_surat_ukur,omitempty"`
	TahunSuratUkur   *int16    `json:"tahun_surat_ukur,omitempty"`
	DesaKelurahan    *string   `json:"desa_kelurahan,omitempty"`
	Kecamatan        *string   `json:"kecamatan,omitempty"`
	KabupatenKota    *string   `json:"kabupaten_kota,omitempty"`
	NamaPemegangHak  *string   `json:"nama_pemegang_hak,omitempty"`
	Keterangan       *string   `json:"keterangan,omitempty"`
	ConfidenceScore  *float64  `json:"confidence_score,omitempty"`
	CreatedAt        time.Time `json:"created_at"`
	UpdatedAt        time.Time `json:"updated_at"`
}

type DocumentVersionItem struct {
	ID               int64           `json:"id"`
	DocumentID       int64           `json:"document_id"`
	VersionNumber    int32           `json:"version_number"`
	StoredFileName   string          `json:"stored_file_name"`
	OriginalFileName string          `json:"original_file_name"`
	FilePath         string          `json:"file_path"`
	MimeType         string          `json:"mime_type"`
	FileSize         int64           `json:"file_size"`
	SHA256Hash       string          `json:"sha256_hash"`
	MetadataSnapshot json.RawMessage `json:"metadata_snapshot,omitempty"`
	ChangeNote       *string         `json:"change_note,omitempty"`
	CreatedBy        int64           `json:"created_by"`
	CreatorName      string          `json:"creator_name"`
	CreatedAt        time.Time       `json:"created_at"`
}

type DocumentSearchQuery struct {
	Q               string
	NomorHak        string
	NIB             string
	NomorSuratUkur  string
	NamaPemegangHak string
	DocumentType    string
	JenisHak        string
	Tahun           *int16
	DesaKelurahan   string
	Kecamatan       string
	Status          string
	Page            int64
	PerPage         int64
}

type PaginatedResponse[T any] struct {
	Items      []T   `json:"items"`
	Total      int64 `json:"total"`
	Page       int64 `json:"page"`
	PerPage    int64 `json:"per_page"`
	TotalPages int64 `json:"total_pages"`
}

type UploadDocumentResult struct {
	DocumentID        int64   `json:"document_id"`
	DocumentCode      string  `json:"document_code"`
	OriginalFileName  string  `json:"original_file_name"`
	PredictedType     string  `json:"predicted_type"`
	ConfidenceScore   float64 `json:"confidence_score"`
	Status            string  `json:"status"`
	NeedsVerification bool    `json:"needs_verification"`
}

type ClassificationQueueItem struct {
	ClassificationID  int64           `json:"classification_id"`
	DocumentID        int64           `json:"document_id"`
	DocumentCode      string          `json:"document_code"`
	VersionID         int64           `json:"version_id"`
	OriginalFileName  string          `json:"original_file_name"`
	MimeType          string          `json:"mime_type"`
	OCRText           *string         `json:"ocr_text,omitempty"`
	ExtractedEntities json.RawMessage `json:"extracted_entities,omitempty"`
	PredictedType     string          `json:"predicted_type"`
	ConfidenceScore   float64         `json:"confidence_score"`
	ClassifierEngine  string          `json:"classifier_engine"`
	NeedsVerification bool            `json:"needs_verification"`
	Status            string          `json:"status"`
	CreatedAt         time.Time       `json:"created_at"`
}

type VerifyClassificationRequest struct {
	IsApproved    bool    `json:"is_approved"`
	CorrectedType string  `json:"corrected_type"`
	Notes         *string `json:"notes,omitempty"`
}

type AuditLogItem struct {
	ID         int64           `json:"id"`
	UserID     *int64          `json:"user_id,omitempty"`
	UserName   *string         `json:"user_name,omitempty"`
	UserEmail  *string         `json:"user_email,omitempty"`
	Action     string          `json:"action"`
	EntityType string          `json:"entity_type"`
	EntityID   *int64          `json:"entity_id,omitempty"`
	OldValues  json.RawMessage `json:"old_values,omitempty"`
	NewValues  json.RawMessage `json:"new_values,omitempty"`
	IPAddress  *string         `json:"ip_address,omitempty"`
	UserAgent  *string         `json:"user_agent,omitempty"`
	CreatedAt  time.Time       `json:"created_at"`
}

type TypeYearStat struct {
	Year       int32 `json:"year"`
	SuratUkur  int64 `json:"surat_ukur"`
	GambarUkur int64 `json:"gambar_ukur"`
	Lainnya    int64 `json:"lainnya"`
}

type RecentUploadStat struct {
	ID               int64     `json:"id"`
	DocumentCode     string    `json:"document_code"`
	DocumentType     string    `json:"document_type"`
	Status           string    `json:"status"`
	OriginalFileName *string   `json:"original_file_name,omitempty"`
	UploaderName     string    `json:"uploader_name"`
	CreatedAt        time.Time `json:"created_at"`
}

type UserActivityStat struct {
	UserName     string `json:"user_name"`
	RoleName     string `json:"role_name"`
	TotalActions int64  `json:"total_actions"`
}

type DashboardStatistics struct {
	TotalDocuments      int64              `json:"total_documents"`
	TotalSuratUkur      int64              `json:"total_surat_ukur"`
	TotalGambarUkur     int64              `json:"total_gambar_ukur"`
	PendingVerification int64              `json:"pending_verification"`
	DocumentsByTypeYear []TypeYearStat     `json:"documents_by_type_year"`
	RecentUploads       []RecentUploadStat `json:"recent_uploads"`
	UserActivityStats   []UserActivityStat `json:"user_activity_stats"`
}
