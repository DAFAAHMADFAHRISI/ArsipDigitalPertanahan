package repositories

import (
	"context"
	"encoding/json"

	"arsip-pertanahan-backend/internal/models"

	"github.com/jackc/pgx/v5"
	"github.com/jackc/pgx/v5/pgxpool"
)

func InsertAuditLogTx(
	ctx context.Context,
	tx pgx.Tx,
	userID *int64,
	action, entityType string,
	entityID *int64,
	oldValues, newValues any,
) error {
	var oldJSON, newJSON []byte
	if oldValues != nil {
		oldJSON, _ = json.Marshal(oldValues)
	}
	if newValues != nil {
		newJSON, _ = json.Marshal(newValues)
	}

	_, err := tx.Exec(ctx, `
		INSERT INTO audit_logs (user_id, action, entity_type, entity_id, old_values, new_values)
		VALUES ($1, $2, $3, $4, $5, $6)
	`, userID, action, entityType, entityID, nullableJSON(oldJSON), nullableJSON(newJSON))
	return err
}

func InsertAuditLog(
	ctx context.Context,
	pool *pgxpool.Pool,
	userID *int64,
	action, entityType string,
	entityID *int64,
	oldValues, newValues any,
) error {
	var oldJSON, newJSON []byte
	if oldValues != nil {
		oldJSON, _ = json.Marshal(oldValues)
	}
	if newValues != nil {
		newJSON, _ = json.Marshal(newValues)
	}

	_, err := pool.Exec(ctx, `
		INSERT INTO audit_logs (user_id, action, entity_type, entity_id, old_values, new_values)
		VALUES ($1, $2, $3, $4, $5, $6)
	`, userID, action, entityType, entityID, nullableJSON(oldJSON), nullableJSON(newJSON))
	return err
}

func nullableJSON(b []byte) *string {
	if len(b) == 0 {
		return nil
	}
	s := string(b)
	return &s
}

func ListAuditLogs(ctx context.Context, pool *pgxpool.Pool, limit, offset int64) ([]models.AuditLogItem, int64, error) {
	var total int64
	if err := pool.QueryRow(ctx, `SELECT COUNT(*) FROM audit_logs`).Scan(&total); err != nil {
		return nil, 0, err
	}

	rows, err := pool.Query(ctx, `
		SELECT a.id, a.user_id, u.name AS user_name, u.email AS user_email,
		       a.action, a.entity_type, a.entity_id, a.old_values, a.new_values,
		       a.ip_address, a.user_agent, a.created_at
		FROM audit_logs a
		LEFT JOIN users u ON u.id = a.user_id
		ORDER BY a.created_at DESC
		LIMIT $1 OFFSET $2
	`, limit, offset)
	if err != nil {
		return nil, 0, err
	}
	defer rows.Close()

	items := make([]models.AuditLogItem, 0)
	for rows.Next() {
		var item models.AuditLogItem
		if err := rows.Scan(
			&item.ID, &item.UserID, &item.UserName, &item.UserEmail,
			&item.Action, &item.EntityType, &item.EntityID, &item.OldValues, &item.NewValues,
			&item.IPAddress, &item.UserAgent, &item.CreatedAt,
		); err != nil {
			return nil, 0, err
		}
		items = append(items, item)
	}
	return items, total, rows.Err()
}

func GetDashboardStatistics(ctx context.Context, pool *pgxpool.Pool) (*models.DashboardStatistics, error) {
	stats := &models.DashboardStatistics{
		DocumentsByTypeYear: make([]models.TypeYearStat, 0),
		RecentUploads:       make([]models.RecentUploadStat, 0),
		UserActivityStats:   make([]models.UserActivityStat, 0),
	}

	if err := pool.QueryRow(ctx, `SELECT COUNT(*) FROM documents`).Scan(&stats.TotalDocuments); err != nil {
		return nil, err
	}
	if err := pool.QueryRow(ctx, `SELECT COUNT(*) FROM documents WHERE document_type = 'SURAT_UKUR'`).Scan(&stats.TotalSuratUkur); err != nil {
		return nil, err
	}
	if err := pool.QueryRow(ctx, `SELECT COUNT(*) FROM documents WHERE document_type = 'GAMBAR_UKUR'`).Scan(&stats.TotalGambarUkur); err != nil {
		return nil, err
	}
	if err := pool.QueryRow(ctx, `SELECT COUNT(*) FROM documents WHERE status = 'PENDING_VERIFICATION'`).Scan(&stats.PendingVerification); err != nil {
		return nil, err
	}

	rows, err := pool.Query(ctx, `
		SELECT
			COALESCE(dm.tahun_surat_ukur::INT, EXTRACT(YEAR FROM d.created_at)::INT) AS year,
			SUM(CASE WHEN d.document_type = 'SURAT_UKUR' THEN 1 ELSE 0 END)::BIGINT AS surat_ukur,
			SUM(CASE WHEN d.document_type = 'GAMBAR_UKUR' THEN 1 ELSE 0 END)::BIGINT AS gambar_ukur,
			SUM(CASE WHEN d.document_type = 'LAINNYA' THEN 1 ELSE 0 END)::BIGINT AS lainnya
		FROM documents d
		LEFT JOIN document_metadata dm ON dm.document_id = d.id
		GROUP BY year
		ORDER BY year ASC
		LIMIT 10
	`)
	if err != nil {
		return nil, err
	}
	for rows.Next() {
		var t models.TypeYearStat
		if err := rows.Scan(&t.Year, &t.SuratUkur, &t.GambarUkur, &t.Lainnya); err != nil {
			rows.Close()
			return nil, err
		}
		stats.DocumentsByTypeYear = append(stats.DocumentsByTypeYear, t)
	}
	rows.Close()

	recentRows, err := pool.Query(ctx, `
		SELECT d.id, d.document_code, d.document_type::TEXT, d.status::TEXT,
		       dv.original_file_name, u.name AS uploader_name, d.created_at
		FROM documents d
		LEFT JOIN document_versions dv ON dv.id = d.current_version_id
		INNER JOIN users u ON u.id = d.uploaded_by
		ORDER BY d.created_at DESC
		LIMIT 8
	`)
	if err != nil {
		return nil, err
	}
	for recentRows.Next() {
		var r models.RecentUploadStat
		if err := recentRows.Scan(&r.ID, &r.DocumentCode, &r.DocumentType, &r.Status, &r.OriginalFileName, &r.UploaderName, &r.CreatedAt); err != nil {
			recentRows.Close()
			return nil, err
		}
		stats.RecentUploads = append(stats.RecentUploads, r)
	}
	recentRows.Close()

	actRows, err := pool.Query(ctx, `
		SELECT u.name AS user_name, r.name AS role_name, COUNT(a.id) AS total_actions
		FROM users u
		INNER JOIN roles r ON r.id = u.role_id
		LEFT JOIN audit_logs a ON a.user_id = u.id
		GROUP BY u.id, u.name, r.name
		ORDER BY total_actions DESC
		LIMIT 8
	`)
	if err != nil {
		return nil, err
	}
	for actRows.Next() {
		var u models.UserActivityStat
		if err := actRows.Scan(&u.UserName, &u.RoleName, &u.TotalActions); err != nil {
			actRows.Close()
			return nil, err
		}
		stats.UserActivityStats = append(stats.UserActivityStats, u)
	}
	actRows.Close()

	return stats, nil
}
