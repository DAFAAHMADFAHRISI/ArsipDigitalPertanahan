package repositories

import (
	"context"
	"errors"

	"arsip-pertanahan-backend/internal/models"

	"github.com/jackc/pgx/v5"
	"github.com/jackc/pgx/v5/pgxpool"
)

func FindUserByEmail(ctx context.Context, pool *pgxpool.Pool, email string) (*models.UserWithRole, error) {
	var u models.UserWithRole
	err := pool.QueryRow(ctx, `
		SELECT u.id, u.role_id, r.name AS role_name, u.name, u.email,
		       u.password_hash, u.is_active, u.created_at, u.updated_at
		FROM users u
		INNER JOIN roles r ON r.id = u.role_id
		WHERE u.email = $1
		LIMIT 1
	`, email).Scan(
		&u.ID, &u.RoleID, &u.RoleName, &u.Name, &u.Email,
		&u.PasswordHash, &u.IsActive, &u.CreatedAt, &u.UpdatedAt,
	)
	if errors.Is(err, pgx.ErrNoRows) {
		return nil, nil
	}
	if err != nil {
		return nil, err
	}
	return &u, nil
}

func FindUserByID(ctx context.Context, pool *pgxpool.Pool, id int64) (*models.UserWithRole, error) {
	var u models.UserWithRole
	err := pool.QueryRow(ctx, `
		SELECT u.id, u.role_id, r.name AS role_name, u.name, u.email,
		       u.password_hash, u.is_active, u.created_at, u.updated_at
		FROM users u
		INNER JOIN roles r ON r.id = u.role_id
		WHERE u.id = $1
		LIMIT 1
	`, id).Scan(
		&u.ID, &u.RoleID, &u.RoleName, &u.Name, &u.Email,
		&u.PasswordHash, &u.IsActive, &u.CreatedAt, &u.UpdatedAt,
	)
	if errors.Is(err, pgx.ErrNoRows) {
		return nil, nil
	}
	if err != nil {
		return nil, err
	}
	return &u, nil
}

func FindRoleByName(ctx context.Context, pool *pgxpool.Pool, name string) (*models.RoleItem, error) {
	var r models.RoleItem
	err := pool.QueryRow(ctx, `SELECT id, name, description FROM roles WHERE name = $1 LIMIT 1`, name).
		Scan(&r.ID, &r.Name, &r.Description)
	if errors.Is(err, pgx.ErrNoRows) {
		return nil, nil
	}
	if err != nil {
		return nil, err
	}
	return &r, nil
}

func ListRoles(ctx context.Context, pool *pgxpool.Pool) ([]models.RoleItem, error) {
	rows, err := pool.Query(ctx, `SELECT id, name, description FROM roles ORDER BY id ASC`)
	if err != nil {
		return nil, err
	}
	defer rows.Close()

	var roles []models.RoleItem
	for rows.Next() {
		var r models.RoleItem
		if err := rows.Scan(&r.ID, &r.Name, &r.Description); err != nil {
			return nil, err
		}
		roles = append(roles, r)
	}
	return roles, rows.Err()
}

func CreateUser(ctx context.Context, pool *pgxpool.Pool, roleID int64, name, email, passwordHash string) (int64, error) {
	var id int64
	err := pool.QueryRow(ctx, `
		INSERT INTO users (role_id, name, email, password_hash, is_active)
		VALUES ($1, $2, $3, $4, TRUE)
		RETURNING id
	`, roleID, name, email, passwordHash).Scan(&id)
	return id, err
}

func ListUsers(ctx context.Context, pool *pgxpool.Pool) ([]models.UserWithRole, error) {
	rows, err := pool.Query(ctx, `
		SELECT u.id, u.role_id, r.name AS role_name, u.name, u.email,
		       u.password_hash, u.is_active, u.created_at, u.updated_at
		FROM users u
		INNER JOIN roles r ON r.id = u.role_id
		ORDER BY u.created_at DESC
	`)
	if err != nil {
		return nil, err
	}
	defer rows.Close()

	users := make([]models.UserWithRole, 0)
	for rows.Next() {
		var u models.UserWithRole
		if err := rows.Scan(
			&u.ID, &u.RoleID, &u.RoleName, &u.Name, &u.Email,
			&u.PasswordHash, &u.IsActive, &u.CreatedAt, &u.UpdatedAt,
		); err != nil {
			return nil, err
		}
		users = append(users, u)
	}
	return users, rows.Err()
}

func UpdateUserRole(ctx context.Context, pool *pgxpool.Pool, userID, roleID int64, isActive *bool) error {
	if isActive != nil {
		_, err := pool.Exec(ctx, `UPDATE users SET role_id = $1, is_active = $2 WHERE id = $3`, roleID, *isActive, userID)
		return err
	}
	_, err := pool.Exec(ctx, `UPDATE users SET role_id = $1 WHERE id = $2`, roleID, userID)
	return err
}

func CountUsers(ctx context.Context, pool *pgxpool.Pool) (int64, error) {
	var count int64
	err := pool.QueryRow(ctx, `SELECT COUNT(*) FROM users`).Scan(&count)
	return count, err
}
