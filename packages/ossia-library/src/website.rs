//! Keep publication provenance and pending browser memory on newly created documents.
use crate::*;

/// Validated publication and the browser snapshot captured on first import.
pub struct WebsiteImport {
    pub slug: String,
    pub revision: ContentHash,
    pub snapshot: serde_json::Value,
    pub reverb: Option<Reverb>,
}

/// A pending snapshot survives a shutdown between publication and state restoration.
pub struct WebsiteDocument {
    pub id: DocumentId,
    pub pending: Option<serde_json::Value>,
}

impl Library {
    /// Find the most recent active copy, also when an older trashed copy was restored.
    pub fn website_document(&self, slug: &str) -> Result<Option<WebsiteDocument>> {
        let conn = self.db()?;
        let row: Option<(String, Option<String>)> = conn.query_row(
            "SELECT document_id, pending FROM website_imports w JOIN documents USING(document_id)
             WHERE slug=?1 AND deleted_at IS NULL ORDER BY w.rowid DESC LIMIT 1",
            [slug], |row| Ok((row.get(0)?,row.get(1)?)),
        ).optional().map_err(storage_error)?;
        row.map(|(id, pending)| {
            Ok(WebsiteDocument {
                id: id.parse().map_err(storage_error)?,
                pending: pending.map(db::decode).transpose()?,
            })
        })
        .transpose()
    }

    /// Record completion only after the memory store has accepted the snapshot.
    pub fn finish_website_import(&self, id: DocumentId) -> Result<()> {
        self.db()?
            .execute(
                "UPDATE website_imports SET pending=NULL WHERE document_id=?1",
                [id.to_string()],
            )
            .map_err(storage_error)?;
        Ok(())
    }

    /// Recover only the snapshot originally published with this exact document.
    pub fn pending_website_snapshot(&self, id: DocumentId) -> Result<Option<serde_json::Value>> {
        let body: Option<String> = self
            .db()?
            .query_row(
                "SELECT pending FROM website_imports WHERE document_id=?1 AND pending IS NOT NULL",
                [id.to_string()],
                |row| row.get(0),
            )
            .optional()
            .map_err(storage_error)?;
        body.map(db::decode).transpose()
    }
}

pub(super) fn record(tx: &Connection, id: DocumentId, website: &WebsiteImport) -> Result<()> {
    tx.execute(
        "INSERT INTO website_imports(document_id,slug,revision,pending) VALUES (?1,?2,?3,?4)",
        params![
            id.to_string(),
            website.slug,
            website.revision.as_str(),
            db::encode(&website.snapshot)?
        ],
    )
    .map_err(storage_error)?;
    Ok(())
}

#[cfg(test)]
#[path = "../tests/website.rs"]
mod tests;
