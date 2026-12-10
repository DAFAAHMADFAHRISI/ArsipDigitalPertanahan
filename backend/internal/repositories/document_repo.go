package repositories

import (
	"context"
	"encoding/json"
	"errors"
	"fmt"
	"strings"

	"arsip-pertanahan-backend/internal/models"

	"github.com/jackc/pgx/v5"
	"github.com/jackc/pgx/v5/pgxpool"
)

func FindDuplicateBySHA256(ctx context.Context, pool *pgxpool.Pool, sha256Hex string) (*int64, error) {
	var docID int64
	err := pool.QueryRow(ctx, `SELECT document_id FROM document_versions WHERE sha256_hash = $1 LIMIT 1`, sha256Hex).Scan(&docID)
	if errors.Is(err, pgx.ErrNoRows) {
		return nil, nil
	}
	if err != nil {
		return nil, err
	}
	return &docID, nil
}

func CreateDocumentTx(ctx context.Context, tx pgx.Tx, code, docType, status string, uploadedBy int64) (int64, error) {
	var id int64
	err := tx.QueryRow(ctx, `
		INSERT INTO documents (document_code, document_type, status, uploaded_by)
		VALUES ($1, $2::public.document_type_enum, $3::public.document_status_enum, $4)
		RETURNING id
	`, code, docType, status, uploadedBy).Scan(&id)
	return id, err
}

func CreateVersionTx(
	ctx context.Context,
	tx pgx.Tx,
	documentID int64,
	versionNumber int32,
	storedName, originalName, filePath, mimeType string,
	fileSize int64,
	sha256Hex string,
	snapshot any,
	changeNote *string,
	createdBy int64,
) (int64, error) {
	var snapStr *string
	if snapshot != nil {
		b, _ := json.Marshal(snapshot)
		s := string(b)
		snapStr = &s
	}

	var id int64
	err := tx.QueryRow(ctx, `
		INSERT INTO document_versions
			(document_id, version_number, stored_file_name, original_file_name,
			 file_path, mime_type, file_size, sha256_hash, metadata_snapshot, change_note, created_by)
		VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
		RETURNING id
	`, documentID, versionNumber, storedName, originalName, filePath, mimeType, fileSize, sha256Hex, snapStr, changeNote, createdBy).Scan(&id)
	return id, err
}

func UpdateDocumentCurrentVersionTx(ctx context.Context, tx pgx.Tx, documentID, versionID int64) error {
	_, err := tx.Exec(ctx, `UPDATE documents SET current_version_id = $1 WHERE id = $2`, versionID, documentID)
	return err
}

func UpsertMetadataTx(ctx context.Context, tx pgx.Tx, documentID int64, m models.DocumentMetadataInput) error {
	_, err := tx.Exec(ctx, `
		INSERT INTO document_metadata
			(document_id, nomor_hak, jenis_hak, nib, nomor_surat_ukur, tahun_surat_ukur,
			 desa_kelurahan, kecamatan, kabupaten_kota, nama_pemegang_hak, keterangan)
		VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
		ON CONFLICT (document_id) DO UPDATE SET
			nomor_hak = EXCLUDED.nomor_hak,
			jenis_hak = EXCLUDED.jenis_hak,
			nib = EXCLUDED.nib,
			nomor_surat_ukur = EXCLUDED.nomor_surat_ukur,
			tahun_surat_ukur = EXCLUDED.tahun_surat_ukur,
			desa_kelurahan = EXCLUDED.desa_kelurahan,
			kecamatan = EXCLUDED.kecamatan,
			kabupaten_kota = EXCLUDED.kabupaten_kota,
			nama_pemegang_hak = EXCLUDED.nama_pemegang_hak,
			keterangan = EXCLUDED.keterangan
	`, documentID, m.NomorHak, m.JenisHak, m.NIB, m.NomorSuratUkur, m.TahunSuratUkur,
		m.DesaKelurahan, m.Kecamatan, m.KabupatenKota, m.NamaPemegangHak, m.Keterangan)
	return err
}

