use sqlx::{PgPool, Postgres, Transaction};

use crate::models::classification::ClassificationQueueItem;
use crate::utils::error::AppResult;

pub async fn create_classification_tx(
    tx: &mut Transaction<'_, Postgres>,
    document_id: i64,
    version_id: i64,
    ocr_text: &str,
    extracted_entities: serde_json::Value,
    predicted_type: &str,
    confidence_score: f64,
    classifier_engine: &str,
    needs_verification: bool,
    status: &str,
) -> AppResult<i64> {
    let (id,): (i64,) = sqlx::query_as(
        r#"
        INSERT INTO classifications
            (document_id, version_id, ocr_text, extracted_entities, predicted_type,
             confidence_score, classifier_engine, needs_verification, status)
        VALUES ($1, $2, $3, $4, $5::public.document_type_enum, $6, $7, $8, $9::public.classification_status_enum)
        RETURNING id
        "#,
    )
    .bind(document_id)
    .bind(version_id)
    .bind(ocr_text)
    .bind(extracted_entities)
    .bind(predicted_type)
    .bind(confidence_score)
    .bind(classifier_engine)
    .bind(needs_verification)
    .bind(status)
    .fetch_one(&mut **tx)
    .await?;

    Ok(id)
}

pub async fn list_pending_classifications(
    pool: &PgPool,
) -> AppResult<Vec<ClassificationQueueItem>> {
    let items = sqlx::query_as::<_, ClassificationQueueItem>(
        r#"
        SELECT c.id AS classification_id, c.document_id, d.document_code, c.version_id,
               dv.original_file_name, dv.mime_type, c.ocr_text, c.extracted_entities,
               c.predicted_type::TEXT AS predicted_type,
               c.confidence_score::DOUBLE PRECISION AS confidence_score,
               c.classifier_engine, c.needs_verification, c.status::TEXT AS status, c.created_at
        FROM classifications c
        INNER JOIN documents d ON d.id = c.document_id
        INNER JOIN document_versions dv ON dv.id = c.version_id
        WHERE c.needs_verification = TRUE AND c.status = 'PENDING'
        ORDER BY c.created_at ASC
        "#,
    )
    .fetch_all(pool)
    .await?;

    Ok(items)
}

pub async fn get_classification_by_id(
    pool: &PgPool,
    id: i64,
) -> AppResult<Option<ClassificationQueueItem>> {
    let item = sqlx::query_as::<_, ClassificationQueueItem>(
        r#"
        SELECT c.id AS classification_id, c.document_id, d.document_code, c.version_id,
               dv.original_file_name, dv.mime_type, c.ocr_text, c.extracted_entities,
               c.predicted_type::TEXT AS predicted_type,
               c.confidence_score::DOUBLE PRECISION AS confidence_score,
               c.classifier_engine, c.needs_verification, c.status::TEXT AS status, c.created_at
        FROM classifications c
        INNER JOIN documents d ON d.id = c.document_id
        INNER JOIN document_versions dv ON dv.id = c.version_id
        WHERE c.id = $1
        LIMIT 1
        "#,
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;

    Ok(item)
}

pub async fn verify_classification_tx(
    tx: &mut Transaction<'_, Postgres>,
    classification_id: i64,
    document_id: i64,
    verifier_id: i64,
    original_type: &str,
    corrected_type: &str,
    is_approved: bool,
    notes: Option<&str>,
) -> AppResult<()> {
    let new_class_status = if is_approved && original_type == corrected_type {
        "VERIFIED"
    } else {
        "CORRECTED"
    };

    sqlx::query(
        "UPDATE classifications SET needs_verification = FALSE, status = $1::public.classification_status_enum WHERE id = $2",
    )
    .bind(new_class_status)
    .bind(classification_id)
    .execute(&mut **tx)
    .await?;

    sqlx::query(
        "UPDATE documents SET document_type = $1::public.document_type_enum, status = 'VERIFIED' WHERE id = $2",
    )
    .bind(corrected_type)
    .bind(document_id)
    .execute(&mut **tx)
    .await?;

    sqlx::query(
        r#"
        INSERT INTO verification_logs
            (classification_id, document_id, verifier_id, original_type, corrected_type, is_approved, notes)
        VALUES ($1, $2, $3, $4::public.document_type_enum, $5::public.document_type_enum, $6, $7)
        "#,
    )
    .bind(classification_id)
    .bind(document_id)
    .bind(verifier_id)
    .bind(original_type)
    .bind(corrected_type)
    .bind(is_approved)
    .bind(notes)
    .execute(&mut **tx)
    .await?;

    Ok(())
}
