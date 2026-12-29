use crate::*;

/// Input formats supported by local score recognition.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema, ts_rs::TS,
)]
#[serde(rename_all = "lowercase")]
pub enum OmrSourceFormat {
    Pdf,
    Png,
    Jpeg,
    Tiff,
}

impl From<OmrSourceFormat> for InputFormat {
    fn from(format: OmrSourceFormat) -> Self {
        match format {
            OmrSourceFormat::Pdf => Self::Pdf,
            OmrSourceFormat::Png => Self::Png,
            OmrSourceFormat::Jpeg => Self::Jpeg,
            OmrSourceFormat::Tiff => Self::Tiff,
        }
    }
}

impl TryFrom<InputFormat> for OmrSourceFormat {
    type Error = AppError;

    fn try_from(format: InputFormat) -> Result<Self, Self::Error> {
        match format {
            InputFormat::Pdf => Ok(Self::Pdf),
            InputFormat::Png => Ok(Self::Png),
            InputFormat::Jpeg => Ok(Self::Jpeg),
            InputFormat::Tiff => Ok(Self::Tiff),
            _ => Err(AppError::unsupported(
                "input format is not supported by OMR",
            )),
        }
    }
}

/// Download state for the local Audiveris installation.
#[derive(Debug, Clone, Default, Serialize, Deserialize, schemars::JsonSchema, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct AudiverisInstallStatus {
    pub description_key: crate::DependencyDescriptionKey,
    /// Whether installation is supported on this platform.
    pub supported: bool,
    /// A managed executable exists; this does not indicate service availability.
    pub installed: bool,
    /// Version of the installed executable, if any.
    pub installed_version: Option<String>,
    /// Version offered for installation or update.
    pub target_version: Option<String>,
    /// A newer compatible release is available for manual installation.
    pub update_available: bool,
    /// Installation is in progress, including extraction after download.
    pub downloading: bool,
    /// Downloaded package bytes as an integer percentage.
    pub progress: u8,
    pub error: Option<String>,
    /// Failure to remove an obsolete installation after an update.
    pub cleanup_error: Option<String>,
}

/// OCR language data supported by the local Audiveris integration.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, schemars::JsonSchema, ts_rs::TS,
)]
#[serde(rename_all = "snake_case")]
pub enum AudiverisLanguage {
    Eng,
    ChiSim,
}

/// Installation and download state of one OCR language.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct AudiverisLanguageStatus {
    pub description_key: crate::DependencyDescriptionKey,
    pub language: AudiverisLanguage,
    /// User-selected language, independently of download or OCR availability.
    pub enabled: bool,
    /// The managed data file exists and has the size of a supported release.
    pub installed: bool,
    /// Identified installed tessdata release.
    pub installed_version: Option<String>,
    /// Tessdata release offered for installation or update.
    pub target_version: String,
    /// A newer compatible release is available for manual installation.
    pub update_available: bool,
    /// The language download is in progress.
    pub downloading: bool,
    /// Downloaded data bytes as an integer percentage.
    pub progress: u8,
    pub error: Option<String>,
}
