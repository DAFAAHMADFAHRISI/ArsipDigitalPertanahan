package classification

import (
	"regexp"
	"strconv"
	"strings"
)

type ExtractedEntities struct {
	NomorHak        *string `json:"nomor_hak,omitempty"`
	JenisHak        *string `json:"jenis_hak,omitempty"`
	NIB             *string `json:"nib,omitempty"`
	NomorSuratUkur  *string `json:"nomor_surat_ukur,omitempty"`
	TahunSuratUkur  *int16  `json:"tahun_surat_ukur,omitempty"`
	DesaKelurahan   *string `json:"desa_kelurahan,omitempty"`
	Kecamatan       *string `json:"kecamatan,omitempty"`
	KabupatenKota   *string `json:"kabupaten_kota,omitempty"`
	NamaPemegangHak *string `json:"nama_pemegang_hak,omitempty"`
}

func ExtractLandEntities(ocrText string) ExtractedEntities {
	var e ExtractedEntities
	if strings.TrimSpace(ocrText) == "" {
		return e
	}

	if v := captureFirst(ocrText, `(?i)(?:nomor\s+hak|no\.?\s*hak)\s*[:\-]?\s*([A-Z0-9./\-]{2,40})`); v != "" {
		e.NomorHak = &v
	}
	if v := captureFirst(ocrText, `(?i)\b(Hak\s+Milik|Hak\s+Guna\s+Bangunan|Hak\s+Pakai|Hak\s+Guna\s+Usaha|HM|HGB|HP|HGU)\b`); v != "" {
		norm := normalizeJenisHak(v)
		e.JenisHak = &norm
	}
	if v := captureFirst(ocrText, `(?i)(?:NIB|Nomor\s+Identifikasi\s+Bidang|No\.?\s*Bidang)\s*[:\-]?\s*([0-9.\-]{4,35})`); v != "" {
		e.NIB = &v
	}
	if v := captureFirst(ocrText, `(?i)(?:Surat\s+Ukur\s+Nomor|No\.?\s*Surat\s+Ukur|SU\s+No\.?)\s*[:\-]?\s*([A-Z0-9./\-]{2,40})`); v != "" {
		e.NomorSuratUkur = &v
	}
	if v := captureFirst(ocrText, `(?i)(?:Tahun|Thn\.?)\s*[:\-]?\s*((?:19|20)\d{2})\b`); v != "" {
		if yr, err := strconv.Atoi(v); err == nil {
			y16 := int16(yr)
			e.TahunSuratUkur = &y16
		}
	}
	if v := captureFirst(ocrText, `(?i)(?:Desa|Kelurahan|Desa/Kelurahan)\s*[:\-]?\s*([A-Za-z0-9\s]{3,60})`); v != "" {
		c := cleanLineValue(v)
		e.DesaKelurahan = &c
	}
	if v := captureFirst(ocrText, `(?i)(?:Kecamatan|Kec\.?)\s*[:\-]?\s*([A-Za-z0-9\s]{3,60})`); v != "" {
		c := cleanLineValue(v)
		e.Kecamatan = &c
	}
	if v := captureFirst(ocrText, `(?i)(?:Kabupaten|Kota|Kabupaten/Kota)\s*[:\-]?\s*([A-Za-z0-9\s]{3,60})`); v != "" {
		c := cleanLineValue(v)
		e.KabupatenKota = &c
	}
	if v := captureFirst(ocrText, `(?i)(?:Pemegang\s+Hak|Atas\s+Nama)\s*[:\-]?\s*([A-Za-z0-9.,\s]{3,80})`); v != "" {
		c := cleanLineValue(v)
		e.NamaPemegangHak = &c
	}

	return e
}

func captureFirst(text, pattern string) string {
	re, err := regexp.Compile(pattern)
	if err != nil {
		return ""
	}
	m := re.FindStringSubmatch(text)
	if len(m) < 2 {
		return ""
	}
	return strings.TrimSpace(m[1])
}

func cleanLineValue(raw string) string {
	firstLine := strings.Split(raw, "\n")[0]
	return strings.Trim(strings.TrimSpace(firstLine), ",.:")
}

func normalizeJenisHak(raw string) string {
	u := strings.ToUpper(raw)
	switch {
	case strings.Contains(u, "MILIK") || u == "HM":
		return "HM"
	case strings.Contains(u, "GUNA BANGUNAN") || u == "HGB":
		return "HGB"
	case strings.Contains(u, "PAKAI") || u == "HP":
		return "HP"
	case strings.Contains(u, "GUNA USAHA") || u == "HGU":
		return "HGU"
	default:
		return raw
	}
}
