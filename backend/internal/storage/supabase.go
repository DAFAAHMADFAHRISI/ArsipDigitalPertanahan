package storage

import (
	"bytes"
	"context"
	"fmt"
	"io"
	"mime"
	"net/http"
	"path/filepath"
	"strings"
	"time"
)

type SupabaseStorage struct {
	client      *http.Client
	supabaseURL string
	secretKey   string
	bucket      string
}

func NewSupabaseStorage(supabaseURL, secretKey, bucket string) *SupabaseStorage {
	return &SupabaseStorage{
		client:      &http.Client{Timeout: 30 * time.Second},
		supabaseURL: strings.TrimRight(supabaseURL, "/"),
		secretKey:   secretKey,
		bucket:      bucket,
	}
}

func (s *SupabaseStorage) objectURL(key string) string {
	clean := strings.TrimLeft(key, "/")
	return fmt.Sprintf("%s/storage/v1/object/%s/%s", s.supabaseURL, s.bucket, clean)
}

func (s *SupabaseStorage) Save(ctx context.Context, relativeKey string, data []byte) (string, error) {
	url := s.objectURL(relativeKey)
	mimeType := mime.TypeByExtension(filepath.Ext(relativeKey))
	if mimeType == "" {
		mimeType = "application/octet-stream"
	}

	req, err := http.NewRequestWithContext(ctx, http.MethodPost, url, bytes.NewReader(data))
	if err != nil {
		return "", err
	}
	req.Header.Set("Authorization", "Bearer "+s.secretKey)
	req.Header.Set("apikey", s.secretKey)
	req.Header.Set("Content-Type", mimeType)
	req.Header.Set("x-upsert", "true")

	resp, err := s.client.Do(req)
	if err != nil {
		return "", fmt.Errorf("gagal menghubungi Supabase Storage: %w", err)
	}
	defer resp.Body.Close()

	if resp.StatusCode < 200 || resp.StatusCode >= 300 {
		body, _ := io.ReadAll(resp.Body)
		return "", fmt.Errorf("Supabase Storage upload gagal (%d): %s", resp.StatusCode, string(body))
	}

	return filepath.ToSlash(strings.TrimLeft(relativeKey, "/")), nil
}

func (s *SupabaseStorage) Read(ctx context.Context, filePath string) ([]byte, error) {
	url := s.objectURL(filePath)
	req, err := http.NewRequestWithContext(ctx, http.MethodGet, url, nil)
	if err != nil {
		return nil, err
	}
	req.Header.Set("Authorization", "Bearer "+s.secretKey)
	req.Header.Set("apikey", s.secretKey)

	resp, err := s.client.Do(req)
	if err != nil {
		return nil, fmt.Errorf("gagal membaca dari Supabase Storage: %w", err)
	}
	defer resp.Body.Close()

	if resp.StatusCode == http.StatusNotFound {
		return nil, fmt.Errorf("file tidak ditemukan di Supabase Storage")
	}
	if resp.StatusCode < 200 || resp.StatusCode >= 300 {
		body, _ := io.ReadAll(resp.Body)
		return nil, fmt.Errorf("Supabase Storage download gagal (%d): %s", resp.StatusCode, string(body))
	}

	return io.ReadAll(resp.Body)
}

func (s *SupabaseStorage) Delete(ctx context.Context, filePath string) error {
	url := s.objectURL(filePath)
	req, err := http.NewRequestWithContext(ctx, http.MethodDelete, url, nil)
	if err != nil {
		return err
	}
	req.Header.Set("Authorization", "Bearer "+s.secretKey)
	req.Header.Set("apikey", s.secretKey)

	resp, err := s.client.Do(req)
	if err != nil {
		return err
	}
	defer resp.Body.Close()

	if resp.StatusCode >= 300 && resp.StatusCode != http.StatusNotFound {
		body, _ := io.ReadAll(resp.Body)
		return fmt.Errorf("Supabase Storage delete gagal (%d): %s", resp.StatusCode, string(body))
	}
	return nil
}

func (s *SupabaseStorage) ProviderName() string {
	return "supabase"
}
