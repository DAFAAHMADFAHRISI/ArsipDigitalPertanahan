package classification

import (
	"math"
	"strings"
)

type ClassificationResult struct {
	PredictedType   string   `json:"predicted_type"`
	ConfidenceScore float64  `json:"confidence_score"`
	EngineName      string   `json:"engine_name"`
	MatchedSignals  []string `json:"matched_signals"`
}

type DocumentClassifier interface {
	Classify(ocrText string, entities ExtractedEntities, originalFilename string) ClassificationResult
}

type RuleBasedClassifier struct{}

func NewRuleBasedClassifier() *RuleBasedClassifier {
	return &RuleBasedClassifier{}
}

func (c *RuleBasedClassifier) Classify(ocrText string, entities ExtractedEntities, originalFilename string) ClassificationResult {
	lowerText := strings.ToLower(ocrText)
	lowerName := strings.ToLower(originalFilename)

	suScore := 0.0
	guScore := 0.0
	var signals []string

	suKeywords := []struct {
		kw     string
		weight float64
	}{
		{"surat ukur", 0.45},
		{"daftar isian 207", 0.25},
		{"di 207", 0.20},
		{"luas tanah", 0.15},
		{"batas-batas", 0.10},
		{"keadaan tanah", 0.10},
	}
	for _, item := range suKeywords {
		if strings.Contains(lowerText, item.kw) {
			suScore += item.weight
			signals = append(signals, "ocr:"+item.kw)
		}
	}

	guKeywords := []struct {
		kw     string
		weight float64
	}{
		{"gambar ukur", 0.45},
		{"daftar isian 107", 0.25},
		{"di 107", 0.20},
		{"skala", 0.15},
		{"titik ikat", 0.15},
		{"sketsa bidang", 0.15},
		{"pengukuran bidang", 0.10},
	}
	for _, item := range guKeywords {
		if strings.Contains(lowerText, item.kw) {
			guScore += item.weight
			signals = append(signals, "ocr:"+item.kw)
		}
	}

	if entities.NomorSuratUkur != nil {
		suScore += 0.20
		signals = append(signals, "entity:nomor_surat_ukur")
	}
	if entities.NIB != nil {
		suScore += 0.05
		guScore += 0.10
		signals = append(signals, "entity:nib")
	}

	if strings.Contains(lowerName, "surat_ukur") || strings.Contains(lowerName, "surat-ukur") || strings.HasPrefix(lowerName, "su_") {
		suScore += 0.25
		signals = append(signals, "filename:surat_ukur")
	}
	if strings.Contains(lowerName, "gambar_ukur") || strings.Contains(lowerName, "gambar-ukur") || strings.HasPrefix(lowerName, "gu_") {
		guScore += 0.25
		signals = append(signals, "filename:gambar_ukur")
	}

	suClamped := math.Min(suScore, 0.99)
	guClamped := math.Min(guScore, 0.99)

	if suClamped == 0 && guClamped == 0 {
		return ClassificationResult{
			PredictedType:   "LAINNYA",
			ConfidenceScore: 0.30,
			EngineName:      "RULE_BASED_V1",
			MatchedSignals:  signals,
		}
	}

	if math.Abs(suClamped-guClamped) < 0.08 {
		pred := "GAMBAR_UKUR"
		if suClamped >= guClamped {
			pred = "SURAT_UKUR"
		}
		return ClassificationResult{
			PredictedType:   pred,
			ConfidenceScore: 0.50,
			EngineName:      "RULE_BASED_V1",
			MatchedSignals:  signals,
		}
	}

	if suClamped > guClamped {
		return ClassificationResult{
			PredictedType:   "SURAT_UKUR",
			ConfidenceScore: math.Round(suClamped*10000) / 10000,
			EngineName:      "RULE_BASED_V1",
			MatchedSignals:  signals,
		}
	}

	return ClassificationResult{
		PredictedType:   "GAMBAR_UKUR",
		ConfidenceScore: math.Round(guClamped*10000) / 10000,
		EngineName:      "RULE_BASED_V1",
		MatchedSignals:  signals,
	}
}
