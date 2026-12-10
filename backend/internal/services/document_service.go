package services

import (
	"context"
	"fmt"
	"net/http"
	"path/filepath"
	"strings"
	"time"

	"arsip-pertanahan-backend/internal/classification"
	"arsip-pertanahan-backend/internal/config"
	"arsip-pertanahan-backend/internal/models"
	"arsip-pertanahan-backend/internal/ocr"
	"arsip-pertanahan-backend/internal/repositories"
	"arsip-pertanahan-backend/internal/storage"
	"arsip-pertanahan-backend/internal/utils"

	"github.com/google/uuid"
	"github.com/jackc/pgx/v5/pgxpool"
)

type AppContainer struct {
	DB         *pgxpool.Pool
	Config     *config.AppConfig
	Storage    storage.StorageProvider
	OCR        ocr.OcrEngine
	Classifier classification.DocumentClassifier
}

type UploadedFilePayload struct {
	OriginalName string
	MimeType     string
	Bytes        []byte
}

type ServiceError struct {
	Status  int
	Code    string
	Message string
}

func (e *ServiceError) Error() string {
	return e.Message
}

func ValidateUploadedFile(file UploadedFilePayload, maxBytes int64) *ServiceError {
	if len(file.Bytes) == 0 {
		return &ServiceError{http.StatusBadRequest, "BAD_REQUEST", fmt.Sprintf("File '%s' kosong", file.OriginalName)}
	}
	if int64(len(file.Bytes)) > maxBytes {
		return &ServiceError{http.StatusBadRequest, "BAD_REQUEST", fmt.Sprintf("Ukuran file '%s' melebihi batas maksimal %d MB", file.OriginalName, maxBytes/(1024*1024))}
	}
	ext := strings.ToLower(strings.TrimPrefix(filepath.Ext(file.OriginalName), "."))
	okExt := ext == "pdf" || ext == "jpg" || ext == "jpeg" || ext == "png"
	okMime := file.MimeType == "application/pdf" || file.MimeType == "image/jpeg" || file.MimeType == "image/jpg" || file.MimeType == "image/png"
	if !okExt || !okMime {
		return &ServiceError{http.StatusBadRequest, "BAD_REQUEST", fmt.Sprintf("Format file '%s' tidak didukung. Gunakan PDF, JPG, JPEG, atau PNG.", file.OriginalName)}
	}
	return nil
}

