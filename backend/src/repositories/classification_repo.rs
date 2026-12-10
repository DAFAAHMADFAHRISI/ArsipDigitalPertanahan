use sqlx::{MySql, MySqlPool, Transaction};

use crate::models::classification::ClassificationQueueItem;
use crate::utils::error::AppResult;

pub async fn create_classification_tx(
    tx: &mut Transaction<'_, MySql>,
    document_id: u64,
    version_id: u64,
    ocr_text: &str,
    extracted_entities: serde_json::Value,
    predicted_type: &str,
    confidence_score: f64,
    classifier_engine: &str,
    needs_verification: bool,
    status: &str,
) -> AppResult<u64> {
    let res = sqlx::query(
        r#"
        INSERT INTO classifications
            (document_id, version_id, ocr_text, extracted_entities, predicted_type,
             confidence_score, classifier_engine, needs_verification, status)
        VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)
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
    .execute(&mut **tx)
    .await?;

    Ok(res.last_insert_id())
}

pub async fn list_pending_classifications(
    pool: &MySqlPool,
) -> AppResult<Vec<ClassificationQueueItem>> {
    let items = sqlx::query_as::<_, ClassificationQueueItem>(
        r#"
        SELECT c.id AS classification_id, c.document_id, d.document_code, c.version_id,
               dv.original_file_name, dv.mime_type, c.ocr_text, c.extracted_entities,
               c.predicted_type, CAST(c.confidence_score AS DOUBLE) AS confidence_score,
               c.classifier_engine, c.needs_verification, c.status, c.created_at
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
    pool: &MySqlPool,
    id: u64,
) -> AppResult<Option<ClassificationQueueItem>> {
    let item = sqlx::query_as::<_, ClassificationQueueItem>(
        r#"
        SELECT c.id AS classification_id, c.document_id, d.document_code, c.version_id,
               dv.original_file_name, dv.mime_type, c.ocr_text, c.extracted_entities,
               c.predicted_type, CAST(c.confidence_score AS DOUBLE) AS confidence_score,
               c.classifier_engine, c.needs_verification, c.status, c.created_at
        FROM classifications c
        INNER JOIN documents d ON d.id = c.document_id
        INNER JOIN document_versions dv ON dv.id = c.version_id
        WHERE c.id = ?
        LIMIT 1
        "#,
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;

    Ok(item)
}

pub async fn verify_classification_tx(
    tx: &mut Transaction<'_, MySql>,
    classification_id: u64,
    document_id: u64,
    verifier_id: u64,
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
        "UPDATE classifications SET needs_verification = FALSE, status = ? WHERE id = ?",
    )
    .bind(new_class_status)
    .bind(classification_id)
    .execute(&mut **tx)
    .await?;

    sqlx::query(
        "UPDATE documents SET document_type = ?, status = 'VERIFIED' WHERE id = ?",
    )
    .bind(corrected_type)
    .bind(document_id)
    .execute(&mut **tx)
    .await?;

    sqlx::query(
        r#"
        INSERT INTO verification_logs
            (classification_id, document_id, verifier_id, original_type, corrected_type, is_approved, notes)
        VALUES (?, ?, ?, ?, ?, ?, ?)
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
