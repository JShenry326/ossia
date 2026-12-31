use super::*;
fn copy_title(conn: &Connection, title: &str) -> Result<String> {
    let mut query = conn
        .prepare("SELECT title FROM documents")
        .map_err(storage_error)?;
    let names = query
        .query_map([], |row| row.get::<_, String>(0))
        .map_err(storage_error)?
        .collect::<rusqlite::Result<HashSet<_>>>()
        .map_err(storage_error)?;
    let mut candidate = title.to_owned();
    let mut number = 2;
    while names.contains(&candidate) {
        let suffix = format!(" ({number})");
        candidate = title.chars().take(200 - suffix.len()).collect();
        candidate.push_str(&suffix);
        number += 1;
    }
    Ok(candidate)
}

impl Library {
    pub(crate) fn recover_score_copies(&self) -> Result<()> {
        let imports = self.store.path(STAGING)?;
        if !imports.exists() {
            return Ok(());
        }
        let conn = self.db()?;
        for item in fs::read_dir(imports).map_err(storage_error)? {
            let item = item.map_err(storage_error)?;
            let name = item.file_name();
            let name = name.to_string_lossy();
            if name.starts_with("copy-") && item.file_type().map_err(storage_error)?.is_dir() {
                fs::remove_dir_all(item.path()).map_err(storage_error)?;
            } else if let Some(id) = name
                .strip_prefix("publishing-")
                .and_then(|s| s.parse::<DocumentId>().ok())
            {
                let exists: bool = conn
                    .query_row(
                        "SELECT EXISTS(SELECT 1 FROM documents WHERE document_id=?1)",
                        [id.to_string()],
                        |r| r.get(0),
                    )
                    .map_err(storage_error)?;
                let destination = self.store.path(&format!("documents/{id}"))?;
                if !exists && destination.is_dir() {
                    fs::remove_dir_all(destination).map_err(storage_error)?;
                }
                fs::remove_file(item.path()).map_err(storage_error)?;
            }
        }
        Ok(())
    }
}

fn same_marks(a: &Marks, b: &Marks) -> bool {
    // Annotation IDs identify UI edit groups. Target bindings and text carry the actual content.
    a.strokes == b.strokes
        && a.notes.annotations.len() == b.notes.annotations.len()
        && a.notes
            .annotations
            .iter()
            .zip(&b.notes.annotations)
            .all(|(a, b)| a.text == b.text && a.targets == b.targets && a.boxes == b.boxes)
}

impl ScorePackage {
    fn matches(&self, conn: &Connection, id: DocumentId) -> Result<bool> {
        if self.is_basic() {
            return Ok(true);
        }
        let local = capture::marks(conn, id, self.source_hash(), None, &self.manifest)?;
        if !same_marks(&local, &self.entries.marks(&self.manifest, None)?) {
            return Ok(false);
        }
        if !self.manifest.history {
            return Ok(true);
        }
        let versions = capture::history(conn, id, None)?;
        if versions.len() != self.versions.len() {
            return Ok(false);
        }
        for (v, revision) in versions.iter().zip(&self.versions) {
            if Revision::from(v) != *revision {
                return Ok(false);
            }
            let local =
                capture::marks(conn, id, &v.source_hash, Some(v.version_id), &self.manifest)?;
            if !same_marks(&local, &self.entries.marks(&self.manifest, Some(v.seq))?) {
                return Ok(false);
            }
        }
        Ok(true)
    }
}

fn save_marks(
    conn: &Connection,
    id: DocumentId,
    hash: &ContentHash,
    version: Option<VersionId>,
    marks: &Marks,
    manifest: &Manifest,
) -> Result<()> {
    let mut scope = format!("package:{hash}");
    if let Some(version) = version {
        scope.push_str(&format!(":{version}"));
    }
    let save = |kind: &str, body: String| -> Result<()> {
        conn.execute(
            "INSERT INTO score_memory VALUES (?1,?2,?3,1,?4)",
            params![id.to_string(), scope, kind, body],
        )
        .map_err(storage_error)?;
        Ok(())
    };
    if manifest.annotations {
        save("annotations", db::encode(&marks.notes.annotations)?)?;
    }
    if manifest.drawing {
        let drawing = Drawing {
            revision: 1,
            strokes: marks.strokes.clone(),
        };
        let body = db::encode(&drawing)?;
        if version.is_none() {
            conn.execute(
                "INSERT INTO drawings VALUES (?1,1,?2)",
                params![id.to_string(), body],
            )
            .map_err(storage_error)?;
        }
        save("drawing", body)?;
    }
    Ok(())
}

