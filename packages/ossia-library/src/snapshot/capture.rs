use super::*;

#[derive(Default)]
struct Options {
    version: Option<VersionId>,
    annotations: bool,
    drawing: bool,
    history: bool,
}

pub(super) fn history(conn: &Connection, id: DocumentId, end: Option<u64>) -> Result<Vec<Version>> {
    history_with_context(conn, id, end, None)
}

fn history_with_context(
    conn: &Connection,
    id: DocumentId,
    end: Option<u64>,
    context: Option<&RunContext>,
) -> Result<Vec<Version>> {
    let mut stmt = conn
        .prepare("SELECT body FROM versions WHERE document_id=?1 AND seq<=?2 ORDER BY seq")
        .map_err(storage_error)?;
    stmt.query_map(
        params![id.to_string(), end.unwrap_or(i64::MAX as u64) as i64],
        |row| row.get(0),
    )
    .map_err(storage_error)?
    .enumerate()
    .map(|(index, row)| {
        if let Some(context) = context {
            context.check()?;
            codec::validate_history_length(index + 1)?;
        }
        db::decode(row.map_err(storage_error)?)
    })
    .collect()
}

fn read<T: serde::de::DeserializeOwned>(
    conn: &Connection,
    id: DocumentId,
    scope: &str,
    kind: &str,
) -> Result<Option<T>> {
    let value = conn
        .query_row(
            "SELECT body FROM score_memory WHERE document_id=?1 AND scope=?2 AND kind=?3",
            params![id.to_string(), scope, kind],
            |row| row.get::<_, String>(0),
        )
        .optional()
        .map_err(storage_error)?;
    value.map(db::decode).transpose().map(Option::flatten)
}

pub(super) fn marks(
    conn: &Connection,
    id: DocumentId,
    hash: &ContentHash,
    version: Option<VersionId>,
    manifest: &Manifest,
) -> Result<Marks> {
    if !manifest.annotations && !manifest.drawing {
        return Ok(Marks::default());
    }
    let scopes = mark_scopes(conn, id, hash, version)?;
    let mut result = Marks::default();
    if manifest.annotations {
        for scope in &scopes {
            if let Some(items) = read(conn, id, scope, "annotations")? {
                result.notes.annotations = items;
                break;
            }
        }
    }
    if manifest.drawing {
        result.strokes = read_ink(conn, id, version, &scopes)?.strokes;
    }
    Ok(result)
}

fn mark_scopes(
    conn: &Connection,
    id: DocumentId,
    hash: &ContentHash,
    version: Option<VersionId>,
) -> Result<Vec<String>> {
    let mut keys = Vec::new();
    let mut stmt = conn
        .prepare(
            "SELECT engine_build_id,options_hash FROM renders
         WHERE document_id=?1 AND source_hash=?2 ORDER BY last_used_at DESC",
        )
        .map_err(storage_error)?;
    for row in stmt
        .query_map(params![id.to_string(), hash.as_str()], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })
        .map_err(storage_error)?
    {
        let (engine, options) = row.map_err(storage_error)?;
        keys.push(artifacts::render_identity(id, hash, &engine, &options.try_into()?).to_string());
    }
    // A package can be imported or copied before its first successful render.
    let source_scope = format!("package:{hash}");
    if let Some(key) = read::<String>(conn, id, &source_scope, "lastRender")?
        && !keys.contains(&key)
    {
        keys.push(key);
    }
    keys.push(source_scope);
    let mut scopes = Vec::new();
    if let Some(version) = version {
        scopes.extend(keys.iter().map(|key| format!("{key}:{version}")));
    }
    scopes.extend(keys);
    Ok(scopes)
}

fn read_ink(
    conn: &Connection,
    id: DocumentId,
    version: Option<VersionId>,
    scopes: &[String],
) -> Result<Drawing> {
    let active: Option<String> = read(conn, id, "", "active")?;
    for scope in scopes {
        if active.as_ref() == Some(scope) || (active.is_none() && version.is_none()) {
            return documents::drawing::read_live(conn, id);
        }
        if let Some(drawing) = read(conn, id, scope, "drawing")? {
            return Ok(drawing);
        }
    }
    // Before a first render the library may already have live pen strokes.
    if active.is_none() && db::document(conn, id)?.head == version {
        return documents::drawing::read_live(conn, id);
    }
    Ok(Drawing {
        revision: 0,
        strokes: Vec::new(),
    })
}

impl Library {
    /// Visual output and portable snapshots use the same version-specific ink,
    /// even after eviction of the corresponding render artifacts.
    pub(crate) fn version_ink(
        &self,
        id: DocumentId,
        hash: &ContentHash,
        version: VersionId,
    ) -> Result<Drawing> {
        let conn = self.db()?;
        let scopes = mark_scopes(&conn, id, hash, Some(version))?;
        read_ink(&conn, id, Some(version), &scopes)
    }
}

impl ScorePackage {
    fn add_marks(&mut self, seq: Option<u64>, data: Marks) -> Result<()> {
        if self.manifest.annotations {
            data.notes.check_limits()?;
            self.entries.add(
                codec::notes_path(seq),
                &serde_json::to_vec(&data.notes).map_err(storage_error)?,
            )?;
        }
        if self.manifest.drawing {
            let drawing = Drawing {
                revision: 1,
                strokes: data.strokes,
            };
            documents::drawing::validate(&drawing)?;
            self.entries.add(
                codec::ink_path(seq),
                &serde_json::to_vec(&drawing.strokes).map_err(storage_error)?,
            )?;
        }
        Ok(())
    }
}

