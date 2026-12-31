use super::{retain_musicxml, services};
use crate::UiPreferences;

#[test]
fn retains_omr_musicxml_by_input_hash() {
    let home = tempfile::tempdir().unwrap();
    let path = retain_musicxml(home.path(), b"pdf", b"<score-partwise/>", "audiveris").unwrap();
    assert!(path.starts_with(home.path().join("imports/omr")));
    assert_eq!(std::fs::read(path).unwrap(), b"<score-partwise/>");
}

#[test]
fn selects_only_enabled_local_services() {
    use crate::preferences;
    use services::{list, select};
    let home = tempfile::tempdir().unwrap();
    assert_eq!(
        select(home.path(), None).unwrap_err().code,
        crate::ErrorCode::OmrNotConfigured
    );
    let mut preferences = UiPreferences {
        audiveris_enabled: true,
        ..UiPreferences::default()
    };
    preferences::save(home.path(), &preferences).unwrap();
    assert_eq!(select(home.path(), None).unwrap(), "audiveris");
    preferences.homr_enabled = true;
    preferences::save(home.path(), &preferences).unwrap();
    let error = select(home.path(), None).unwrap_err();
    assert_eq!(error.detail.unwrap()["reason"], "model-service-required");
    assert_eq!(select(home.path(), Some("homr")).unwrap(), "homr");
    assert_eq!(select(home.path(), Some("audiveris")).unwrap(), "audiveris");
    assert!(select(home.path(), Some("custom")).is_err());
    let services = serde_json::to_string(&list(home.path()).unwrap()).unwrap();
    assert!(!services.contains("remote"));
    assert!(services.contains("score_transcription"));
}

#[test]
fn distinct_transcription_results_are_retained_independently() {
    let home = tempfile::tempdir().unwrap();
    let first = retain_musicxml(home.path(), b"pdf", b"<a/>", "audiveris").unwrap();
    let second = retain_musicxml(home.path(), b"pdf", b"<b/>", "homr").unwrap();
    let third = retain_musicxml(home.path(), b"pdf", b"<c/>", "audiveris").unwrap();
    assert_ne!(first, second);
    assert_ne!(first, third);
    assert_eq!(std::fs::read(first).unwrap(), b"<a/>");
    assert_eq!(std::fs::read(second).unwrap(), b"<b/>");
    assert_eq!(std::fs::read(third).unwrap(), b"<c/>");
}

#[cfg(target_os = "macos")]
#[test]
fn local_transcription_executes_installed_tool_and_returns_warning_without_ocr() {
    use std::os::unix::fs::PermissionsExt;
    let home = tempfile::tempdir().unwrap();
    let executable = home
        .path()
        .join("models/omr/audiveris/5.11.0/Audiveris.app/Contents/MacOS/Audiveris");
    std::fs::create_dir_all(executable.parent().unwrap()).unwrap();
    std::fs::write(&executable, "#!/bin/sh\nwhile [ \"$1\" != '-output' ]; do shift; done\nmkdir -p \"$2\"\nprintf '<score-partwise/>' > \"$2/test.xml\"\n").unwrap();
    std::fs::set_permissions(&executable, std::fs::Permissions::from_mode(0o755)).unwrap();
    let preferences = UiPreferences {
        audiveris_enabled: true,
        ..UiPreferences::default()
    };
    crate::preferences::save(home.path(), &preferences).unwrap();
    let mut context = ossia_engine::RunContext::default();
    context.model_service = Some("audiveris".into());
    let error = super::transcribe(
        home.path(),
        ossia_types::OmrSourceFormat::Pdf,
        b"invalid",
        &context,
    )
    .unwrap_err();
    assert_eq!(error.code, crate::ErrorCode::InvalidInput);
    let (xml, diagnostics) = super::transcribe(
        home.path(),
        ossia_types::OmrSourceFormat::Pdf,
        b"%PDF-1.7\n%%EOF",
        &context,
    )
    .unwrap();
    assert_eq!(xml, b"<score-partwise/>");
    assert!(
        diagnostics
            .iter()
            .any(|d| d.message.contains("text recognition is unavailable"))
    );
}

#[test]
fn rejects_retired_services_at_selection_and_execution() {
    let home = tempfile::tempdir().unwrap();
    for id in ["custom", "ossia"] {
        let rejected = services::select(home.path(), Some(id)).unwrap_err();
        assert!(rejected.message.contains("unsupported"));
        assert!(services::fingerprint(home.path(), id).is_err());
        let mut context = ossia_engine::RunContext::default();
        context.model_service = Some(id.into());
        let error = super::transcribe(
            home.path(),
            ossia_types::OmrSourceFormat::Pdf,
            b"%PDF",
            &context,
        )
        .unwrap_err();
        assert!(
            error
                .message
                .contains("Unsupported score transcription service")
        );
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn audio_service_does_not_affect_score_service_selection() {
    let home = tempfile::tempdir().unwrap();
    let preferences = UiPreferences {
        muscriptor_enabled: true,
        muscriptor_models: Some(vec![ossia_types::MuscriptorVariant::MediumFp8]),
        audiveris_enabled: true,
        ..UiPreferences::default()
    };
    crate::preferences::save(home.path(), &preferences).unwrap();
    let variant = ossia_types::MuscriptorVariant::MediumFp8;
    let model = crate::muscriptor::model_dir(home.path(), variant);
    std::fs::create_dir_all(&model).unwrap();
    for (name, size, _) in crate::muscriptor::model(variant).files {
        std::fs::File::create(model.join(name))
            .unwrap()
            .set_len(*size)
            .unwrap();
    }
    assert_eq!(services::select(home.path(), None).unwrap(), "audiveris");
    assert_eq!(
        super::services::select_audio(home.path(), None, ossia_types::InputFormat::Wav)
            .unwrap_err()
            .code,
        crate::ErrorCode::RuntimeUnavailable
    );
    assert_eq!(services::select(home.path(), None).unwrap(), "audiveris");
    assert!(
        super::services::select_audio(
            home.path(),
            Some("audiveris"),
            ossia_types::InputFormat::Wav
        )
        .is_err()
    );
    assert!(services::select(home.path(), Some("muscriptor")).is_err());
}
