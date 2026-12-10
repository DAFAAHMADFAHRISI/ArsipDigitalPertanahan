use sqlx::PgPool;

use crate::models::user::{RoleItem, UserWithRole};
use crate::utils::error::AppResult;

pub async fn find_user_by_email(pool: &PgPool, email: &str) -> AppResult<Option<UserWithRole>> {
    let user = sqlx::query_as::<_, UserWithRole>(
        r#"
        SELECT u.id, u.role_id, r.name AS role_name, u.name, u.email,
               u.password_hash, u.is_active, u.created_at, u.updated_at
        FROM users u
        INNER JOIN roles r ON r.id = u.role_id
        WHERE u.email = $1
        LIMIT 1
        "#,
    )
    .bind(email)
    .fetch_optional(pool)
    .await?;

    Ok(user)
}

pub async fn find_user_by_id(pool: &PgPool, id: i64) -> AppResult<Option<UserWithRole>> {
    let user = sqlx::query_as::<_, UserWithRole>(
        r#"
        SELECT u.id, u.role_id, r.name AS role_name, u.name, u.email,
               u.password_hash, u.is_active, u.created_at, u.updated_at
        FROM users u
        INNER JOIN roles r ON r.id = u.role_id
        WHERE u.id = $1
        LIMIT 1
        "#,
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;

    Ok(user)
}

pub async fn find_role_by_name(pool: &PgPool, role_name: &str) -> AppResult<Option<RoleItem>> {
    let role = sqlx::query_as::<_, RoleItem>(
        "SELECT id, name, description FROM roles WHERE name = $1 LIMIT 1",
    )
    .bind(role_name)
    .fetch_optional(pool)
    .await?;

    Ok(role)
}

pub async fn list_roles(pool: &PgPool) -> AppResult<Vec<RoleItem>> {
    let roles = sqlx::query_as::<_, RoleItem>("SELECT id, name, description FROM roles ORDER BY id ASC")
        .fetch_all(pool)
        .await?;
    Ok(roles)
}

pub async fn create_user(
    pool: &PgPool,
    role_id: i64,
    name: &str,
    email: &str,
    password_hash: &str,
) -> AppResult<i64> {
    let (id,): (i64,) = sqlx::query_as(
        "INSERT INTO users (role_id, name, email, password_hash, is_active) VALUES ($1, $2, $3, $4, TRUE) RETURNING id",
    )
    .bind(role_id)
    .bind(name)
    .bind(email)
    .bind(password_hash)
    .fetch_one(pool)
    .await?;

    Ok(id)
}

pub async fn list_users(pool: &PgPool) -> AppResult<Vec<UserWithRole>> {
    let users = sqlx::query_as::<_, UserWithRole>(
        r#"
        SELECT u.id, u.role_id, r.name AS role_name, u.name, u.email,
               u.password_hash, u.is_active, u.created_at, u.updated_at
        FROM users u
        INNER JOIN roles r ON r.id = u.role_id
        ORDER BY u.created_at DESC
        "#,
    )
    .fetch_all(pool)
    .await?;

    Ok(users)
}

pub async fn update_user_role(
    pool: &PgPool,
    user_id: i64,
    role_id: i64,
    is_active: Option<bool>,
) -> AppResult<u64> {
    let res = if let Some(active) = is_active {
        sqlx::query("UPDATE users SET role_id = $1, is_active = $2 WHERE id = $3")
            .bind(role_id)
            .bind(active)
            .bind(user_id)
            .execute(pool)
            .await?
    } else {
        sqlx::query("UPDATE users SET role_id = $1 WHERE id = $2")
            .bind(role_id)
            .bind(user_id)
            .execute(pool)
            .await?
    };

    Ok(res.rows_affected())
}

pub async fn count_users(pool: &PgPool) -> AppResult<i64> {
    let (count,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM users")
        .fetch_one(pool)
        .await?;
    Ok(count)
}