/// An immutable source and pinned SQLite read view for queued package exports.
/// A dedicated WAL reader lets writers continue and releases its view on drop.
pub struct PackageCapture {
    conn: Connection,
    id: DocumentId,
    package: ScorePackage,
    version: Option<VersionId>,
}

impl Library {
    /// Pin the source and attachment state at submission without enumerating history.
    pub fn prepare_score_package(
        &self,
        snapshot: &SourceSnapshot,
        args: &OutputArgs,
    ) -> Result<PackageCapture> {
        args.validate_package_options()?;
        let version = match args.source {
            OutputSource::Version { version_id } => Some(version_id),
            OutputSource::Job { .. } => None,
            OutputSource::Draft { document_id } => {
                if document_id != snapshot.document_id() {
                    return Err(conflict("draft belongs to another score"));
                }
                None
            }
        };
        self.capture(
            snapshot,
            Options {
                version,
                annotations: args.include_annotations == Some(true),
                drawing: args.include_drawing == Some(true),
                history: args.include_history == Some(true),
            },
        )
    }

    /// Drag transfers use the same package with all portable data included.
    pub fn export_score_copy(
        &self,
        id: DocumentId,
        file: &mut File,
        context: &RunContext,
    ) -> Result<()> {
        let source = self.source_snapshot(id)?;
        let capture = self.capture(
            &source,
            Options {
                annotations: true,
                drawing: true,
                history: true,
                ..Default::default()
            },
        )?;
        let package = self.collect_score_package(capture, context)?;
        file.set_len(0).map_err(storage_error)?;
        file.rewind().map_err(storage_error)?;
        package.write_with_context(&mut *file, context)?;
        file.rewind().map_err(storage_error)
    }

    fn capture(&self, snapshot: &SourceSnapshot, options: Options) -> Result<PackageCapture> {
        let id = snapshot.document_id();
        let conn = Connection::open_with_flags(
            self.store.path(storage::DATABASE)?,
            rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
        )
        .map_err(storage_error)?;
        // BEGIN alone is deferred. Reading the document below pins the snapshot now.
        conn.execute_batch("BEGIN").map_err(storage_error)?;
        let doc = db::document(&conn, id)?;
        let selected = options.version.map(|v| db::version(&conn, v)).transpose()?;
        if selected
            .as_ref()
            .is_some_and(|v| v.document_id != id || &v.source_hash != snapshot.source_hash())
        {
            return Err(conflict("version does not match source snapshot"));
        }
        let settings: Option<String> = conn
            .query_row(
                "SELECT body FROM score_settings WHERE document_id=?1",
                [id.to_string()],
                |row| row.get(0),
            )
            .optional()
            .map_err(storage_error)?;
        let instruments = settings
            .map(db::decode::<ScoreSettings>)
            .transpose()?
            .unwrap_or_default()
            .instruments;
        let mut package = ScorePackage::basic(
            snapshot.bytes().to_vec(),
            doc.title.clone(),
            doc.title,
            instruments,
        )?;
        package.manifest.annotations = options.annotations;
        package.manifest.drawing = options.drawing;
        // A successful first check may create a head on the receiving side.
        // No prior versions means there is no history to ship or compare.
        package.manifest.history = options.history && doc.head.is_some();
        package.manifest.selected_version =
            selected.filter(|_| package.manifest.history).map(|v| v.seq);
        Ok(PackageCapture {
            conn,
            id,
            package,
            version: options.version,
        })
    }

    /// Stage only the requested attachments on the worker, checking cancellation
    /// between revisions. Content objects are immutable while jobs are active.
    pub fn collect_score_package(
        &self,
        capture: PackageCapture,
        context: &RunContext,
    ) -> Result<ScorePackage> {
        context.check()?;
        let PackageCapture {
            conn,
            id,
            mut package,
            version,
        } = capture;
        let root = marks(&conn, id, package.source_hash(), version, &package.manifest)?;
        context.check()?;
        package.add_marks(None, root)?;
        if package.manifest.history {
            let end = package.manifest.selected_version;
            let mut seen = HashSet::new();
            let versions = history_with_context(&conn, id, end, Some(context))?;
            let total = versions.len() as u32;
            for (index, v) in versions.into_iter().enumerate() {
                context.check()?;
                context.report_progress("preparing", Some((index as u32, total)));
                if Some(v.seq) != end {
                    let data = marks(
                        &conn,
                        id,
                        &v.source_hash,
                        Some(v.version_id),
                        &package.manifest,
                    )?;
                    context.check()?;
                    package.add_marks(Some(v.seq), data)?;
                }
                if &v.source_hash != package.source_hash() && seen.insert(v.source_hash.clone()) {
                    context.check()?;
                    let bytes = self.store.get(&v.source_hash)?;
                    codec::validate_source(&bytes, &v.source_hash)?;
                    package
                        .entries
                        .add(codec::source_path(&v.source_hash), &bytes)?;
                }
                package.versions.push(Revision::from(&v));
            }
            context.report_progress("preparing", Some((total, total)));
            context.check()?;
            package.entries.add(
                "history/versions.json".into(),
                &serde_json::to_vec(&package.versions).map_err(storage_error)?,
            )?;
        }
        Ok(package)
    }
}

#[cfg(test)]
#[path = "../../tests/snapshot/capture.rs"]
mod tests;
