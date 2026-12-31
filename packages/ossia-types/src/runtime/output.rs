use crate::*;
use schemars::JsonSchema;
use ts_rs::TS;

/// Source fixed when an output task is submitted. Drafts are available only for Ossia packages.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, TS)]
#[serde(
    tag = "kind",
    rename_all = "kebab-case",
    rename_all_fields = "camelCase"
)]
pub enum OutputSource {
    Draft { document_id: DocumentId },
    Job { job_id: JobId },
    Version { version_id: VersionId },
}

/// Output file format for a source snapshot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "lowercase")]
pub enum OutputFormat {
    Ly,
    Ossia,
    Svg,
    Png,
    Pdf,
    Midi,
    Wav,
    MusicXml,
}

impl OutputFormat {
    /// A ZIP destination bundles PNG or SVG pages without changing the image format.
    pub fn is_page_archive(self, path: &std::path::Path) -> bool {
        matches!(self, Self::Svg | Self::Png)
            && path
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("zip"))
    }
}

/// Pages and measures are one-based (start <= end). System and staff indices are zero-based.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, TS)]
#[serde(
    tag = "kind",
    rename_all = "kebab-case",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum OutputCrop {
    Measures {
        #[schemars(extend("properties" = {"start": {"minimum": 1}, "end": {"minimum": 1}}))]
        range: MeasureRange,
        staff: Option<usize>,
    },
    System {
        #[schemars(range(min = 1))]
        page: u32,
        system_index: usize,
        staff: Option<usize>,
    },
}

