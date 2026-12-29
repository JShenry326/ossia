use super::*;

#[test]
#[ignore = "requires OSSIA_TEST_LILYPOND_ROOT with the locked LilyPond distribution"]
fn pdf_renders_with_bundled_ghostscript() {
    let root = PathBuf::from(
        std::env::var_os("OSSIA_TEST_LILYPOND_ROOT").expect("set OSSIA_TEST_LILYPOND_ROOT"),
    );
    let work = tempfile::tempdir().unwrap();
    let engine =
        Engine::verify(&root, &work.path().join("scratch"), &RunContext::default()).unwrap();
    let source = r#"\version "2.26.0"
\score { \new Staff { c'4 d' e' f' | } \layout {} }
"#;
    let snapshot = SourceSnapshot::new(DocumentId::new(), source.as_bytes().to_vec()).unwrap();
    let artifacts = work.path().join("artifacts");
    let render = engine
        .compile(
            &snapshot,
            &CompileOptions {
                formats: vec![RenderFormat::Pdf],
                point_and_click: false,
            },
            &artifacts,
            &RunContext::default(),
        )
        .unwrap();

    assert!(
        render.format_errors.is_empty(),
        "{:?}",
        render.format_errors
    );
    let pdf = render.pdf.expect("PDF should be produced");
    assert!(
        fs::read(artifacts.join(pdf.path))
            .unwrap()
            .starts_with(b"%PDF-")
    );
}

#[test]
#[ignore = "requires the locked engine and Chinese system fonts"]
fn pdf_chinese_text_has_unicode_mappings() {
    let root = PathBuf::from(std::env::var_os("OSSIA_TEST_LILYPOND_ROOT").unwrap());
    let work = tempfile::tempdir().unwrap();
    let run = RunContext::default();
    let engine = Engine::verify(&root, &work.path().join("scratch"), &run).unwrap();
    let source = r#"\version "2.27.6"
\header { title = "春风明月" composer = "作曲：陈辉" }
\score { \new Staff { c'4 d' e' f' } \addlyrics { 山 川 湖 海 } }
"#;
    let snapshot = SourceSnapshot::new(DocumentId::new(), source.as_bytes().to_vec()).unwrap();
    let artifacts = work.path().join("artifacts");
    let render = engine
        .compile(
            &snapshot,
            &CompileOptions {
                formats: vec![RenderFormat::Pdf],
                point_and_click: false,
            },
            &artifacts,
            &run,
        )
        .unwrap();
    assert!(
        render.format_errors.is_empty(),
        "{:?}",
        render.format_errors
    );
    let bytes = fs::read(artifacts.join(render.pdf.unwrap().path)).unwrap();
    let doc = lopdf::Document::load_mem(&bytes).unwrap();
    let text = doc
        .extract_text(&[1])
        .unwrap()
        .split_whitespace()
        .collect::<String>();
    // Different font subsets may be emitted in separate runs, interleaved with music glyphs.
    for ch in "春风明月陈辉作曲山川湖海".chars() {
        assert_eq!(text.matches(ch).count(), 1, "{text:?}");
    }

    let protected = ossia_engine::protect_pdf(&bytes, "test").unwrap();
    let reopened = lopdf::Document::load_mem_with_options(
        &protected,
        lopdf::LoadOptions::with_password("test"),
    )
    .unwrap();
    assert!(reopened.extract_text(&[1]).unwrap().contains('春'));
    let outlined = engine.outline_pdf(&bytes, &run).unwrap();
    let paths = lopdf::Document::load_mem(&outlined).unwrap();
    assert_eq!(paths.get_pages().len(), 1);
    assert!(
        paths
            .get_page_fonts(paths.get_pages()[&1])
            .unwrap()
            .is_empty()
    );
}
