package services

import (
	"context"
	"encoding/json"
	"fmt"
	"net/http"
	"time"

	"arsip-pertanahan-backend/internal/models"
	"arsip-pertanahan-backend/internal/repositories"
	"arsip-pertanahan-backend/internal/utils"
)

func UploadNewVersion(
	ctx context.Context,
	app *AppContainer,
	userID, documentID int64,
	file UploadedFilePayload,
	changeNote *string,
) (int64, *ServiceError) {
	if err := ValidateUploadedFile(file, app.Config.MaxUploadSizeBytes); err != nil {
		return 0, err
	}

	existing, err := repositories.GetDocumentByID(ctx, app.DB, documentID)
	if err != nil {
		return 0, &ServiceError{http.StatusInternalServerError, "DATABASE_ERROR", "Gagal memeriksa dokumen"}
	}
	if existing == nil {
		return 0, &ServiceError{http.StatusNotFound, "NOT_FOUND", "Dokumen tidak ditemukan"}
	}

	sha256Hex := utils.ComputeSHA256Hex(file.Bytes)
	now := time.Now().UTC()
	safeName := utils.GenerateSafeFilename(file.OriginalName)
	relKey := fmt.Sprintf("%s/%s/%s", now.Format("2006"), now.Format("01"), safeName)
	storedPath, err := app.Storage.Save(ctx, relKey, file.Bytes)
	if err != nil {
		return 0, &ServiceError{http.StatusInternalServerError, "STORAGE_ERROR", err.Error()}
	}

	tx, err := app.DB.Begin(ctx)
	if err != nil {
		return 0, &ServiceError{http.StatusInternalServerError, "DATABASE_ERROR", "Gagal memulai transaksi"}
	}
	defer tx.Rollback(ctx)

	nextVer, err := repositories.GetNextVersionNumberTx(ctx, tx, documentID)
	if err != nil {
		return 0, &ServiceError{http.StatusInternalServerError, "DATABASE_ERROR", "Gagal menentukan nomor versi"}
	}

	snap := models.DocumentMetadataInput{
		NomorHak:        existing.NomorHak,
		JenisHak:        existing.JenisHak,
		NIB:             existing.NIB,
		NomorSuratUkur:  existing.NomorSuratUkur,
		TahunSuratUkur:  existing.TahunSuratUkur,
		DesaKelurahan:   existing.DesaKelurahan,
		Kecamatan:       existing.Kecamatan,
		KabupatenKota:   existing.KabupatenKota,
		NamaPemegangHak: existing.NamaPemegangHak,
		Keterangan:      existing.Keterangan,
	}

	note := "Pembaruan versi file"
	if changeNote != nil && *changeNote != "" {
		note = *changeNote
	}

	verID, err := repositories.CreateVersionTx(
		ctx, tx, documentID, nextVer, safeName, file.OriginalName, storedPath, file.MimeType,
		int64(len(file.Bytes)), sha256Hex, snap, &note, userID,
	)
	if err != nil {
		return 0, &ServiceError{http.StatusInternalServerError, "DATABASE_ERROR", "Gagal menyimpan versi baru"}
	}

	if err := repositories.UpdateDocumentCurrentVersionTx(ctx, tx, documentID, verID); err != nil {
		return 0, &ServiceError{http.StatusInternalServerError, "DATABASE_ERROR", "Gagal memperbarui versi aktif"}
	}

	_ = repositories.InsertAuditLogTx(ctx, tx, &userID, "NEW_VERSION", "documents", &documentID, nil, map[string]any{
		"version_number":     nextVer,
		"original_file_name": file.OriginalName,
		"change_note":        note,
	})

	if err := tx.Commit(ctx); err != nil {
		return 0, &ServiceError{http.StatusInternalServerError, "DATABASE_ERROR", "Gagal commit transaksi"}
	}
	return verID, nil
}

func RestoreVersion(
	ctx context.Context,
	app *AppContainer,
	userID, documentID, targetVersionID int64,
) (int64, *ServiceError) {
	target, err := repositories.GetVersionByID(ctx, app.DB, documentID, targetVersionID)
	if err != nil {
		return 0, &ServiceError{http.StatusInternalServerError, "DATABASE_ERROR", "Gagal membaca versi"}
	}
	if target == nil {
		return 0, &ServiceError{http.StatusNotFound, "NOT_FOUND", "Versi dokumen tidak ditemukan"}
	}

	data, err := app.Storage.Read(ctx, target.FilePath)
	if err != nil {
		return 0, &ServiceError{http.StatusNotFound, "NOT_FOUND", "File fisik versi tidak ditemukan"}
	}

	now := time.Now().UTC()
	safeName := utils.GenerateSafeFilename(target.OriginalFileName)
	relKey := fmt.Sprintf("%s/%s/%s", now.Format("2006"), now.Format("01"), safeName)
	storedPath, err := app.Storage.Save(ctx, relKey, data)
	if err != nil {
		return 0, &ServiceError{http.StatusInternalServerError, "STORAGE_ERROR", err.Error()}
	}

	tx, err := app.DB.Begin(ctx)
	if err != nil {
		return 0, &ServiceError{http.StatusInternalServerError, "DATABASE_ERROR", "Gagal memulai transaksi"}
	}
	defer tx.Rollback(ctx)

	nextVer, err := repositories.GetNextVersionNumberTx(ctx, tx, documentID)
	if err != nil {
		return 0, &ServiceError{http.StatusInternalServerError, "DATABASE_ERROR", "Gagal menentukan nomor versi"}
	}

	note := fmt.Sprintf("Pemulihan dari versi v%d", target.VersionNumber)
	var snapObj any
	if len(target.MetadataSnapshot) > 0 {
		var m models.DocumentMetadataInput
		if json.Unmarshal(target.MetadataSnapshot, &m) == nil {
			snapObj = m
			_ = repositories.UpsertMetadataTx(ctx, tx, documentID, m)
		}
	}

	newVerID, err := repositories.CreateVersionTx(
		ctx, tx, documentID, nextVer, safeName, target.OriginalFileName, storedPath, target.MimeType,
		target.FileSize, target.SHA256Hash, snapObj, &note, userID,
	)
	if err != nil {
		return 0, &ServiceError{http.StatusInternalServerError, "DATABASE_ERROR", "Gagal menyimpan versi pemulihan"}
	}

	if err := repositories.UpdateDocumentCurrentVersionTx(ctx, tx, documentID, newVerID); err != nil {
		return 0, &ServiceError{http.StatusInternalServerError, "DATABASE_ERROR", "Gagal memperbarui versi aktif"}
	}

	_ = repositories.InsertAuditLogTx(ctx, tx, &userID, "RESTORE_VERSION", "documents", &documentID,
		map[string]any{"restored_from_version": target.VersionNumber},
		map[string]any{"new_version_number": nextVer},
	)

	if err := tx.Commit(ctx); err != nil {
		return 0, &ServiceError{http.StatusInternalServerError, "DATABASE_ERROR", "Gagal commit transaksi"}
	}
	return newVerID, nil
}