/// Per-export choice for the WAV mix.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "camelCase")]
pub enum WavReverb {
    Off,
    #[serde(untagged)]
    Preset(Reverb),
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct OutputArgs {
    pub source: OutputSource,
    /// MusicXML writes one complete editable score. WAV renders the playback mix as 44.1 kHz stereo PCM.
    pub format: OutputFormat,
    /// One-based pages. PDF combines them in one file (default all). SVG/PNG write one file
    /// per page (default page 1, or all pages for ZIP). Multiple loose images return OutputBatchOutcome.
    #[schemars(length(min = 1), inner(range(min = 1)), extend("uniqueItems" = true))]
    pub pages: Option<Vec<u32>>,
    /// PNG width in pixels. Each image is limited to 16 million pixels.
    #[schemars(range(min = 1, max = 4096), extend("default" = 1600))]
    pub width: Option<u32>,
    /// PDF open password. Omit for an unprotected file.
    #[schemars(length(min = 1, max = 128))]
    pub pdf_password: Option<String>,
    /// PDF only. Convert text to vector paths for printing. Disables text search and copying.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub pdf_outline: Option<bool>,
    /// PNG quality. Use 100 or omit for lossless output. Values 1–99 quantize colors.
    #[schemars(range(min = 1, max = 100))]
    pub png_quality: Option<u8>,
    /// PNG only. Use a transparent background.
    #[schemars(extend("default" = false))]
    pub png_transparent: Option<bool>,
    /// Ossia draft/version only. Include annotations for the source and any included versions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub include_annotations: Option<bool>,
    /// Ossia draft/version only. Include saved versions up to the selected source.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub include_history: Option<bool>,
    /// PDF, SVG, PNG or Ossia draft/version. Include freehand drawings.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub include_drawing: Option<bool>,
    /// Absolute file path. For PNG/SVG, use a .zip suffix to archive full pages
    /// as <stem>-<page>.<format> in one OutputOutcome. Other image paths require one page.
    /// Mutually exclusive with outputDirectory.
    pub output_path: Option<String>,
    /// Absolute parent for a new SVG/PNG batch directory. Requires crop or explicit pages.
    pub output_directory: Option<String>,
    /// SVG/PNG only. Returns OutputBatchOutcome with one crop per affected page.
    /// An optional single-page filter in pages must match the system page for a system crop.
    pub crop: Option<OutputCrop>,
    /// Crop padding in staff spaces. Requires crop.
    #[schemars(range(min = 0, max = 16), extend("default" = 2))]
    pub padding_staff_spaces: Option<f64>,
    /// Whole MIDI only. Expand written repeats by default. Already unfolded MIDI is unchanged.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub expand_repeats: Option<bool>,
    /// MusicXML only. Omit unpaired slur endpoints and record warnings in the file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub omit_unpaired_slurs: Option<bool>,
    /// WAV only. Override the score’s reverb for this export. Omit to follow the score.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub reverb: Option<WavReverb>,
    /// MIDI/WAV only. Inclusive measures with 1 <= start <= end. Requires stable measure
    /// numbers without pickups or partial measures. MIDI uses the original repeat structure.
    #[schemars(extend("properties" = {"start": {"minimum": 1}, "end": {"minimum": 1}}))]
    pub audio_range: Option<MeasureRange>,
    /// Maximum milliseconds to wait for the job. Zero returns immediately.
    #[schemars(range(max = 30000), extend("default" = 0))]
    pub wait_ms: Option<u64>,
}

impl OutputArgs {
    /// Check package-only requests before acquiring a source or creating output files.
    pub fn validate_package_options(&self) -> Result<(), AppError> {
        if self.format != OutputFormat::Ossia {
            if matches!(self.source, OutputSource::Draft { .. }) {
                return Err(AppError::new(
                    ErrorCode::InvalidRequest,
                    "draft sources require format ossia",
                ));
            }
            if self.include_annotations.is_some() || self.include_history.is_some() {
                return Err(AppError::new(
                    ErrorCode::InvalidRequest,
                    "includeAnnotations and includeHistory require format ossia",
                ));
            }
            return Ok(());
        }
        if matches!(self.source, OutputSource::Job { .. })
            && [
                self.include_drawing,
                self.include_annotations,
                self.include_history,
            ]
            .contains(&Some(true))
        {
            return Err(AppError::new(
                ErrorCode::InvalidRequest,
                "Ossia attachments require a draft or version source",
            ));
        }
        if self.pages.is_some()
            || self.width.is_some()
            || self.pdf_password.is_some()
            || self.pdf_outline.is_some()
            || self.png_quality.is_some()
            || self.png_transparent.is_some()
            || self.output_directory.is_some()
            || self.crop.is_some()
            || self.padding_staff_spaces.is_some()
            || self.expand_repeats.is_some()
            || self.omit_unpaired_slurs.is_some()
            || self.reverb.is_some()
            || self.audio_range.is_some()
        {
            return Err(AppError::new(
                ErrorCode::InvalidRequest,
                "Ossia packages export one complete editable score",
            ));
        }
        Ok(())
    }
}

/// Notation affected by an export warning, independent of diagnostic wording.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "kebab-case")]
pub enum MusicXmlWarningKind {
    Slur,
    TerminalGrace,
    Articulation,
    Fingering,
    Breath,
    TrillLine,
    Glissando,
    Words,
    LayoutBreak,
    Rehearsal,
    #[default]
    #[serde(other)]
    Other,
}

/// MusicXML export warning with the original diagnostic fields on the wire.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, TS)]
pub struct MusicXmlDiagnostic {
    #[serde(default)]
    pub kind: MusicXmlWarningKind,
    #[serde(flatten)]
    pub diagnostic: Diagnostic,
}

/// Verified local output file and immutable provenance.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "camelCase")]
pub struct OutputOutcome {
    pub source: OutputSource,
    pub document_id: DocumentId,
    pub source_hash: ContentHash,
    pub engine_build_id: String,
    pub format: OutputFormat,
    pub page: Option<u32>,
    pub path: String,
    pub bytes: u64,
    pub sha256: ContentHash,
    pub media_type: String,
    /// Source-located conversion warnings, omitted for lossless exports.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub diagnostics: Option<Vec<MusicXmlDiagnostic>>,
}

/// One verified file produced by a visual crop batch.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "camelCase")]
pub struct OutputFile {
    pub page: u32,
    pub bounds: GeometryBounds,
    pub path: String,
    pub bytes: u64,
    pub sha256: ContentHash,
    pub media_type: String,
}

/// A complete, atomically published visual crop batch.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "camelCase")]
pub struct OutputBatchOutcome {
    pub source: OutputSource,
    pub document_id: DocumentId,
    pub source_hash: ContentHash,
    pub engine_build_id: String,
    pub format: OutputFormat,
    pub directory: String,
    pub files: Vec<OutputFile>,
}
