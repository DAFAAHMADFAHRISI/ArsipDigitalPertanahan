package ocr

import (
	"context"
	"os"
	"os/exec"
	"path/filepath"
	"strings"

	"github.com/google/uuid"
)

type OcrOutput struct {
	Text    string `json:"text"`
	Engine  string `json:"engine"`
	Success bool   `json:"success"`
	Note    string `json:"note,omitempty"`
}

type OcrEngine interface {
	ExtractText(ctx context.Context, fileBytes []byte, mimeType, originalName string) OcrOutput
}

type TesseractOcr struct {
	cmd  string
	lang string
}

func NewTesseractOcr(cmd, lang string) *TesseractOcr {
	return &TesseractOcr{cmd: cmd, lang: lang}
}

func (t *TesseractOcr) ExtractText(ctx context.Context, fileBytes []byte, mimeType, originalName string) OcrOutput {
	ext := strings.ToLower(strings.TrimPrefix(filepath.Ext(originalName), "."))
	if ext == "" {
		ext = "bin"
	}

	if mimeType == "application/pdf" || ext == "pdf" {
		embedded := extractBasicPDFText(fileBytes)
		if len(embedded) >= 40 {
			return OcrOutput{
				Text:    embedded,
				Engine:  "PDF_TEXT_EXTRACTOR+TESSERACT_READY",
				Success: true,
				Note:    "Teks diekstrak langsung dari stream PDF",
			}
		}
	}

	tmpPath := filepath.Join(os.TempDir(), "ocr_"+uuid.NewString()+"."+ext)
	if err := os.WriteFile(tmpPath, fileBytes, 0o600); err != nil {
		return OcrOutput{
			Engine:  "TESSERACT",
			Success: false,
			Note:    "Gagal menulis file sementara OCR: " + err.Error(),
		}
	}
	defer os.Remove(tmpPath)

	cmd := exec.CommandContext(ctx, t.cmd, tmpPath, "stdout", "-l", t.lang)
	out, err := cmd.CombinedOutput()
	if err != nil {
		return OcrOutput{
			Engine:  "TESSERACT_UNAVAILABLE",
			Success: false,
			Note:    "Tesseract OCR tidak tersedia di runtime; dokumen diarahkan ke verifikasi manual.",
		}
	}

	return OcrOutput{
		Text:    strings.TrimSpace(string(out)),
		Engine:  "TESSERACT_OCR",
		Success: true,
	}
}

func extractBasicPDFText(data []byte) string {
	lines := strings.Split(string(data), "\n")
	var collected []string
	for _, line := range lines {
		trimmed := strings.TrimSpace(line)
		if strings.Contains(trimmed, "SURAT UKUR") ||
			strings.Contains(trimmed, "GAMBAR UKUR") ||
			strings.Contains(trimmed, "NIB") ||
			strings.Contains(trimmed, "Hak Milik") ||
			strings.Contains(trimmed, "Nomor") {
			collected = append(collected, trimmed)
		}
	}
	return strings.Join(collected, "\n")
}
