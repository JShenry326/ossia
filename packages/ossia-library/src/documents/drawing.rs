use crate::*;

#[cfg(test)]
#[path = "../../tests/documents/drawing.rs"]
mod tests;

impl Library {
    pub(crate) fn drawing_for_output(
        &self,
        engine: &dyn EngineBackend,
        request: &OutputArgs,
    ) -> Result<Option<Drawing>> {
        if request.include_drawing != Some(true) {
            return Ok(None);
        }
        if !matches!(
            request.format,
            OutputFormat::Pdf | OutputFormat::Png | OutputFormat::Svg
        ) {
            return Err(AppError::invalid(
                "includeDrawing supports only PDF, PNG and SVG",
            ));
        }
        let snapshot = self.output_snapshot(request)?;
        self.visual_output_drawing(engine, &snapshot, &request.source)
            .map(Some)
    }

    /// Freeze the same version-specific ink for single files, page batches and queued jobs.
    pub fn visual_output_drawing(
        &self,
        engine: &dyn EngineBackend,
        snapshot: &SourceSnapshot,
        source: &OutputSource,
    ) -> Result<Drawing> {
        match source {
            OutputSource::Version { version_id } => {
                self.version_ink(snapshot.document_id(), snapshot.source_hash(), *version_id)
            }
            OutputSource::Job { .. } => self.drawing_for_snapshot(engine, snapshot),
            OutputSource::Draft { .. } => {
                Err(AppError::invalid("draft sources require format ossia"))
            }
        }
    }

    /// Only export ink attached to the requested score source and engraving.
    /// Libraries without a recorded render keep their original shared drawing.
    pub fn drawing_for_snapshot(
        &self,
        engine: &dyn EngineBackend,
        snapshot: &SourceSnapshot,
    ) -> Result<Drawing> {
        let id = snapshot.document_id();
        let active = self.score_memory(id, "", &["active"])?;
        let key = artifacts::render_identity(
            id,
            snapshot.source_hash(),
            engine.build_id(),
            &ossia_engine::render_options_hash(true),
        );
        if active["active"]
            .as_str()
            .is_none_or(|value| value == key.as_str())
        {
            return self.drawing(id);
        }
        self.drawing_for_render(id, &key, None)
    }

    /// Read the shared freehand drawing for an active document.
    pub fn drawing(&self, document: DocumentId) -> Result<Drawing> {
        let conn = self.db()?;
        db::document(&conn, document)?;
        read_live(&conn, document)
    }

    /// Atomically replace a drawing if its expected revision is current.
    pub fn save_drawing(&self, document: DocumentId, drawing: Drawing) -> Result<Drawing> {
        let mut conn = self.db()?;
        let tx = conn.transaction().map_err(storage_error)?;
        let doc = db::document(&tx, document)?;
        let active: Option<String> = tx
            .query_row(
                "SELECT body FROM score_memory WHERE document_id=?1 AND scope='' AND kind='active'",
                [document.to_string()],
                |row| row.get(0),
            )
            .optional()
            .map_err(storage_error)?;
        // A newly copied score may be edited before it has an active render.
        let scope = match active {
            Some(body) => db::decode(body)?,
            None => format!("package:{}", self.snapshot(&doc)?.source_hash()),
        };
        let drawing = save_live(&tx, document, &scope, drawing)?;
        tx.commit().map_err(storage_error)?;
        Ok(drawing)
    }
}

pub(crate) fn read_live(conn: &Connection, document: DocumentId) -> Result<Drawing> {
    let body: Option<String> = conn
        .query_row(
            "SELECT body FROM drawings WHERE document_id=?1",
            [document.to_string()],
            |row| row.get(0),
        )
        .optional()
        .map_err(storage_error)?;
    body.map(db::decode).transpose().map(|drawing| {
        drawing.unwrap_or(Drawing {
            revision: 0,
            strokes: Vec::new(),
        })
    })
}

pub(super) fn save_live(
    tx: &Connection,
    document: DocumentId,
    scope: &str,
    mut drawing: Drawing,
) -> Result<Drawing> {
    validate(&drawing)?;
    let revision: Option<i64> = tx
        .query_row(
            "SELECT revision FROM drawings WHERE document_id=?1",
            [document.to_string()],
            |row| row.get(0),
        )
        .optional()
        .map_err(storage_error)?;
    if u64::try_from(revision.unwrap_or(0)).map_err(storage_error)? != drawing.revision {
        return Err(conflict("drawing has changed; reload before saving"));
    }
    drawing.revision = drawing
        .revision
        .checked_add(1)
        .filter(|revision| *revision <= i64::MAX as u64)
        .ok_or_else(|| conflict("drawing revision overflow"))?;
    let body = db::encode(&drawing)?;
    tx.execute(
            "INSERT INTO drawings(document_id,revision,body) VALUES (?1,?2,?3) ON CONFLICT(document_id) DO UPDATE SET revision=excluded.revision,body=excluded.body",
            params![document.to_string(), drawing.revision as i64, body],
        ).map_err(storage_error)?;
    super::memory::update_head_marks(tx, document, scope, "drawing", &body)?;
    Ok(drawing)
}

pub(crate) fn validate(drawing: &Drawing) -> Result<()> {
    if drawing.strokes.len() > MAX_DRAWING_STROKES
        || drawing.strokes.iter().any(|stroke| {
            stroke.page == 0
                || !stroke.width.is_finite()
                || stroke.width <= 0.0
                || stroke.width > 1.0
                || stroke.points.is_empty()
                || stroke.points.len() > MAX_STROKE_POINTS
                || stroke.points.iter().any(|point| {
                    !point.x.is_finite()
                        || !point.y.is_finite()
                        || !(0.0..=1.0).contains(&point.x)
                        || !(0.0..=1.0).contains(&point.y)
                })
        })
    {
        return Err(AppError::invalid("invalid drawing"));
    }
    Ok(())
}