impl Library {
    /// Compare only the currently selected source and explicitly included categories.
    pub fn find_score_package(&self, package: &ScorePackage) -> Result<Option<DocumentId>> {
        self.find_package_in(&*self.db()?, package)
    }

    fn find_package_in(
        &self,
        conn: &Connection,
        package: &ScorePackage,
    ) -> Result<Option<DocumentId>> {
        let mut stmt = conn
            .prepare(
                "SELECT document_id,source_path FROM documents
             WHERE deleted_at IS NULL ORDER BY updated_at DESC, rowid DESC",
            )
            .map_err(storage_error)?;
        let rows = stmt
            .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))
            .map_err(storage_error)?;
        for row in rows {
            let (id, path) = row.map_err(storage_error)?;
            let id = db::parse(id)?;
            // A working file may be dirty or edited by an external editor.
            // A missing/unreadable workspace cannot be an exact match.
            if self.store.path(&path).is_ok_and(|p| {
                p.metadata()
                    .is_ok_and(|m| m.is_file() && m.len() == package.source().len() as u64)
            }) && self
                .store
                .read_source(&path)
                .is_ok_and(|source| ContentHash::of(&source) == *package.source_hash())
                && package.matches(conn, id)?
            {
                return Ok(Some(id));
            }
        }
        Ok(None)
    }

    /// Drag/drop deliberately creates an independent copy, even on an exact match.
    pub fn import_score_copy(
        &self,
        file: &mut File,
        context: &RunContext,
        mut validate: impl FnMut(&mut Vec<SelectionAnnotation>) -> Result<()>,
        before_publish: impl FnOnce() -> Result<()>,
    ) -> Result<CopiedScore> {
        self.publish_package(
            ScorePackage::read_with_context(file, context)?,
            false,
            false,
            None,
            |items| {
                context.check()?;
                validate(items)
            },
            || {
                context.check()?;
                before_publish()
            },
        )
    }

    /// Resolve an offline package atomically against current workspaces, or publish a draft.
    pub fn import_score_package(
        &self,
        package: ScorePackage,
        zh: bool,
        validate: impl FnMut(&mut Vec<SelectionAnnotation>) -> Result<()>,
        before_publish: impl FnOnce() -> Result<()>,
    ) -> Result<CopiedScore> {
        self.publish_package(package, zh, true, None, validate, before_publish)
    }

    /// A verified website publication contains no marks. Record browser memory only on creation.
    pub fn import_website_package(
        &self,
        package: ScorePackage,
        zh: bool,
        website: &WebsiteImport,
        before_publish: impl FnOnce() -> Result<()>,
    ) -> Result<CopiedScore> {
        if !package.is_basic() {
            return Err(AppError::invalid("expected a basic website package"));
        }
        self.publish_package(package, zh, true, Some(website), |_| Ok(()), before_publish)
    }

    fn publish_package(
        &self,
        package: ScorePackage,
        zh: bool,
        deduplicate: bool,
        website: Option<&WebsiteImport>,
        mut validate: impl FnMut(&mut Vec<SelectionAnnotation>) -> Result<()>,
        before_publish: impl FnOnce() -> Result<()>,
    ) -> Result<CopiedScore> {
        let mut workspace = package.entries.marks(&package.manifest, None)?;
        validate(&mut workspace.notes.annotations)?;
        let mut conn = self.db()?;
        let tx = conn.transaction().map_err(storage_error)?;
        if deduplicate && let Some(id) = self.find_package_in(&tx, &package)? {
            return Ok(CopiedScore {
                document_id: id,
                title: db::document(&tx, id)?.title,
                workspace_hash: package.source_hash().clone(),
                annotations: vec![],
                existing: true,
            });
        }
        let id = DocumentId::new();
        let imports = self.store.path(STAGING)?;
        storage::ensure_directory(&imports)?;
        let staged = tempfile::Builder::new()
            .prefix("copy-")
            .tempdir_in(&imports)
            .map_err(storage_error)?;
        atomic_write(&staged.path().join("score.ly"), package.source())?;
        // A new document starts from the provided LY. Never transport the
        // author's imported original or any earlier unpublished source.
        let originals = staged.path().join("original");
        storage::ensure_directory(&originals)?;
        atomic_write(
            &originals.join(InputFormat::Ly.original_name()),
            package.source(),
        )?;
        storage::sync_directory(&originals)?;
        let title = copy_title(&tx, package.title(zh))?;
        let hash = self.store.put(package.source())?;
        db::record_content(&tx, &hash, package.source().len())?;
        tx.execute("INSERT INTO documents(document_id,title,input_format,source_path,initial_hash,created_at,updated_at)
                    VALUES (?1,?2,?3,?4,?5,?6,?6)",
            params![id.to_string(),title,db::encode(&InputFormat::Ly)?,format!("documents/{id}/score.ly"),hash.to_string(),db::now()]).map_err(storage_error)?;
        let mut parent = None;
        let mut seen = HashSet::from([&hash]);
        for revision in &package.versions {
            let mut marks = package
                .entries
                .marks(&package.manifest, Some(revision.seq))?;
            validate(&mut marks.notes.annotations)?;
            if seen.insert(&revision.source_hash) {
                let bytes = package
                    .entries
                    .get(&codec::source_path(&revision.source_hash))?;
                if self.store.put(&bytes)? != revision.source_hash {
                    return Err(storage_error("staged source changed"));
                }
                db::record_content(&tx, &revision.source_hash, bytes.len())?;
            }
            let version = Version {
                version_id: VersionId::new(),
                document_id: id,
                seq: revision.seq,
                parent_version_id: parent,
                source_hash: revision.source_hash.clone(),
                origin: revision.origin,
                author: revision.author.clone(),
                summary: revision.summary.clone(),
                created_at: revision.created_at.clone(),
            };
            db::publish_version(&tx, &version)?;
            parent = Some(version.version_id);
            save_marks(
                &tx,
                id,
                &version.source_hash,
                parent,
                &marks,
                &package.manifest,
            )?;
        }
        save_marks(&tx, id, &hash, None, &workspace, &package.manifest)?;
        let mut settings = package.settings();
        if let Some(website) = website {
            website::record(&tx, id, website)?;
            settings.reverb = website.reverb;
        }
        tx.execute(
            "INSERT INTO score_settings VALUES (?1,1,?2)",
            params![id.to_string(), db::encode(&settings)?],
        )
        .map_err(storage_error)?;
        let destination = self.store.path(&format!("documents/{id}"))?;
        let documents = self.store.path("documents")?;
        storage::ensure_directory(&documents)?;
        storage::sync_directory(staged.path())?;
        // Bridge filesystem publication and SQLite commit across a crash.
        let marker = imports.join(format!("publishing-{id}"));
        before_publish()?;
        atomic_write(&marker, b"")?;
        fs::rename(staged.path(), &destination).map_err(storage_error)?;
        storage::sync_directory(&documents)?;
        tx.commit().map_err(storage_error)?;
        let _ = fs::remove_file(marker);
        Ok(CopiedScore {
            document_id: id,
            title,
            workspace_hash: hash,
            annotations: workspace.notes.annotations,
            existing: false,
        })
    }

    /// Publish a first version only after the initial check has succeeded.
    /// Never advance an imported history or a concurrently edited draft.
    pub fn finish_score_package(&self, document: DocumentId, source: &ContentHash) -> Result<()> {
        let mut conn = self.db()?;
        let tx = conn.transaction().map_err(storage_error)?;
        let doc = db::document(&tx, document)?;
        if doc.head.is_some()
            || doc.initial_hash != *source
            || db::active_edit(&tx, document)?.is_some()
            || self.snapshot(&doc)?.source_hash() != source
        {
            return Ok(());
        }
        let version = db::next_version(
            &tx,
            &doc,
            source.clone(),
            VersionOrigin::Import,
            "Ossia",
            "Import",
        )?;
        db::publish_version(&tx, &version)?;
        tx.commit().map_err(storage_error)
    }
}