func SearchDocuments(ctx context.Context, pool *pgxpool.Pool, q models.DocumentSearchQuery) ([]models.DocumentListItem, int64, error) {
	where, args := buildWhere(q)

	var total int64
	countSQL := "SELECT COUNT(*) FROM documents d LEFT JOIN document_metadata dm ON dm.document_id = d.id WHERE 1=1" + where
	if err := pool.QueryRow(ctx, countSQL, args...).Scan(&total); err != nil {
		return nil, 0, err
	}

	limit := q.PerPage
	if limit <= 0 || limit > 100 {
		limit = 10
	}
	page := q.Page
	if page <= 0 {
		page = 1
	}
	offset := (page - 1) * limit

	idx := len(args) + 1
	listSQL := fmt.Sprintf(`
		SELECT d.id, d.document_code, d.document_type::TEXT, d.status::TEXT, d.current_version_id,
		       dv.version_number, dv.original_file_name, dv.mime_type, dv.file_size,
		       d.uploaded_by, u.name AS uploader_name,
		       dm.nomor_hak, dm.jenis_hak, dm.nib, dm.nomor_surat_ukur, dm.tahun_surat_ukur,
		       dm.desa_kelurahan, dm.kecamatan, dm.kabupaten_kota, dm.nama_pemegang_hak, dm.keterangan,
		       c.confidence_score::DOUBLE PRECISION, d.created_at, d.updated_at
		FROM documents d
		INNER JOIN users u ON u.id = d.uploaded_by
		LEFT JOIN document_versions dv ON dv.id = d.current_version_id
		LEFT JOIN document_metadata dm ON dm.document_id = d.id
		LEFT JOIN classifications c ON c.document_id = d.id AND c.version_id = d.current_version_id
		WHERE 1=1 %s
		ORDER BY d.created_at DESC
		LIMIT $%d OFFSET $%d
	`, where, idx, idx+1)

	args = append(args, limit, offset)
	rows, err := pool.Query(ctx, listSQL, args...)
	if err != nil {
		return nil, 0, err
	}
	defer rows.Close()

	items := make([]models.DocumentListItem, 0)
	for rows.Next() {
		var d models.DocumentListItem
		if err := rows.Scan(
			&d.ID, &d.DocumentCode, &d.DocumentType, &d.Status, &d.CurrentVersionID,
			&d.VersionNumber, &d.OriginalFileName, &d.MimeType, &d.FileSize,
			&d.UploadedBy, &d.UploaderName,
			&d.NomorHak, &d.JenisHak, &d.NIB, &d.NomorSuratUkur, &d.TahunSuratUkur,
			&d.DesaKelurahan, &d.Kecamatan, &d.KabupatenKota, &d.NamaPemegangHak, &d.Keterangan,
			&d.ConfidenceScore, &d.CreatedAt, &d.UpdatedAt,
		); err != nil {
			return nil, 0, err
		}
		items = append(items, d)
	}
	return items, total, rows.Err()
}

func buildWhere(q models.DocumentSearchQuery) (string, []any) {
	var sb strings.Builder
	args := make([]any, 0)
	argIdx := 1

	addLike := func(col, val string) {
		sb.WriteString(fmt.Sprintf(" AND %s ILIKE $%d", col, argIdx))
		args = append(args, "%"+val+"%")
		argIdx++
	}

	if v := strings.TrimSpace(q.Q); v != "" {
		sb.WriteString(fmt.Sprintf(
			" AND (d.document_code ILIKE $%d OR dm.nomor_hak ILIKE $%d OR dm.nib ILIKE $%d OR dm.nomor_surat_ukur ILIKE $%d OR dm.nama_pemegang_hak ILIKE $%d)",
			argIdx, argIdx, argIdx, argIdx, argIdx,
		))
		args = append(args, "%"+v+"%")
		argIdx++
	}
	if v := strings.TrimSpace(q.NomorHak); v != "" {
		addLike("dm.nomor_hak", v)
	}
	if v := strings.TrimSpace(q.NIB); v != "" {
		addLike("dm.nib", v)
	}
	if v := strings.TrimSpace(q.NomorSuratUkur); v != "" {
		addLike("dm.nomor_surat_ukur", v)
	}
	if v := strings.TrimSpace(q.NamaPemegangHak); v != "" {
		addLike("dm.nama_pemegang_hak", v)
	}
	if v := strings.TrimSpace(q.DocumentType); v != "" {
		sb.WriteString(fmt.Sprintf(" AND d.document_type::TEXT = $%d", argIdx))
		args = append(args, v)
		argIdx++
	}
	if v := strings.TrimSpace(q.JenisHak); v != "" {
		sb.WriteString(fmt.Sprintf(" AND dm.jenis_hak = $%d", argIdx))
		args = append(args, v)
		argIdx++
	}
	if q.Tahun != nil {
		sb.WriteString(fmt.Sprintf(" AND dm.tahun_surat_ukur = $%d", argIdx))
		args = append(args, *q.Tahun)
		argIdx++
	}
	if v := strings.TrimSpace(q.DesaKelurahan); v != "" {
		addLike("dm.desa_kelurahan", v)
	}
	if v := strings.TrimSpace(q.Kecamatan); v != "" {
		addLike("dm.kecamatan", v)
	}
	if v := strings.TrimSpace(q.Status); v != "" {
		sb.WriteString(fmt.Sprintf(" AND d.status::TEXT = $%d", argIdx))
		args = append(args, v)
		argIdx++
	}

	return sb.String(), args
}

