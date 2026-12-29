use super::*;

#[test]
#[ignore = "requires OSSIA_TEST_LILYPOND_ROOT with the locked LilyPond distribution"]
fn native_visual_outputs_include_the_same_page_drawing() {
    let root = PathBuf::from(
        std::env::var_os("OSSIA_TEST_LILYPOND_ROOT").expect("set OSSIA_TEST_LILYPOND_ROOT"),
    );
    let work = tempfile::tempdir().unwrap();
    let engine =
        Engine::verify(&root, &work.path().join("scratch"), &RunContext::default()).unwrap();
    let library = Library::open(&work.path().join("library")).unwrap();
    let imported = library
        .import(
            &engine,
            ImportRequest {
                title: "Drawing test",
                input: include_bytes!("../../../../tests/fixtures/inputs/inline-staff.ly"),
                format: InputFormat::Ly,
                confirmation: None,
                author: "test",
            },
            &RunContext::default(),
        )
        .unwrap();
    let document = imported.document.unwrap();
    let drawing = Drawing {
        revision: 1,
        strokes: vec![DrawingStroke {
            page: 1,
            width: 0.01,
            color: DrawingColor::Black,
            points: vec![
                DrawingPoint { x: 0.2, y: 0.3 },
                DrawingPoint { x: 0.8, y: 0.3 },
            ],
        }],
    };
    for format in [OutputFormat::Svg, OutputFormat::Png, OutputFormat::Pdf] {
        let base = OutputArgs {
            source: OutputSource::Version {
                version_id: document.head_version_id.unwrap(),
            },
            format,
            pages: Some(vec![1]),
            width: (format == OutputFormat::Png).then_some(800),
            pdf_password: None,
            pdf_outline: None,
            png_quality: None,
            png_transparent: (format == OutputFormat::Png).then_some(true),
            include_annotations: None,
            include_history: None,
            include_drawing: Some(true),
            output_path: None,
            output_directory: None,
            crop: None,
            padding_staff_spaces: None,
            expand_repeats: None,
            omit_unpaired_slurs: None,
            reverb: None,
            audio_range: None,
            wait_ms: None,
        };
        let plain_path = work.path().join(format!("plain-{format:?}"));
        let marked_path = work.path().join(format!("marked-{format:?}"));
        library
            .output_with_drawing(&engine, &base, &plain_path, &RunContext::default(), None)
            .unwrap();
        library
            .output_with_drawing(
                &engine,
                &base,
                &marked_path,
                &RunContext::default(),
                Some(&drawing),
            )
            .unwrap();
        let plain = fs::read(plain_path).unwrap();
        let marked = fs::read(marked_path).unwrap();
        assert_ne!(plain, marked, "{format:?} has no drawing");
        if format == OutputFormat::Svg {
            assert!(
                std::str::from_utf8(&marked)
                    .unwrap()
                    .contains("<polyline points=")
            );
        }
        if format == OutputFormat::Png {
            let decode = |bytes: Vec<u8>| {
                let mut decoder = png::Decoder::new(std::io::Cursor::new(bytes));
                decoder.set_transformations(png::Transformations::EXPAND);
                let mut reader = decoder.read_info().unwrap();
                let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
                let info = reader.next_frame(&mut pixels).unwrap();
                (info, pixels)
            };
            let (plain_info, plain_pixels) = decode(plain);
            let (marked_info, marked_pixels) = decode(marked);
            assert_eq!(marked_info.color_type, png::ColorType::Rgba);
            assert_eq!(
                (plain_info.width, plain_info.height),
                (marked_info.width, marked_info.height)
            );
            assert!(
                marked_pixels
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .any(|pixel| pixel[3] == 0)
            );
            let x = (marked_info.width as f64 * 0.5) as usize;
            let y = (marked_info.height as f64 * 0.3) as usize;
            let index = (y * marked_info.width as usize + x) * 4 + 3;
            assert!(marked_pixels[index] > plain_pixels[index]);
            continue;
        }
        if format == OutputFormat::Pdf {
            assert!(marked.windows(5).any(|part| part == b"1 J 1"));
            let mut protected = base.clone();
            protected.pdf_outline = Some(true);
            protected.pdf_password = Some("secret".into());
            let protected_path = work.path().join("protected.pdf");
            library
                .output_with_drawing(
                    &engine,
                    &protected,
                    &protected_path,
                    &RunContext::default(),
                    Some(&drawing),
                )
                .unwrap();
            assert!(
                fs::read(protected_path)
                    .unwrap()
                    .windows(8)
                    .any(|part| part == b"/Encrypt")
            );
            let mut invalid = base.clone();
            invalid.pages = Some(vec![2]);
            assert!(
                library
                    .output_with_drawing(
                        &engine,
                        &invalid,
                        &work.path().join("missing.pdf"),
                        &RunContext::default(),
                        None
                    )
                    .is_err()
            );
        }
    }
}

