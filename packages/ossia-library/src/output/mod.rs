mod audio_output;
pub(crate) mod crop_output;
pub(crate) mod drawing_output;
mod package_output;
pub(crate) mod page_output;

use crate::*;
use sha2::{Digest, Sha256};
use std::io::{Read, Seek};

fn publish_archive(
    path: &Path,
    context: &RunContext,
    write: impl FnOnce(&mut File) -> Result<()>,
) -> Result<(u64, ContentHash)> {
    artifacts::publish_new(path, context, |file| {
        write(file)?;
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
    })
}
