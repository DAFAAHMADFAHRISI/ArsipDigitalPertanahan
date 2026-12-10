# Skrip Backup Database & Dokumen (Windows PowerShell)
param(
    [string]$BackupDir = ".\backups",
    [string]$DbHost = "127.0.0.1",
    [string]$DbPort = "3306",
    [string]$DbUser = "root",
    [string]$DbName = "db_arsip_pertanahan",
    [string]$StoragePath = ".\backend\storage\documents"
)

$timestamp = Get-Date -Format "yyyyMMdd_HHmmss"
$targetDir = Join-Path $BackupDir $timestamp
New-Item -ItemType Directory -Force -Path $targetDir | Out-Null

$sqlFile = Join-Path $targetDir "$DbName`_$timestamp.sql"
Write-Host "Membuat backup database ke $sqlFile..."
mysqldump -h $DbHost -P $DbPort -u $DbUser $DbName > $sqlFile

if (Test-Path $StoragePath) {
    $zipFile = Join-Path $targetDir "documents_$timestamp.zip"
    Write-Host "Mengarsipkan dokumen ke $zipFile..."
    Compress-Archive -Path "$StoragePath\*" -DestinationPath $zipFile -Force
}

Write-Host "Backup selesai di $targetDir"
