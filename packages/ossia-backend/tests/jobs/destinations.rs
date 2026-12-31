use super::*;

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn output_and_render_keys_enforce_version_ownership_and_do_not_overwrite() {
    let f = Fixture::new(true).await;
    let key = ossia_library::render_key(
        f.doc.document_id,
        f.doc.last_successful_render.as_ref().unwrap(),
    );
    assert!(
        !f.runtime
            .library
            .read_render_page(&key, 1)
            .unwrap()
            .is_empty()
    );
    assert!(f.runtime.library.read_render_page(&key, 2).is_err());
    let target = f.root.path().join("export.ly");
    let args = OutputArgs {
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
    };
    let mut invalid = args.clone();
    invalid.pdf_outline = Some(true);
    assert_eq!(
        f.runtime.output(invalid).unwrap_err().code,
        ErrorCode::InvalidRequest
    );
    let job = f.runtime.output(args.clone()).unwrap();
    assert_eq!(wait_job(&f.runtime, job.job_id).await.state, JobState::Done);
    assert_eq!(std::fs::read(&target).unwrap(), SOURCE);
    let missing = f.root.path().join("missing-parent/export.ly");
    let mut missing_args = args.clone();
    missing_args.output_path = Some(missing.to_string_lossy().into_owned());
    let job = f.runtime.output(missing_args).unwrap();
    let error = wait_job(&f.runtime, job.job_id).await.error.unwrap();
    assert!(error.message.contains("output"), "{error:?}");
    assert!(error.message.contains("missing-parent"), "{error:?}");
    let job = f.runtime.output(args.clone()).unwrap();
    assert_eq!(
        wait_job(&f.runtime, job.job_id).await.error.unwrap().code,
        ErrorCode::Conflict
    );
    assert_eq!(std::fs::read(&target).unwrap(), SOURCE);
    let bad = OutputArgs {
        source: OutputSource::Version {
            version_id: VersionId::new(),
        },
        ..args
    };
    assert_eq!(f.runtime.output(bad).unwrap_err().code, ErrorCode::NotFound);
    f.finish().await;
}

#[test]
fn restore_and_crop_requests_reject_incomplete_contracts() {
    assert!(
        serde_json::from_value::<RestoreArgs>(json!({
            "versionId": VersionId::new(),
            "expectedSourceHash": ContentHash::of(b"source"),
            "summary": "restore"
        }))
        .is_err()
    );
    assert!(
        serde_json::from_value::<RestoreArgs>(json!({
            "versionId": VersionId::new(),
            "baseVersionId": null,
            "expectedSourceHash": ContentHash::of(b"source"),
            "summary": "restore"
        }))
        .is_err()
    );
}

#[tokio::test]
async fn crop_requests_accept_page_and_single_file_destinations() {
    let f = Fixture::new(false).await;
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
        crop: Some(OutputCrop::Measures {
            range: MeasureRange { start: 1, end: 1 },
            staff: None,
        }),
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
    let mut invalid = base.clone();
    invalid.format = OutputFormat::Midi;
    assert_eq!(
        f.runtime.output(invalid).unwrap_err().code,
        ErrorCode::InvalidRequest
    );
    let mut invalid = base.clone();
    invalid.pages = Some(vec![0]);
    assert_eq!(
        f.runtime.output(invalid).unwrap_err().code,
        ErrorCode::InvalidRequest
    );
    let mut paged = base.clone();
    paged.pages = Some(vec![1]);
    paged.output_directory = Some(
        f.root
            .path()
            .join("crop-pages")
            .to_string_lossy()
            .into_owned(),
    );
    assert!(f.runtime.output(paged).is_ok());
    let mut single = base.clone();
    single.output_path = Some(
        f.root
            .path()
            .join("crop.svg")
            .to_string_lossy()
            .into_owned(),
    );
    assert!(f.runtime.output(single).is_ok());
    let mut invalid = base.clone();
    invalid.output_path = Some(
        f.root
            .path()
            .join("crop.svg")
            .to_string_lossy()
            .into_owned(),
    );
    invalid.output_directory = Some(f.root.path().to_string_lossy().into_owned());
    assert_eq!(
        f.runtime.output(invalid).unwrap_err().code,
        ErrorCode::InvalidRequest
    );
    let mut invalid = base.clone();
    invalid.crop = Some(OutputCrop::System {
        page: 1,
        system_index: 0,
        staff: None,
    });
    invalid.pages = Some(vec![2]);
    assert_eq!(
        f.runtime.output(invalid).unwrap_err().code,
        ErrorCode::InvalidRequest
    );
    let mut matching = base;
    matching.crop = Some(OutputCrop::System {
        page: 1,
        system_index: 0,
        staff: None,
    });
    matching.pages = Some(vec![1]);
    matching.output_directory = Some(
        f.root
            .path()
            .join("crop-system")
            .to_string_lossy()
            .into_owned(),
    );
    assert!(f.runtime.output(matching).is_ok());
    f.finish().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn omitted_output_destination_uses_the_system_temp_directory() {
    let f = Fixture::new(true).await;
    let output = f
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
        })
        .unwrap();
    let job = wait_job(&f.runtime, output.job_id).await;
    assert_eq!(job.state, JobState::Done);
    let outcome: OutputOutcome = serde_json::from_value(job.result.unwrap()).unwrap();
    let path = Path::new(&outcome.path);
    assert!(path.starts_with(std::env::temp_dir().join("ossia")));
    assert!(path.is_file());

    let preview = f
        .runtime
        .output(OutputArgs {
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
        })
        .unwrap();
    let job = wait_job(&f.runtime, preview.job_id).await;
    assert_eq!(job.state, JobState::Done);
    let outcome: OutputOutcome = serde_json::from_value(job.result.unwrap()).unwrap();
    let path = Path::new(&outcome.path);
    assert!(path.starts_with(std::env::temp_dir().join("ossia")));
    assert!(path.is_file());
    f.finish().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn image_zip_accepts_multiple_pages_but_not_crops_or_directories() {
    let f = Fixture::new(true).await;
    let path = f.root.path().join("pages.zip");
    let mut request: OutputArgs = serde_json::from_value(json!({
        "source":{"kind":"version","versionId":f.doc.head_version_id.unwrap()},
        "format":"svg", "pages":[1,2], "outputPath":path
    }))
    .unwrap();
    // The single-page fixture should reach the renderer and fail without publishing.
    let job = f.runtime.output(request.clone()).unwrap();
    assert_eq!(
        wait_job(&f.runtime, job.job_id).await.error.unwrap().code,
        ErrorCode::NotFound
    );
    assert!(!path.exists());
    request.pages = None;
    request.output_directory = Some(f.root.path().to_string_lossy().into_owned());
    assert_eq!(
        f.runtime.output(request.clone()).unwrap_err().code,
        ErrorCode::InvalidRequest
    );
    request.output_directory = None;
    request.crop = Some(OutputCrop::System {
        page: 1,
        system_index: 0,
        staff: None,
    });
    assert_eq!(
        f.runtime.output(request.clone()).unwrap_err().code,
        ErrorCode::InvalidRequest
    );
    request.crop = None;
    let job = f.runtime.output(request).unwrap();
    let result = wait_job(&f.runtime, job.job_id).await.result.unwrap();
    assert_eq!(result["mediaType"], "application/zip");
    assert!(std::fs::read(path).unwrap().starts_with(b"PK"));
    f.finish().await;
}