func ProcessNewDocumentUpload(
	ctx context.Context,
	app *AppContainer,
	userID int64,
	file UploadedFilePayload,
	metadata models.DocumentMetadataInput,
) (*models.UploadDocumentResult, *ServiceError) {
	if err := ValidateUploadedFile(file, app.Config.MaxUploadSizeBytes); err != nil {
		return nil, err
	}

	sha256Hex := utils.ComputeSHA256Hex(file.Bytes)
	dupDocID, err := repositories.FindDuplicateBySHA256(ctx, app.DB, sha256Hex)
	if err != nil {
		return nil, &ServiceError{http.StatusInternalServerError, "DATABASE_ERROR", "Gagal memeriksa duplikat file"}
	}
	if dupDocID != nil {
		return nil, &ServiceError{http.StatusConflict, "CONFLICT", fmt.Sprintf("File '%s' terdeteksi duplikat (SHA-256 sama dengan dokumen ID #%d)", file.OriginalName, *dupDocID)}
	}

	ocrOut := app.OCR.ExtractText(ctx, file.Bytes, file.MimeType, file.OriginalName)
	extracted := classification.ExtractLandEntities(ocrOut.Text)

	if metadata.NomorHak == nil {
		metadata.NomorHak = extracted.NomorHak
	}
	if metadata.JenisHak == nil {
		metadata.JenisHak = extracted.JenisHak
	}
	if metadata.NIB == nil {
		metadata.NIB = extracted.NIB
	}
	if metadata.NomorSuratUkur == nil {
		metadata.NomorSuratUkur = extracted.NomorSuratUkur
	}
	if metadata.TahunSuratUkur == nil {
		metadata.TahunSuratUkur = extracted.TahunSuratUkur
	}
	if metadata.DesaKelurahan == nil {
		metadata.DesaKelurahan = extracted.DesaKelurahan
	}
	if metadata.Kecamatan == nil {
		metadata.Kecamatan = extracted.Kecamatan
	}
	if metadata.KabupatenKota == nil {
		metadata.KabupatenKota = extracted.KabupatenKota
	}
	if metadata.NamaPemegangHak == nil {
		metadata.NamaPemegangHak = extracted.NamaPemegangHak
	}

	cls := app.Classifier.Classify(ocrOut.Text, extracted, file.OriginalName)
	needsVerif := cls.ConfidenceScore < app.Config.ConfidenceThreshold || !ocrOut.Success
	docStatus := "VERIFIED"
	classStatus := "AUTO_APPROVED"
	if needsVerif {
		docStatus = "PENDING_VERIFICATION"
		classStatus = "PENDING"
	}

	now := time.Now().UTC()
	safeName := utils.GenerateSafeFilename(file.OriginalName)
	relKey := fmt.Sprintf("%s/%s/%s", now.Format("2006"), now.Format("01"), safeName)
	storedPath, err := app.Storage.Save(ctx, relKey, file.Bytes)
	if err != nil {
		return nil, &ServiceError{http.StatusInternalServerError, "STORAGE_ERROR", err.Error()}
	}

	docCode := fmt.Sprintf("DOC-%s-%s", now.Format("20060102"), strings.ToUpper(uuid.NewString()[:8]))

	tx, err := app.DB.Begin(ctx)
	if err != nil {
		return nil, &ServiceError{http.StatusInternalServerError, "DATABASE_ERROR", "Gagal memulai transaksi"}
	}
	defer tx.Rollback(ctx)

	docID, err := repositories.CreateDocumentTx(ctx, tx, docCode, cls.PredictedType, docStatus, userID)
	if err != nil {
		return nil, &ServiceError{http.StatusInternalServerError, "DATABASE_ERROR", "Gagal menyimpan dokumen"}
	}

	note := "Upload awal dokumen"
	verID, err := repositories.CreateVersionTx(
		ctx, tx, docID, 1, safeName, file.OriginalName, storedPath, file.MimeType,
		int64(len(file.Bytes)), sha256Hex, metadata, &note, userID,
	)
	if err != nil {
		return nil, &ServiceError{http.StatusInternalServerError, "DATABASE_ERROR", "Gagal menyimpan versi dokumen"}
	}

	if err := repositories.UpdateDocumentCurrentVersionTx(ctx, tx, docID, verID); err != nil {
		return nil, &ServiceError{http.StatusInternalServerError, "DATABASE_ERROR", "Gagal memperbarui versi aktif"}
	}
	if err := repositories.UpsertMetadataTx(ctx, tx, docID, metadata); err != nil {
		return nil, &ServiceError{http.StatusInternalServerError, "DATABASE_ERROR", "Gagal menyimpan metadata"}
	}
	if _, err := repositories.CreateClassificationTx(
		ctx, tx, docID, verID, ocrOut.Text, extracted, cls.PredictedType,
		cls.ConfidenceScore, cls.EngineName, needsVerif, classStatus,
	); err != nil {
		return nil, &ServiceError{http.StatusInternalServerError, "DATABASE_ERROR", "Gagal menyimpan hasil klasifikasi"}
	}

	_ = repositories.InsertAuditLogTx(ctx, tx, &userID, "UPLOAD_DOCUMENT", "documents", &docID, nil, map[string]any{
		"document_code":      docCode,
		"predicted_type":     cls.PredictedType,
		"confidence_score":   cls.ConfidenceScore,
		"needs_verification": needsVerif,
	})

	if err := tx.Commit(ctx); err != nil {
		return nil, &ServiceError{http.StatusInternalServerError, "DATABASE_ERROR", "Gagal commit transaksi"}
	}

	return &models.UploadDocumentResult{
		DocumentID:        docID,
		DocumentCode:      docCode,
		OriginalFileName:  file.OriginalName,
		PredictedType:     cls.PredictedType,
		ConfidenceScore:   cls.ConfidenceScore,
		Status:            docStatus,
		NeedsVerification: needsVerif,
	}, nil
}