#[test]
#[ignore = "requires OSSIA_TEST_LILYPOND_ROOT with the locked LilyPond distribution"]
fn native_silent_chord_annotation_matches_reference_and_crops() {
    let root = PathBuf::from(std::env::var_os("OSSIA_TEST_LILYPOND_ROOT").unwrap());
    let work = tempfile::tempdir().unwrap();
    let engine =
        Engine::verify(&root, &work.path().join("scratch"), &RunContext::default()).unwrap();
    let library = Library::open(&work.path().join("library")).unwrap();
    let base = "\\version \"2.26.0\"\n\
upper = { \\time 4/4 c'2 e'2 | }\n\
lower = { \\time 4/4 c2 g,2 | }\n\
\\score { \\new PianoStaff << \\new Staff = \"upper\" \\upper \\new Staff = \"lower\" \\lower >> \\layout { } \\midi { } }\n";
    let imported = library
        .import(
            &engine,
            ImportRequest {
                title: "Annotated",
                input: base.as_bytes(),
                format: InputFormat::Ly,
                confirmation: None,
                author: "test",
            },
            &RunContext::default(),
        )
        .unwrap();
    let document = imported.document.unwrap();
    let original_version = document.head_version_id.unwrap();
    let report = library
        .cached_evidence(
            document.document_id,
            &document.source_hash,
            engine.build_id(),
            EVIDENCE_ANALYSIS_VERSION,
        )
        .unwrap()
        .unwrap();
    let reference = ReferenceMusic {
        source: EvidenceSource::Version {
            version_id: original_version,
        },
        source_hash: report.source_hash,
        engine_build_id: report.engine_build_id,
        comparison: ComparisonMode::Performance,
        performance: report.music.performance,
    };
    let edit = library
        .begin_edit(BeginEditRequest {
            document_id: document.document_id,
            base_version_id: Some(original_version),
            expected_source_hash: &document.source_hash,
            author: "test",
            target_measures: None,
            adopt_workspace: false,
        })
        .unwrap();
    let audible = base.replace(
        "\\new Staff = \"upper\" \\upper",
        "\\new Staff = \"upper\" << \\new ChordNames \\with { alignAboveContext = \"upper\" } \\chordmode { c1 } \\upper >>",
    );
    let written = library
        .write_source(&WriteSourceArgs {
            edit_id: edit.edit_id,
            expected_source_hash: document.source_hash.clone(),
            change: SourceWriteChange::Replace { text: audible },
            preview: false,
        })
        .unwrap();
    let failed = library
        .check(
            &engine,
            CheckRequest {
                expect: None,
                reference: Some(&reference),
                document_id: document.document_id,
                edit_id: Some(edit.edit_id),
                expected_source_hash: &written.source_hash,
                options: &CompileOptions {
                    formats: vec![RenderFormat::Svg, RenderFormat::Midi],
                    point_and_click: true,
                },
            },
            &RunContext::default(),
        )
        .unwrap();
    let failed: CheckResult = serde_json::from_value(failed.job.result.unwrap()).unwrap();
    assert_eq!(failed.verification.status, VerificationStatus::Failed);
    let silent_source = base.replace(
        "\\new Staff = \"upper\" \\upper",
        "\\new Staff = \"upper\" << \\new ChordNames \\with { alignAboveContext = \"upper\" \\remove \"Staff_performer\" } \\chordmode { c1 } \\upper >>",
    );
    let silent = library
        .write_source(&WriteSourceArgs {
            edit_id: edit.edit_id,
            expected_source_hash: written.source_hash,
            change: SourceWriteChange::Replace {
                text: silent_source,
            },
            preview: false,
        })
        .unwrap();
    let passed = library
        .check(
            &engine,
            CheckRequest {
                expect: None,
                reference: Some(&reference),
                document_id: document.document_id,
                edit_id: Some(edit.edit_id),
                expected_source_hash: &silent.source_hash,
                options: &CompileOptions {
                    formats: vec![RenderFormat::Svg, RenderFormat::Midi],
                    point_and_click: true,
                },
            },
            &RunContext::default(),
        )
        .unwrap();
    let passed_result: CheckResult = serde_json::from_value(passed.job.result.unwrap()).unwrap();
    assert_eq!(
        passed_result.verification.status,
        VerificationStatus::Passed
    );
    let batch = library
        .crop_output(
            &engine,
            &OutputArgs {
                source: OutputSource::Job {
                    job_id: passed.job.job_id,
                },
                format: OutputFormat::Png,
                pages: None,
                width: Some(1200),
                pdf_password: None,
                pdf_outline: None,
                png_quality: None,
                png_transparent: None,
                output_path: None,
                output_directory: None,
                crop: Some(OutputCrop::Measures {
                    range: MeasureRange { start: 1, end: 1 },
                    staff: None,
                }),
                padding_staff_spaces: Some(2.0),
                expand_repeats: None,
                omit_unpaired_slurs: None,
                reverb: None,
                audio_range: None,
                include_annotations: None,
                include_history: None,
                include_drawing: None,
                wait_ms: None,
            },
            work.path(),
            "annotation-crop",
            &RunContext::default(),
        )
        .unwrap();
    assert_eq!(batch.files.len(), 1);
    assert!(Path::new(&batch.files[0].path).is_file());
}
