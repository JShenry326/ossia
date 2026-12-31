use crate::*;

impl Library {
    /// Resolve one immutable source for a queued or synchronous export.
    pub fn output_snapshot(&self, args: &OutputArgs) -> Result<SourceSnapshot> {
        args.validate_package_options()?;
        match args.source {
            OutputSource::Draft { document_id } => self.source_snapshot(document_id),
            OutputSource::Version { version_id } => self.version_snapshot(version_id),
            OutputSource::Job { job_id } => {
                let (job, _) = self.checked_job(job_id)?;
                self.job_snapshot(job.job_id)?
                    .ok_or_else(|| AppError::invalid("output source job has no snapshot"))
            }
        }
    }
}

impl ScorePackage {
    /// Stream the captured package to a sibling temporary file and publish without replacement.
    pub fn publish_output(
        &self,
        source: &OutputSource,
        document_id: DocumentId,
        engine_build_id: &str,
        path: &Path,
        context: &RunContext,
    ) -> Result<OutputOutcome> {
        context.report_progress("packaging", None);
        let (bytes, sha256) =
            super::publish_archive(path, context, |file| self.write_with_context(file, context))?;
        Ok(OutputOutcome {
            diagnostics: None,
            source: source.clone(),
            document_id,
            source_hash: self.source_hash().clone(),
            engine_build_id: engine_build_id.to_owned(),
            format: OutputFormat::Ossia,
            page: None,
            path: path_text(path),
            bytes,
            sha256,
            media_type: "application/octet-stream".into(),
        })
    }
}
