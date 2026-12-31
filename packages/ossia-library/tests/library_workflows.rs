use ossia_engine::{CompileOptions, RunContext};
use ossia_library::*;
use std::{
    fs,
    path::Path,
    sync::{Arc, Barrier},
    thread,
};

type CompileHook = Box<dyn FnOnce(&SourceSnapshot) + Send>;

#[derive(Default)]
struct TestEngine {
    hook: std::sync::Mutex<Option<CompileHook>>,
    error: std::sync::Mutex<Option<AppError>>,
}

impl EngineBackend for TestEngine {
    fn build_id(&self) -> &str {
        "test-engine-1"
    }

    fn convert(
        &self,
        input: &[u8],
        format: InputFormat,
        confirmation: Option<&ContentHash>,
        context: &RunContext,
    ) -> Result<ImportReport> {
        context.check()?;
        let refused = input == b"refused";
        let loss = input == b"loss";
        let token = ContentHash::of(&[input, b"loss:test-engine-1"].concat());
        if let Some(confirmation) = confirmation {
            if refused {
                return Err(AppError::new(ErrorCode::ImportRefused, "blocked"));
            }
            if confirmation != &token {
                return Err(AppError::new(ErrorCode::Conflict, "confirmation changed"));
            }
        }
        let source = if refused {
            None
        } else {
            Some(match format {
                InputFormat::Ly => std::str::from_utf8(input)
                    .map_err(|_| AppError::new(ErrorCode::InvalidEncoding, "UTF-8 required"))?
                    .into(),
                _ if input == b"broken-musicxml" => "BROKEN".into(),
                _ => "converted c'1".into(),
            })
        };
        Ok(ImportReport {
            musicxml_converter: None,
            midi_notation: None,
            models_used: None,
            model_service: None,
            status: if refused {
                ImportStatus::Refused
            } else if loss {
                ImportStatus::NeedsConfirmation
            } else {
                ImportStatus::Clean
            },
            input_hash: ContentHash::of(input),
            engine_build_id: self.build_id().into(),
            omr_source: None,
            audio_original: None,
            audio_source: None,
            audio_source_format: None,
            audio_model: None,
            lilypond_version: None,
            playback_error: None,
            source_hash: source
                .as_ref()
                .map(|s: &String| ContentHash::of(s.as_bytes())),
            source,
            confirmation: if loss { Some(token) } else { None },
            confirmed: confirmation.is_some(),
            measures: Some(1),
            measure_count_reason: None,
            voices: 1,
            note_events: 1,
            losses: if loss { vec!["loss".into()] } else { vec![] },
            blocking: if refused {
                vec!["Negative skip".into()]
            } else {
                vec![]
            },
            diagnostics: vec![],
        })
    }

    fn compile(
        &self,
        snapshot: &SourceSnapshot,
        options: &CompileOptions,
        artifact_root: &Path,
        context: &RunContext,
    ) -> Result<RenderManifest> {
        context.check()?;
        let hook = self.hook.lock().unwrap().take();
        if let Some(hook) = hook {
            hook(snapshot);
        }
        if let Some(error) = self.error.lock().unwrap().take() {
            return Err(error);
        }
        let bytes = format!("<svg><!-- {} --></svg>", snapshot.source_hash()).into_bytes();
        let hash = ContentHash::of(&bytes);
        let path = format!("assets/{hash}.svg");
        let asset = artifact_root.join(&path);
        fs::create_dir_all(asset.parent().unwrap()).unwrap();
        fs::write(asset, &bytes).unwrap();
        let broken = snapshot.source().contains("BROKEN");
        let mut errors = vec![];
        if broken {
            errors.push(FormatError {
                format: RenderFormat::Svg,
                error: AppError::new(ErrorCode::CompileFailed, "syntax error"),
            });
        }
        let midi = if options.formats.contains(&RenderFormat::Midi)
            && snapshot.source().contains("NO_MIDI")
        {
            errors.push(FormatError {
                format: RenderFormat::Midi,
                error: AppError::unsupported("MIDI unavailable"),
            });
            None
        } else if options.formats.contains(&RenderFormat::Midi) {
            let bytes = b"MThd\0\0\0\x06\0\0\0\x01\0\x60MTrk\0\0\0\x0c\0\x90\x3c\x40\x60\x80\x3c\x40\0\xff\x2f\0";
            let hash = ContentHash::of(bytes);
            let path = format!("assets/{hash}.midi");
            std::fs::write(artifact_root.join(&path), bytes).unwrap();
            Some(ArtifactRef {
                path,
                sha256: hash,
                bytes: bytes.len() as u64,
            })
        } else {
            None
        };
        Ok(RenderManifest {
            source_hash: snapshot.source_hash().clone(),
            engine_build_id: self.build_id().into(),
            options_hash: ContentHash::of(if options.point_and_click {
                b"anchors"
            } else {
                b"plain"
            }),
            pages: if broken {
                vec![]
            } else {
                vec![RenderPage {
                    page: 1,
                    artifact: ArtifactRef {
                        path,
                        sha256: hash,
                        bytes: bytes.len() as u64,
                    },
                }]
            },
            pdf: None,
            midi,
            diagnostics: if broken {
                vec![Diagnostic {
                    severity: Severity::Error,
                    message: "syntax error".into(),
                    raw_position: None,
                    position: None,
                }]
            } else {
                vec![]
            },
            format_errors: errors,
        })
    }
}

