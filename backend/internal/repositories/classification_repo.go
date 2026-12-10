package repositories

import (
	"context"
	"encoding/json"
	"errors"

	"arsip-pertanahan-backend/internal/models"

	"github.com/jackc/pgx/v5"
	"github.com/jackc/pgx/v5/pgxpool"
)

func CreateClassificationTx(
	ctx context.Context,
	tx pgx.Tx,
	documentID, versionID int64,
	ocrText string,
	extractedEntities any,
	predictedType string,
	confidenceScore float64,
	engine string,
	needsVerification bool,
	status string,
) (int64, error) {
	entBytes, _ := json.Marshal(extractedEntities)
	entStr := string(entBytes)

	var id int64
	err := tx.QueryRow(ctx, `
		INSERT INTO classifications
			(document_id, version_id, ocr_text, extracted_entities, predicted_type,
			 confidence_score, classifier_engine, needs_verification, status)
		VALUES ($1, $2, $3, $4, $5::public.document_type_enum, $6, $7, $8, $9::public.classification_status_enum)
		RETURNING id
	`, documentID, versionID, ocrText, entStr, predictedType, confidenceScore, engine, needsVerification, status).Scan(&id)
	return id, err
}

func ListPendingClassifications(ctx context.Context, pool *pgxpool.Pool) ([]models.ClassificationQueueItem, error) {
	rows, err := pool.Query(ctx, `
		SELECT c.id AS classification_id, c.document_id, d.document_code, c.version_id,
		       dv.original_file_name, dv.mime_type, c.ocr_text, c.extracted_entities,
		       c.predicted_type::TEXT, c.confidence_score::DOUBLE PRECISION,
		       c.classifier_engine, c.needs_verification, c.status::TEXT, c.created_at
		FROM classifications c
		INNER JOIN documents d ON d.id = c.document_id
		INNER JOIN document_versions dv ON dv.id = c.version_id
		WHERE c.needs_verification = TRUE AND c.status = 'PENDING'
		ORDER BY c.created_at ASC
	`)
	if err != nil {
		return nil, err
	}
	defer rows.Close()

	items := make([]models.ClassificationQueueItem, 0)
	for rows.Next() {
		var item models.ClassificationQueueItem
		if err := rows.Scan(
			&item.ClassificationID, &item.DocumentID, &item.DocumentCode, &item.VersionID,
			&item.OriginalFileName, &item.MimeType, &item.OCRText, &item.ExtractedEntities,
			&item.PredictedType, &item.ConfidenceScore, &item.ClassifierEngine,
			&item.NeedsVerification, &item.Status, &item.CreatedAt,
		); err != nil {
			return nil, err
		}
		items = append(items, item)
	}
	return items, rows.Err()
}

func GetClassificationByID(ctx context.Context, pool *pgxpool.Pool, id int64) (*models.ClassificationQueueItem, error) {
	var item models.ClassificationQueueItem
	err := pool.QueryRow(ctx, `
		SELECT c.id AS classification_id, c.document_id, d.document_code, c.version_id,
		       dv.original_file_name, dv.mime_type, c.ocr_text, c.extracted_entities,
		       c.predicted_type::TEXT, c.confidence_score::DOUBLE PRECISION,
		       c.classifier_engine, c.needs_verification, c.status::TEXT, c.created_at
		FROM classifications c
		INNER JOIN documents d ON d.id = c.document_id
		INNER JOIN document_versions dv ON dv.id = c.version_id
		WHERE c.id = $1
		LIMIT 1
	`, id).Scan(
		&item.ClassificationID, &item.DocumentID, &item.DocumentCode, &item.VersionID,
		&item.OriginalFileName, &item.MimeType, &item.OCRText, &item.ExtractedEntities,
		&item.PredictedType, &item.ConfidenceScore, &item.ClassifierEngine,
		&item.NeedsVerification, &item.Status, &item.CreatedAt,
	)
	if errors.Is(err, pgx.ErrNoRows) {
		return nil, nil
	}
	if err != nil {
		return nil, err
	}
	return &item, nil
}

func VerifyClassificationTx(
	ctx context.Context,
	tx pgx.Tx,
	classificationID, documentID, verifierID int64,
	originalType, correctedType string,
	isApproved bool,
	notes *string,
) error {
	newStatus := "CORRECTED"
	if isApproved && originalType == correctedType {
		newStatus = "VERIFIED"
	}

	if _, err := tx.Exec(ctx,
		`UPDATE classifications SET needs_verification = FALSE, status = $1::public.classification_status_enum WHERE id = $2`,
		newStatus, classificationID,
	); err != nil {
		return err
	}

	if _, err := tx.Exec(ctx,
		`UPDATE documents SET document_type = $1::public.document_type_enum, status = 'VERIFIED' WHERE id = $2`,
		correctedType, documentID,
	); err != nil {
		return err
	}

	_, err := tx.Exec(ctx, `
		INSERT INTO verification_logs
			(classification_id, document_id, verifier_id, original_type, corrected_type, is_approved, notes)
		VALUES ($1, $2, $3, $4::public.document_type_enum, $5::public.document_type_enum, $6, $7)
	`, classificationID, documentID, verifierID, originalType, correctedType, isApproved, notes)
	return err
}
