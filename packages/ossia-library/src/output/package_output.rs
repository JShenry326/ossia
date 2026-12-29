use crate::*;
use sha2::{Digest, Sha256};
use std::io::{Read, Seek};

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
        let (bytes, sha256) = artifacts::publish_new(path, context, |file| {
            self.write_with_context(&mut *file, context)?;
            // ZIP writers may seek to finish headers. Hash the final bytes, not the writes.
            context.report_progress("writing", None);
            file.rewind().map_err(storage_error)?;
            let mut digest = Sha256::new();
            let mut buffer = vec![0; 128 * 1024];
            let mut bytes = 0;
            loop {
                context.check()?;
                let n = file.read(&mut buffer).map_err(storage_error)?;
                if n == 0 {
                    break;
                }
                digest.update(&buffer[..n]);
                bytes += n as u64;
            }
            let hash = ContentHash::from_digest(digest.finalize().into());
            Ok((bytes, hash))
        })?;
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
