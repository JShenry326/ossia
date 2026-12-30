use crate::{test_support::Fixture, *};

fn svg(page: u32) -> String {
    format!(r#"<svg viewBox="0 0 100 100"><path data-page="{page}" d="M 0 0 L 10 10"/></svg>"#)
}

#[test]
fn page_output_batches_selected_pages_into_one_directory() {
    let f = Fixture::with_svgs("A", Some(vec![svg(1), svg(2)]));
    let parent = f._root.path().join("exports");
    let pages = vec![2, 1];
    let outcome = f
        .library
        .page_output(
            &f.engine,
            &OutputArgs {
                source: OutputSource::Version {
                    version_id: f.doc.head_version_id.unwrap(),
                },
                format: OutputFormat::Svg,
                pages: Some(pages.clone()),
                width: None,
                pdf_password: None,
                pdf_outline: None,
                png_quality: None,
                png_transparent: None,
                output_path: None,
                output_directory: Some(parent.to_string_lossy().into_owned()),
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
            },
            &parent,
            "pages",
            &RunContext::default(),
        )
        .unwrap();
    assert_eq!(outcome.files.len(), 2);
    assert_eq!(
        outcome
            .files
            .iter()
            .map(|file| file.page)
            .collect::<Vec<_>>(),
        vec![1, 2]
    );
    assert_eq!(outcome.directory, parent.join("pages").to_string_lossy());
    assert!(
        outcome
            .files
            .iter()
            .all(|file| std::path::Path::new(&file.path).is_file())
    );
}

#[test]
fn page_batch_uses_the_drawing_snapshot_for_each_page() {
    let f = Fixture::with_svgs("A", Some(vec![svg(1), svg(2)]));
    let request = OutputArgs {
        source: OutputSource::Version {
            version_id: f.doc.head_version_id.unwrap(),
        },
        format: OutputFormat::Svg,
        pages: Some(vec![1, 2]),
        width: None,
        pdf_password: None,
        pdf_outline: None,
        png_quality: None,
        png_transparent: None,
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
    let drawing = Drawing {
        revision: 1,
        strokes: vec![DrawingStroke {
            page: 2,
            width: 0.02,
            color: DrawingColor::Black,
            points: vec![DrawingPoint { x: 0.5, y: 0.5 }],
        }],
    };
    f.library
        .save_drawing(
            f.doc.document_id,
            Drawing {
                revision: 0,
                ..drawing
            },
        )
        .unwrap();
    let result = f
        .library
        .page_output(
            &f.engine,
            &request,
            f._root.path(),
            "marked",
            &RunContext::default(),
        )
        .unwrap();
    let first = std::fs::read_to_string(&result.files[0].path).unwrap();
    let second = std::fs::read_to_string(&result.files[1].path).unwrap();
    assert!(!first.contains("<circle"));
    assert!(second.contains("<circle cx=\"50\" cy=\"50\""));

    let path = f._root.path().join("marked.zip");
    f.library
        .output(&f.engine, &request, &path, &RunContext::default())
        .unwrap();
    let mut archive = zip::ZipArchive::new(std::fs::File::open(path).unwrap()).unwrap();
    for (name, expected) in [("marked-1.svg", first), ("marked-2.svg", second)] {
        let entry = archive.by_name(name).unwrap();
        assert_eq!(std::io::read_to_string(entry).unwrap(), expected);
    }
}

#[test]
fn page_archive_selects_original_page_numbers_and_publishes_once() {
    use std::io::Read;
    let f = Fixture::with_svgs("A", Some(vec![svg(1), svg(2), svg(3)]));
    let path = f._root.path().join("练习 1.ZIP");
    let mut request: OutputArgs = serde_json::from_value(serde_json::json!({
        "source":{"kind":"version","versionId":f.doc.head_version_id.unwrap()},
        "format":"svg","outputPath":path
    }))
    .unwrap();
    let export = |args: &OutputArgs, path: &std::path::Path| {
        f.library
            .output(&f.engine, args, path, &RunContext::default())
    };
    let outcome = export(&request, &path).unwrap();
    assert_eq!(outcome.media_type, "application/zip");
    assert_eq!(outcome.page, None);
    let data = std::fs::read(&path).unwrap();
    assert_eq!(outcome.bytes, data.len() as u64);
    assert_eq!(outcome.sha256, ContentHash::of(&data));
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(&data)).unwrap();
    assert_eq!(zip.len(), 3);
    for i in 1..=3 {
        let mut text = String::new();
        zip.by_name(&format!("练习 1-{i}.svg"))
            .unwrap()
            .read_to_string(&mut text)
            .unwrap();
        assert_eq!(text, svg(i));
    }
    request.pages = Some(vec![3, 1]);
    assert_eq!(
        export(&request, &path).unwrap_err().code,
        ErrorCode::Conflict
    );
    assert_eq!(std::fs::read(&path).unwrap(), data);
    let selected = f._root.path().join("selected.zip");
    let outcome = export(&request, &selected).unwrap();
    assert_eq!(outcome.path, selected.to_string_lossy());
    let zip = zip::ZipArchive::new(std::fs::File::open(selected).unwrap()).unwrap();
    assert_eq!(
        zip.file_names().map(|n| n.unwrap()).collect::<Vec<_>>(),
        ["selected-1.svg", "selected-3.svg"]
    );
    let invalid = f._root.path().join("invalid.zip");
    for pages in [vec![], vec![1, 1], vec![1, 4], vec![0, 1]] {
        request.pages = Some(pages);
        assert!(export(&request, &invalid).is_err());
        assert!(!invalid.exists());
    }
}

#[test]
fn cancelling_during_archive_generation_leaves_no_files() {
    let f = Fixture::with_svgs("A", Some(vec![svg(1), svg(2)]));
    let key = render_key(
        f.doc.document_id,
        f.doc.last_successful_render.as_ref().unwrap(),
    );
    let (_, render) = f.library.render(&key).unwrap();
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("cancel.zip");
    let request: OutputArgs = serde_json::from_value(serde_json::json!({
        "source":{"kind":"version","versionId":f.doc.head_version_id.unwrap()},
        "format":"png","outputPath":path
    }))
    .unwrap();
    let context = RunContext::default();
    let result = super::publish_pages(&path, &request, &render, &context, |asset| {
        if asset.page == 2 {
            context.cancellation.cancel();
        }
        Ok(vec![asset.page as u8])
    });
    assert_eq!(result.unwrap_err().code, ErrorCode::Cancelled);
    assert_eq!(std::fs::read_dir(folder.path()).unwrap().count(), 0);
}
