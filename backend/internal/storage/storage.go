package storage

import (
	"context"
	"fmt"
	"os"
	"path/filepath"
	"strings"
)

type StorageProvider interface {
	Save(ctx context.Context, relativeKey string, data []byte) (string, error)
	Read(ctx context.Context, filePath string) ([]byte, error)
	Delete(ctx context.Context, filePath string) error
	ProviderName() string
}

type LocalStorage struct {
	baseDir string
}

func NewLocalStorage(baseDir string) *LocalStorage {
	return &LocalStorage{baseDir: baseDir}
}

func (l *LocalStorage) resolveSafePath(relativeKey string) (string, error) {
	clean := strings.TrimLeft(relativeKey, "/\\")
	if strings.Contains(clean, "..") {
		return "", fmt.Errorf("path file tidak valid")
	}
	return filepath.Join(l.baseDir, clean), nil
}

func (l *LocalStorage) Save(_ context.Context, relativeKey string, data []byte) (string, error) {
	target, err := l.resolveSafePath(relativeKey)
	if err != nil {
		return "", err
	}
	if err := os.MkdirAll(filepath.Dir(target), 0o755); err != nil {
		return "", err
	}
	if err := os.WriteFile(target, data, 0o644); err != nil {
		return "", err
	}
	return filepath.ToSlash(relativeKey), nil
}

func (l *LocalStorage) Read(_ context.Context, filePath string) ([]byte, error) {
	target, err := l.resolveSafePath(filePath)
	if err != nil {
		return nil, err
	}
	return os.ReadFile(target)
}

func (l *LocalStorage) Delete(_ context.Context, filePath string) error {
	target, err := l.resolveSafePath(filePath)
	if err != nil {
		return err
	}
	if err := os.Remove(target); err != nil && !os.IsNotExist(err) {
		return err
	}
	return nil
}

func (l *LocalStorage) ProviderName() string {
	return "local"
}