struct Fixture {
    library: Library,
    engine: TestEngine,
    doc: DocumentState,
    _root: tempfile::TempDir,
}

impl Fixture {
    fn new() -> Self {
        Self::source("A c'1")
    }

    fn source(source: &str) -> Self {
        let root = tempfile::tempdir().unwrap();
        let library = Library::open(root.path()).unwrap();
        let engine = TestEngine::default();
        let doc = library
            .import(
                &engine,
                ImportRequest {
                    title: "合成谱",
                    input: source.as_bytes(),
                    format: InputFormat::Ly,
                    confirmation: None,
                    author: "test",
                },
                &RunContext::default(),
            )
            .unwrap()
            .document
            .unwrap();
        Self {
            library,
            engine,
            doc,
            _root: root,
        }
    }

    fn begin(&self) -> EditSession {
        let state = self.library.get_document(self.doc.document_id).unwrap();
        self.library
            .begin_edit(BeginEditRequest {
                document_id: state.document_id,
                base_version_id: state.head_version_id,
                expected_source_hash: &state.source_hash,
                author: "agent",
                target_measures: None,
                adopt_workspace: false,
            })
            .unwrap()
    }

    fn write(&self, source: &str) -> ContentHash {
        fs::write(&self.doc.source_path, source).unwrap();
        ContentHash::of(source.as_bytes())
    }

    fn check(&self, edit: &EditSession, hash: &ContentHash) -> CheckOutcome {
        self.library
            .check(
                &self.engine,
                CheckRequest {
                    expect: None,
                    reference: None,
                    document_id: self.doc.document_id,
                    edit_id: Some(edit.edit_id),
                    expected_source_hash: hash,
                    options: &CompileOptions::default(),
                },
                &RunContext::default(),
            )
            .unwrap()
    }

    fn commit(&self, edit: &EditSession, hash: &ContentHash) -> Result<Version> {
        self.library.commit(CommitRequest {
            edit_id: edit.edit_id,
            base_version_id: edit.base_version_id,
            expected_source_hash: hash,
            summary: "edit",
        })
    }

    fn change(&self, source: &str) -> Version {
        let edit = self.begin();
        let hash = self.write(source);
        self.check(&edit, &hash);
        self.commit(&edit, &hash).unwrap()
    }

    fn restore(&self, target: VersionId) -> Result<Version> {
        let doc = self.library.get_document(self.doc.document_id)?;
        self.library.restore(
            &self.engine,
            RestoreRequest {
                target_version_id: target,
                base_version_id: doc.head_version_id,
                expected_source_hash: &doc.source_hash,
                discard_current_edit: false,
                author: "test",
                summary: "restore",
            },
            &RunContext::default(),
        )
    }
}

#[path = "library_workflows/concurrency.rs"]
mod concurrency;
#[path = "library_workflows/edits.rs"]
mod edits;
#[path = "library_workflows/history.rs"]
mod history;
#[path = "library_workflows/imports.rs"]
mod imports;