func GetDocumentByID(ctx context.Context, pool *pgxpool.Pool, id int64) (*models.DocumentListItem, error) {
	var d models.DocumentListItem
	err := pool.QueryRow(ctx, `
		SELECT d.id, d.document_code, d.document_type::TEXT, d.status::TEXT, d.current_version_id,
		       dv.version_number, dv.original_file_name, dv.mime_type, dv.file_size,
		       d.uploaded_by, u.name AS uploader_name,
		       dm.nomor_hak, dm.jenis_hak, dm.nib, dm.nomor_surat_ukur, dm.tahun_surat_ukur,
		       dm.desa_kelurahan, dm.kecamatan, dm.kabupaten_kota, dm.nama_pemegang_hak, dm.keterangan,
		       c.confidence_score::DOUBLE PRECISION, d.created_at, d.updated_at
		FROM documents d
		INNER JOIN users u ON u.id = d.uploaded_by
		LEFT JOIN document_versions dv ON dv.id = d.current_version_id
		LEFT JOIN document_metadata dm ON dm.document_id = d.id
		LEFT JOIN classifications c ON c.document_id = d.id AND c.version_id = d.current_version_id
		WHERE d.id = $1
		LIMIT 1
	`, id).Scan(
		&d.ID, &d.DocumentCode, &d.DocumentType, &d.Status, &d.CurrentVersionID,
		&d.VersionNumber, &d.OriginalFileName, &d.MimeType, &d.FileSize,
		&d.UploadedBy, &d.UploaderName,
		&d.NomorHak, &d.JenisHak, &d.NIB, &d.NomorSuratUkur, &d.TahunSuratUkur,
		&d.DesaKelurahan, &d.Kecamatan, &d.KabupatenKota, &d.NamaPemegangHak, &d.Keterangan,
		&d.ConfidenceScore, &d.CreatedAt, &d.UpdatedAt,
	)
	if errors.Is(err, pgx.ErrNoRows) {
		return nil, nil
	}
	if err != nil {
		return nil, err
	}
	return &d, nil
}

func ListDocumentVersions(ctx context.Context, pool *pgxpool.Pool, documentID int64) ([]models.DocumentVersionItem, error) {
	rows, err := pool.Query(ctx, `
		SELECT dv.id, dv.document_id, dv.version_number, dv.stored_file_name,
		       dv.original_file_name, dv.file_path, dv.mime_type, dv.file_size,
		       dv.sha256_hash, dv.metadata_snapshot, dv.change_note, dv.created_by,
		       u.name AS creator_name, dv.created_at
		FROM document_versions dv
		INNER JOIN users u ON u.id = dv.created_by
		WHERE dv.document_id = $1
		ORDER BY dv.version_number DESC
	`, documentID)
	if err != nil {
		return nil, err
	}
	defer rows.Close()

	versions := make([]models.DocumentVersionItem, 0)
	for rows.Next() {
		var v models.DocumentVersionItem
		if err := rows.Scan(
			&v.ID, &v.DocumentID, &v.VersionNumber, &v.StoredFileName,
			&v.OriginalFileName, &v.FilePath, &v.MimeType, &v.FileSize,
			&v.SHA256Hash, &v.MetadataSnapshot, &v.ChangeNote, &v.CreatedBy,
			&v.CreatorName, &v.CreatedAt,
		); err != nil {
			return nil, err
		}
		versions = append(versions, v)
	}
	return versions, rows.Err()
}

func GetVersionByID(ctx context.Context, pool *pgxpool.Pool, documentID, versionID int64) (*models.DocumentVersionItem, error) {
	var v models.DocumentVersionItem
	err := pool.QueryRow(ctx, `
		SELECT dv.id, dv.document_id, dv.version_number, dv.stored_file_name,
		       dv.original_file_name, dv.file_path, dv.mime_type, dv.file_size,
		       dv.sha256_hash, dv.metadata_snapshot, dv.change_note, dv.created_by,
		       u.name AS creator_name, dv.created_at
		FROM document_versions dv
		INNER JOIN users u ON u.id = dv.created_by
		WHERE dv.document_id = $1 AND dv.id = $2
		LIMIT 1
	`, documentID, versionID).Scan(
		&v.ID, &v.DocumentID, &v.VersionNumber, &v.StoredFileName,
		&v.OriginalFileName, &v.FilePath, &v.MimeType, &v.FileSize,
		&v.SHA256Hash, &v.MetadataSnapshot, &v.ChangeNote, &v.CreatedBy,
		&v.CreatorName, &v.CreatedAt,
	)
	if errors.Is(err, pgx.ErrNoRows) {
		return nil, nil
	}
	if err != nil {
		return nil, err
	}
	return &v, nil
}

func GetNextVersionNumberTx(ctx context.Context, tx pgx.Tx, documentID int64) (int32, error) {
	var maxVer *int32
	err := tx.QueryRow(ctx, `SELECT MAX(version_number) FROM document_versions WHERE document_id = $1`, documentID).Scan(&maxVer)
	if err != nil {
		return 1, err
	}
	if maxVer == nil {
		return 1, nil
	}
	return *maxVer + 1, nil
}
