use super::*;

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn historical_svg_includes_only_its_own_ink_after_restore() {
    let f = Fixture::new(true).await;
    let document = f.doc.document_id;
    let first = f.doc.head_version_id.unwrap();
    let library = &f.runtime.library;
    let restored = library
        .restore(
            f.engine.as_ref(),
            ossia_library::RestoreRequest {
                target_version_id: first,
                base_version_id: Some(first),
                expected_source_hash: &f.doc.source_hash,
                discard_current_edit: false,
                author: "test",
                summary: "same source, different ink",
            },
            &ossia_engine::RunContext::default(),
        )
        .unwrap();
    let key = library
        .render_version(
            f.engine.as_ref(),
            document,
            first,
            &ossia_engine::RunContext::default(),
        )
        .unwrap()
        .render_key;
    let mut ink = library
        .drawing_for_version(document, &key, first, None)
        .unwrap();
    ink.strokes.push(DrawingStroke {
        page: 1,
        width: 0.01,
        color: DrawingColor::Red,
        points: vec![
            DrawingPoint { x: 0.2, y: 0.3 },
            DrawingPoint { x: 0.8, y: 0.3 },
        ],
    });
    library
        .drawing_for_version(document, &key, first, Some(ink))
        .unwrap();
    for version in [first, restored.version_id] {
        let path = f.root.path().join(format!("{version}.svg"));
        let job = f
            .runtime
            .output(
                serde_json::from_value(json!({
                    "source": {"kind":"version", "versionId":version},
                    "format":"svg", "pages":[1], "includeDrawing":true, "outputPath":path
                }))
                .unwrap(),
            )
            .unwrap();
        assert_eq!(wait_job(&f.runtime, job.job_id).await.state, JobState::Done);
        let svg = std::fs::read_to_string(path).unwrap();
        assert_eq!(svg.contains("points=\"20,30 80,30\""), version == first);
    }
    f.finish().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn visual_output_captures_drawing_when_queued() {
    let mut f = Fixture::new(false).await;
    let document = f.doc.document_id;
    let stroke = DrawingStroke {
        page: 1,
        width: 0.01,
        color: DrawingColor::Black,
        points: vec![
            DrawingPoint { x: 0.2, y: 0.3 },
            DrawingPoint { x: 0.8, y: 0.3 },
        ],
    };
    let saved = f
        .runtime
        .library
        .save_drawing(
            document,
            Drawing {
                revision: 0,
                strokes: vec![stroke],
            },
        )
        .unwrap();
    let output = f.root.path().join("drawing.svg");
    let job = f
        .runtime
        .output(OutputArgs {
            source: OutputSource::Version {
                version_id: f.doc.head_version_id.unwrap(),
            },
            format: OutputFormat::Svg,
            pages: Some(vec![1]),
            width: None,
            pdf_password: None,
            pdf_outline: None,
            png_quality: None,
            png_transparent: None,
            include_annotations: None,
            include_history: None,
            include_drawing: Some(true),
            output_path: Some(output.to_string_lossy().into_owned()),
            output_directory: None,
            crop: None,
            padding_staff_spaces: None,
            expand_repeats: None,
            omit_unpaired_slurs: None,
            reverb: None,
            audio_range: None,
            wait_ms: None,
        })
        .unwrap();
    f.runtime
        .library
        .save_drawing(
            document,
            Drawing {
                revision: saved.revision,
                strokes: vec![],
            },
        )
        .unwrap();
    f.scheduler = Some(tokio::spawn(f.runtime.clone().schedule()));
    assert_eq!(wait_job(&f.runtime, job.job_id).await.state, JobState::Done);
    let svg = std::fs::read_to_string(output).unwrap();
    assert!(svg.contains("points=\"20,30 80,30\""));
    f.finish().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn page_outputs_validate_page_lists_and_batch_errors() {
    let f = Fixture::new(true).await;
    let base = OutputArgs {
        source: OutputSource::Version {
            version_id: f.doc.head_version_id.unwrap(),
        },
        format: OutputFormat::Svg,
        pages: None,
        width: None,
        pdf_password: None,
        pdf_outline: None,
        png_quality: None,
        png_transparent: None,
        output_path: None,
        output_directory: None,
        crop: None,
        padding_staff_spaces: None,
        expand_repeats: None,
        omit_unpaired_slurs: None,
        reverb: None,
        audio_range: None,
        include_annotations: None,
        include_history: None,
        include_drawing: None,
        wait_ms: None,
    };
    for pages in [Some(vec![0]), Some(vec![1, 1])] {
        let mut invalid = base.clone();
        invalid.pages = pages;
        assert_eq!(
            f.runtime.output(invalid).unwrap_err().code,
            ErrorCode::InvalidRequest
        );
    }
    let mut invalid = base.clone();
    invalid.pages = Some(vec![1, 2]);
    invalid.output_path = Some(
        f.root
            .path()
            .join("pages.svg")
            .to_string_lossy()
            .into_owned(),
    );
    assert_eq!(
        f.runtime.output(invalid).unwrap_err().code,
        ErrorCode::InvalidRequest
    );
    let mut pdf = base.clone();
    pdf.format = OutputFormat::Pdf;
    pdf.pages = Some(vec![1, 2]);
    let job = f.runtime.output(pdf).unwrap();
    assert_eq!(
        wait_job(&f.runtime, job.job_id).await.state,
        JobState::Error
    );
    let mut invalid = base.clone();
    invalid.format = OutputFormat::Wav;
    invalid.pages = Some(vec![1]);
    assert_eq!(
        f.runtime.output(invalid).unwrap_err().code,
        ErrorCode::InvalidRequest
    );
    let mut invalid = base.clone();
    invalid.format = OutputFormat::Wav;
    invalid.audio_range = Some(MeasureRange { start: 0, end: 1 });
    assert_eq!(
        f.runtime.output(invalid).unwrap_err().code,
        ErrorCode::InvalidRequest
    );
    let mut invalid = base.clone();
    invalid.format = OutputFormat::Pdf;
    invalid.audio_range = Some(MeasureRange { start: 1, end: 1 });
    assert_eq!(
        f.runtime.output(invalid).unwrap_err().code,
        ErrorCode::InvalidRequest
    );
    let mut invalid = base.clone();
    invalid.format = OutputFormat::Midi;
    invalid.reverb = Some(WavReverb::Off);
    assert_eq!(
        f.runtime.output(invalid).unwrap_err().code,
        ErrorCode::InvalidRequest
    );
    let single_path = f.root.path().join("page-1.svg");
    let mut single = base.clone();
    single.pages = Some(vec![1]);
    single.output_path = Some(single_path.to_string_lossy().into_owned());
    let job = f.runtime.output(single).unwrap();
    assert_eq!(wait_job(&f.runtime, job.job_id).await.state, JobState::Done);
    assert!(single_path.is_file());

    let mut one_batch = base.clone();
    one_batch.pages = Some(vec![1]);
    one_batch.output_directory = Some(
        f.root
            .path()
            .join("one-page")
            .to_string_lossy()
            .into_owned(),
    );
    let job = f.runtime.output(one_batch).unwrap();
    let job = wait_job(&f.runtime, job.job_id).await;
    assert_eq!(job.state, JobState::Done);
    let outcome: OutputBatchOutcome = serde_json::from_value(job.result.unwrap()).unwrap();
    assert_eq!(outcome.files.len(), 1);
    assert!(Path::new(&outcome.files[0].path).is_file());

    let mut multi = base;
    multi.pages = Some(vec![1, 2]);
    multi.output_directory = Some(f.root.path().join("pages").to_string_lossy().into_owned());
    let job = f.runtime.output(multi).unwrap();
    assert_eq!(
        wait_job(&f.runtime, job.job_id).await.error.unwrap().code,
        ErrorCode::NotFound
    );
    f.finish().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn job_outputs_use_the_captured_snapshot_and_validate_pages() {
    let f = Fixture::new(true).await;
    let source_job = f.doc.last_check.as_ref().unwrap().job_id;
    let svg_path = f.root.path().join("job.svg");
    let job = f
        .runtime
        .output(OutputArgs {
            source: OutputSource::Job { job_id: source_job },
            format: OutputFormat::Svg,
            pages: None,
            width: None,
            pdf_password: None,
            pdf_outline: None,
            png_quality: None,
            png_transparent: None,
            output_path: Some(svg_path.to_string_lossy().into_owned()),
            output_directory: None,
            crop: None,
            padding_staff_spaces: None,
            expand_repeats: None,
            omit_unpaired_slurs: None,
            reverb: None,
            audio_range: None,
            include_annotations: None,
            include_history: None,
            include_drawing: None,
            wait_ms: None,
        })
        .unwrap();
    assert_eq!(wait_job(&f.runtime, job.job_id).await.state, JobState::Done);
    assert!(std::fs::read_to_string(&svg_path).unwrap().contains("<svg"));

    let ly_path = f.root.path().join("job.ly");
    let job = f
        .runtime
        .output(OutputArgs {
            source: OutputSource::Job { job_id: source_job },
            format: OutputFormat::Ly,
            pages: None,
            width: None,
            pdf_password: None,
            pdf_outline: None,
            png_quality: None,
            png_transparent: None,
            output_path: Some(ly_path.to_string_lossy().into_owned()),
            output_directory: None,
            crop: None,
            padding_staff_spaces: None,
            expand_repeats: None,
            omit_unpaired_slurs: None,
            reverb: None,
            audio_range: None,
            include_annotations: None,
            include_history: None,
            include_drawing: None,
            wait_ms: None,
        })
        .unwrap();
    assert_eq!(wait_job(&f.runtime, job.job_id).await.state, JobState::Done);
    assert_eq!(std::fs::read(&ly_path).unwrap(), SOURCE);

    let missing_page = f.root.path().join("missing.svg");
    let job = f
        .runtime
        .output(OutputArgs {
            source: OutputSource::Job { job_id: source_job },
            format: OutputFormat::Svg,
            pages: Some(vec![2]),
            width: None,
            pdf_password: None,
            pdf_outline: None,
            png_quality: None,
            png_transparent: None,
            output_path: Some(missing_page.to_string_lossy().into_owned()),
            output_directory: None,
            crop: None,
            padding_staff_spaces: None,
            expand_repeats: None,
            omit_unpaired_slurs: None,
            reverb: None,
            audio_range: None,
            include_annotations: None,
            include_history: None,
            include_drawing: None,
            wait_ms: None,
        })
        .unwrap();
    let job = wait_job(&f.runtime, job.job_id).await;
    assert_eq!(job.state, JobState::Error);
    assert_eq!(job.error.unwrap().code, ErrorCode::NotFound);
    assert!(!missing_page.exists());
    f.finish().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn musicxml_output_publishes_the_checked_snapshot_once() {
    let f = Fixture::new(true).await;
    let version_id = f.doc.head_version_id.unwrap();
    let draft = std::str::from_utf8(SOURCE).unwrap().replace("c'1", "e'1");
    let draft_hash = f.save(draft.as_bytes());
    let check = f.check(draft_hash.clone());
    assert_eq!(
        wait_job(&f.runtime, check.job_id).await.state,
        JobState::Done
    );
    f.save(SOURCE);

    for (source, expected) in [
        (
            OutputSource::Job {
                job_id: check.job_id,
            },
            draft_hash,
        ),
        (
            OutputSource::Version { version_id },
            f.doc.source_hash.clone(),
        ),
    ] {
        let request: OutputArgs = serde_json::from_value(json!({
            "source": source, "format": "musicxml"
        }))
        .unwrap();
        let job = f.runtime.output(request).unwrap();
        let export = wait_job(&f.runtime, job.job_id).await;
        let output = export.result.unwrap();
        assert_eq!(output["diagnostics"][0]["kind"], "articulation");
        assert_eq!(output["diagnostics"][0]["message"], "Incomplete marking");
        let result: OutputOutcome = serde_json::from_value(output).unwrap();
        let path = Path::new(&result.path);
        let bytes = std::fs::read(path).unwrap();
        assert_eq!(path.extension().unwrap(), "musicxml");
        assert_eq!(
            result.diagnostics.as_ref().unwrap()[0].diagnostic.message,
            "Incomplete marking"
        );
        assert_eq!(result.source_hash, expected);
        assert_eq!(result.sha256, ContentHash::of(&bytes));
        assert_eq!(result.media_type, "application/vnd.recordare.musicxml+xml");
        assert!(
            std::str::from_utf8(&bytes)
                .unwrap()
                .contains(&expected.to_string())
        );

        let request: OutputArgs = serde_json::from_value(json!({
            "source": source, "format": "musicxml", "outputPath": result.path
        }))
        .unwrap();
        let retry = f.runtime.output(request).unwrap();
        assert_eq!(
            wait_job(&f.runtime, retry.job_id).await.error.unwrap().code,
            ErrorCode::Conflict
        );
        assert_eq!(std::fs::read(path).unwrap(), bytes);
        std::fs::remove_file(path).unwrap();
    }
    let request: OutputArgs = serde_json::from_value(json!({
        "source": {"kind": "version", "versionId": version_id}, "format": "musicxml", "pages": [1]
    }))
    .unwrap();
    assert!(f.runtime.output(request).is_err());
    f.finish().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn musicxml_cancellation_leaves_no_output() {
    let f = Fixture::new(true).await;
    let path = f.root.path().join("cancelled.musicxml");
    let request: OutputArgs = serde_json::from_value(json!({
        "source": {"kind": "version", "versionId": f.doc.head_version_id.unwrap()},
        "format": "musicxml", "outputPath": path
    }))
    .unwrap();
    f.engine.hold.store(true, Ordering::Release);
    let job = f.runtime.output(request).unwrap();
    until(|| f.engine.active.load(Ordering::SeqCst) == 1).await;
    f.runtime.cancel(job.job_id).unwrap();
    assert_eq!(
        wait_job(&f.runtime, job.job_id).await.state,
        JobState::Cancelled
    );
    assert!(!path.exists());
    f.finish().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn reveal_only_resolves_intact_completed_output_results() {
    let f = Fixture::new(true).await;
    let target = f.root.path().join("result.ly");
    let job = f
        .runtime
        .output(OutputArgs {
            source: OutputSource::Version {
                version_id: f.doc.head_version_id.unwrap(),
            },
            format: OutputFormat::Ly,
            pages: None,
            width: None,
            pdf_password: None,
            pdf_outline: None,
            png_quality: None,
            png_transparent: None,
            output_path: Some(target.to_string_lossy().into_owned()),
            output_directory: None,
            crop: None,
            padding_staff_spaces: None,
            expand_repeats: None,
            omit_unpaired_slurs: None,
            reverb: None,
            audio_range: None,
            include_annotations: None,
            include_history: None,
            include_drawing: None,
            wait_ms: None,
        })
        .unwrap();
    assert_eq!(wait_job(&f.runtime, job.job_id).await.state, JobState::Done);
    assert_eq!(f.runtime.export_location(job.job_id).unwrap(), target);
    std::fs::write(&target, b"changed").unwrap();
    assert_eq!(
        f.runtime.export_location(job.job_id).unwrap_err().code,
        ErrorCode::StorageError
    );
    assert!(f.runtime.export_location(JobId::new()).is_err());
    f.finish().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn ossia_draft_is_frozen_without_compilation_or_publication() {
    let mut f = Fixture::new(false).await;
    let draft = b"\\version \"2.26.0\"\n{";
    let hash = f.save(draft);
    let initial_checks = f.engine.seen.lock().unwrap().len();
    let dest = f.root.path().join("draft.ossia");
    let request: OutputArgs = serde_json::from_value(json!({
        "format": "ossia",
        "source": {"kind":"draft", "documentId":f.doc.document_id},
        "outputPath": dest,
        "includeAnnotations":true,
        "includeDrawing":true,
        "includeHistory":true
    }))
    .unwrap();
    let task = f.runtime.output(request.clone()).unwrap();
    let edited = f.save(b"{ % edited after submission");
    f.scheduler = Some(tokio::spawn(f.runtime.clone().schedule()));
    let result = wait_job(&f.runtime, task.job_id).await;
    assert_eq!(result.state, JobState::Done, "{:?}", result.error);
    let (outcome, bytes) = f.runtime.export_bytes(result.job_id).unwrap();
    assert_eq!(outcome.source_hash, hash);
    assert_eq!(outcome.format, OutputFormat::Ossia);
    assert_eq!(outcome.sha256, ContentHash::of(&bytes));
    let package = ossia_library::ScorePackage::read(std::io::Cursor::new(&bytes)).unwrap();
    assert_eq!(package.source(), draft);
    assert!(!package.is_basic());
    let current = f.runtime.library.get_document(f.doc.document_id).unwrap();
    assert_eq!(current.source_hash, edited);
    assert_eq!(current.head_version_id, f.doc.head_version_id);
    assert_eq!(f.engine.seen.lock().unwrap().len(), initial_checks);
    let repeat = f.runtime.output(request).unwrap();
    let collision = wait_job(&f.runtime, repeat.job_id).await;
    assert_eq!(collision.error.unwrap().code, ErrorCode::Conflict);
    assert_eq!(std::fs::read(dest).unwrap(), bytes);
    f.finish().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn ossia_sources_and_options_follow_the_export_contract() {
    let f = Fixture::new(true).await;
    let check = f.check(f.doc.source_hash.clone());
    assert_eq!(
        wait_job(&f.runtime, check.job_id).await.state,
        JobState::Done
    );
    let base = json!({
        "format":"ossia",
        "source":{"kind":"job","jobId":check.job_id}
    });
    for field in [
        "includeDrawing",
        "includeAnnotations",
        "includeHistory",
        "pdfOutline",
        "expandRepeats",
        "omitUnpairedSlurs",
    ] {
        let mut request = base.clone();
        request[field] = json!(true);
        assert_eq!(
            f.runtime
                .output(serde_json::from_value(request).unwrap())
                .unwrap_err()
                .code,
            ErrorCode::InvalidRequest
        );
    }
    for request in [
        json!({"format":"ly", "source":{"kind":"draft","documentId":f.doc.document_id}}),
        json!({"format":"ossia", "source":base["source"], "pages":[1]}),
        json!({"format":"png", "source":base["source"], "includeHistory":true}),
    ] {
        assert_eq!(
            f.runtime
                .output(serde_json::from_value(request).unwrap())
                .unwrap_err()
                .code,
            ErrorCode::InvalidRequest
        );
    }
    let mut previous = None;
    for (name, source) in [
        ("check", base["source"].clone()),
        (
            "version",
            json!({"kind":"version","versionId":f.doc.head_version_id}),
        ),
        (
            "draft",
            json!({"kind":"draft","documentId":f.doc.document_id}),
        ),
    ] {
        let mut request = base.clone();
        request["source"] = source;
        request["outputPath"] = json!(f.root.path().join(format!("{name}.ossia")));
        let job = f
            .runtime
            .output(serde_json::from_value(request).unwrap())
            .unwrap();
        let result = wait_job(&f.runtime, job.job_id).await;
        assert_eq!(result.state, JobState::Done, "{:?}", result.error);
        let (_, bytes) = f.runtime.export_bytes(job.job_id).unwrap();
        let package = ossia_library::ScorePackage::read(std::io::Cursor::new(&bytes)).unwrap();
        assert!(package.is_basic());
        assert_eq!(package.source(), SOURCE);
        if let Some(saved) = previous.replace(bytes.clone()) {
            assert_eq!(saved, bytes);
        }
    }
    f.finish().await;
}
