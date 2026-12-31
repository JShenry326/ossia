use super::*;

#[test]
#[ignore = "requires OSSIA_TEST_LILYPOND_ROOT with the locked LilyPond distribution"]
fn default_symbols_reused_voices_and_dynamic_headers_keep_their_source_identity() {
    let root = PathBuf::from(
        std::env::var_os("OSSIA_TEST_LILYPOND_ROOT").expect("set OSSIA_TEST_LILYPOND_ROOT"),
    );
    let work = tempfile::tempdir().unwrap();
    let engine =
        Engine::verify(&root, &work.path().join("scratch"), &RunContext::default()).unwrap();
    let source = r#"\version "2.26.0"
TitleText = "标题变量"
NoAuthor = ##f
\header { title = \TitleText subtitle = #(string-append "动态" "标题") arranger = \NoAuthor copyright = #(if #f "hidden" #f) }
Shared = { c'1( | \break d'1) \bar "|." }
\score { \new PianoStaff << \new Staff = "upper" \Shared \new Staff = "lower" \Shared >> \layout {} }
"#;
    let snapshot = SourceSnapshot::new(DocumentId::new(), source.as_bytes().to_vec()).unwrap();
    let render = engine
        .compile(
            &snapshot,
            &CompileOptions {
                formats: vec![RenderFormat::Svg],
                point_and_click: true,
            },
            &work.path().join("artifacts"),
            &RunContext::default(),
        )
        .unwrap();
    assert!(
        render.format_errors.is_empty(),
        "{:?}",
        render.format_errors
    );
    let svg = fs::read_to_string(
        work.path()
            .join("artifacts")
            .join(&render.pages[0].artifact.path),
    )
    .unwrap();
    assert!(!svg.contains("ossia:") && !svg.contains("/private/"));
    let index = build_index(source);
    let layout = build_layout(&index, &[SvgPage { page: 1, svg: &svg }]).unwrap();
    let pages = selection_geometry(&index, &layout).unwrap();
    assert_eq!(pages[0].regions.len(), 4, "{:#?}", layout.columns);
    for kind in ["Clef", "TimeSignature"] {
        let generated = pages[0]
            .elements
            .iter()
            .filter(|e| e.region.element_kind.as_deref() == Some(kind))
            .collect::<Vec<_>>();
        assert!(generated.len() >= 2, "{kind}: {generated:#?}");
        for element in &generated {
            assert!(element.region.spans.is_empty());
            assert_eq!(
                source.as_bytes()[element.region.insertion_anchor.unwrap().byte_start - 1],
                b'{'
            );
            assert_eq!(
                element.region.occurrences.len(),
                if kind == "Clef" { 2 } else { 1 }
            );
        }
        assert_eq!(
            generated
                .iter()
                .map(|element| format!("{:?}", element.region.target))
                .collect::<std::collections::BTreeSet<_>>()
                .len(),
            2
        );
    }
    let notes = pages[0]
        .elements
        .iter()
        .filter(|e| e.region.element_kind.as_deref() == Some("NoteHead"))
        .collect::<Vec<_>>();
    assert_eq!(notes.len(), 4);
    assert_eq!(
        notes
            .iter()
            .map(|note| format!("{:?}", note.region.target))
            .collect::<std::collections::BTreeSet<_>>()
            .len(),
        4
    );
    assert!(notes.iter().all(|note| note.region.occurrences.len() == 1));
    let slurs = pages[0]
        .elements
        .iter()
        .filter(|e| e.region.element_kind.as_deref() == Some("Slur"))
        .collect::<Vec<_>>();
    assert_eq!(
        slurs
            .iter()
            .map(|slur| format!("{:?}", slur.region.target))
            .collect::<std::collections::BTreeSet<_>>()
            .len(),
        2
    );
    assert!(slurs.iter().all(|slur| slur.region.occurrences.len() == 2));
    for kind in ["header-title", "header-subtitle"] {
        let header = pages[0]
            .elements
            .iter()
            .find(|e| e.region.element_kind.as_deref() == Some(kind))
            .unwrap_or_else(|| panic!("missing {kind}"));
        let hit = ossia_score::hit_selection(
            &index,
            &pages,
            pages[0].page,
            (header.bounds.x0 + header.bounds.x1) / 2.,
            (header.bounds.y0 + header.bounds.y1) / 2.,
        )
        .unwrap()
        .unwrap_or_else(|| panic!("{kind} is not selectable"));
        assert_eq!(hit.target, header.region.target);
    }
    assert!(!pages[0].elements.iter().any(|e| matches!(
        e.region.element_kind.as_deref(),
        Some("header-copyright" | "header-arranger")
    )));
}

#[test]
#[ignore = "requires OSSIA_TEST_LILYPOND_ROOT with the locked LilyPond distribution"]
fn native_source_selection_matches_static_render() {
    let root = PathBuf::from(
        std::env::var_os("OSSIA_TEST_LILYPOND_ROOT").expect("set OSSIA_TEST_LILYPOND_ROOT"),
    );
    let source = fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/fixtures/inputs/polyphonic-pages.ly"),
    )
    .unwrap();
    let work = tempfile::tempdir().unwrap();
    let engine =
        Engine::verify(&root, &work.path().join("scratch"), &RunContext::default()).unwrap();
    let snapshot = SourceSnapshot::new(DocumentId::new(), source.as_bytes().to_vec()).unwrap();
    let mut renders = Vec::new();
    for point_and_click in [false, true] {
        let render = engine
            .compile(
                &snapshot,
                &CompileOptions {
                    formats: vec![RenderFormat::Svg, RenderFormat::Midi],
                    point_and_click,
                },
                &work.path().join("artifacts"),
                &RunContext::default(),
            )
            .unwrap();
        assert!(
            render.format_errors.is_empty(),
            "{:?}",
            render.format_errors
        );
        renders.push(render);
    }
    assert_eq!(
        renders[0].midi.as_ref().unwrap().sha256,
        renders[1].midi.as_ref().unwrap().sha256
    );
    assert_eq!(renders[0].pages.len(), renders[1].pages.len());
    let mut svgs = Vec::new();
    for (plain, interactive) in renders[0].pages.iter().zip(&renders[1].pages) {
        let images = [plain, interactive].map(|page| {
            let svg = fs::read(work.path().join("artifacts").join(&page.artifact.path)).unwrap();
            let png = engine
                .rasterize_svg(
                    &svg,
                    1200,
                    &work.path().join("pixels"),
                    &RunContext::default(),
                )
                .unwrap();
            (svg, png.sha256)
        });
        assert_eq!(images[0].1, images[1].1, "page {} changed", plain.page);
        svgs.push((
            interactive.page,
            String::from_utf8(images[1].0.clone()).unwrap(),
        ));
    }
    let index = build_index(&source);
    let layout = build_layout(
        &index,
        &svgs
            .iter()
            .map(|(page, svg)| SvgPage { page: *page, svg })
            .collect::<Vec<_>>(),
    )
    .unwrap();
    let pages = selection_geometry(&index, &layout).unwrap();
    let mut notes = 0;
    for page in pages.iter() {
        let note = page
            .elements
            .iter()
            .find(|e| {
                e.region.element_kind.as_deref() == Some("NoteHead")
                    && e.region.staff_index == Some(0)
            })
            .expect("page has no selectable upper-staff notes");
        notes += page
            .elements
            .iter()
            .filter(|e| e.region.element_kind.as_deref() == Some("NoteHead"))
            .count();
        let selected = ossia_score::hit_selection(
            &index,
            &pages,
            page.page,
            (note.bounds.x0 + note.bounds.x1) / 2.,
            (note.bounds.y0 + note.bounds.y1) / 2.,
        )
        .unwrap()
        .unwrap();
        assert_eq!(selected.target, note.region.target);
        let region = page
            .regions
            .iter()
            .find(|r| r.locator.staff_index == 0)
            .unwrap();
        let prefix = page
            .elements
            .iter()
            .filter(|e| {
                e.region.staff_index == Some(0)
                    && matches!(
                        e.region.element_kind.as_deref(),
                        Some("Clef" | "TimeSignature" | "KeySignature")
                    )
                    && e.bounds.x0 < note.bounds.x0
                    && e.bounds.y0 < region.bounds.y1
                    && e.bounds.y1 > region.bounds.y0
            })
            .map(|e| e.bounds.x1)
            .max_by(f64::total_cmp)
            .unwrap();
        assert!(
            region.bounds.x0 > prefix,
            "page {} includes the prefix",
            page.page
        );
    }
    println!(
        "verified {} pages, {notes} selectable note heads; static pixels and MIDI match",
        pages.len()
    );
}

#[test]
#[ignore = "requires OSSIA_TEST_LILYPOND_ROOT with the locked LilyPond distribution"]
fn graphical_tempo_keeps_interactive_svg_well_formed() {
    let root = PathBuf::from(
        std::env::var_os("OSSIA_TEST_LILYPOND_ROOT").expect("set OSSIA_TEST_LILYPOND_ROOT"),
    );
    let work = tempfile::tempdir().unwrap();
    let engine =
        Engine::verify(&root, &work.path().join("scratch"), &RunContext::default()).unwrap();
    let source = r#"\version "2.26.0"
\score { \new Staff {
  \tempo \markup { \rhythm { 4 } = 81 }
  c'1 | d'1 \bar "|."
} \layout {} }
"#;
    let snapshot = SourceSnapshot::new(DocumentId::new(), source.as_bytes().to_vec()).unwrap();
    let artifacts = work.path().join("artifacts");
    let render = engine
        .compile(
            &snapshot,
            &CompileOptions {
                formats: vec![RenderFormat::Svg],
                point_and_click: true,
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
    let svgs: Vec<_> = render
        .pages
        .iter()
        .map(|page| {
            (
                page.page,
                fs::read_to_string(artifacts.join(&page.artifact.path)).unwrap(),
            )
        })
        .collect();
    let index = build_index(source);
    let layout = build_layout(
        &index,
        &svgs
            .iter()
            .map(|(page, svg)| SvgPage { page: *page, svg })
            .collect::<Vec<_>>(),
    )
    .unwrap();
    let pages = selection_geometry(&index, &layout).unwrap();
    let elements = pages
        .iter()
        .flat_map(|page| &page.elements)
        .collect::<Vec<_>>();
    assert!(
        elements
            .iter()
            .any(|element| element.region.element_kind.as_deref() == Some("MetronomeMark")),
        "{elements:#?}"
    );
    let tempo = elements
        .iter()
        .find(|element| element.region.element_kind.as_deref() == Some("MetronomeMark"))
        .unwrap();
    assert!(tempo.bounds.x1 - tempo.bounds.x0 > 4., "{tempo:#?}");
    let hit = ossia_score::hit_selection(
        &index,
        &pages,
        pages[0].page,
        tempo.bounds.x1 - 0.1,
        (tempo.bounds.y0 + tempo.bounds.y1) / 2.,
    )
    .unwrap()
    .expect("tempo tail is not selectable");
    assert_eq!(hit.target, tempo.region.target);
    assert!(
        elements
            .iter()
            .any(|element| element.region.element_kind.as_deref() == Some("NoteHead")),
        "{elements:#?}"
    );
}

#[test]
#[ignore = "requires OSSIA_TEST_LILYPOND_ROOT with the locked LilyPond distribution"]
fn printed_comparison_tracks_headers_markup_and_marks() {
    let root = PathBuf::from(std::env::var_os("OSSIA_TEST_LILYPOND_ROOT").unwrap());
    let work = tempfile::tempdir().unwrap();
    let engine =
        Engine::verify(&root, &work.path().join("scratch"), &RunContext::default()).unwrap();
    let render = |source: &str| {
        let snapshot = SourceSnapshot::new(DocumentId::new(), source.as_bytes().to_vec()).unwrap();
        let artifacts = work.path().join("artifacts");
        let output = engine
            .compile(
                &snapshot,
                &CompileOptions {
                    formats: vec![RenderFormat::Svg],
                    point_and_click: true,
                },
                &artifacts,
                &RunContext::default(),
            )
            .unwrap();
        assert!(
            output.format_errors.is_empty(),
            "{:?}",
            output.format_errors
        );
        let svg = fs::read_to_string(artifacts.join(&output.pages[0].artifact.path)).unwrap();
        let index = build_index(source);
        let layout = build_layout(&index, &[SvgPage { page: 1, svg: &svg }]).unwrap();
        (index, layout)
    };
    let source = r#"\version "2.26.0"
\header { title = "晨曲" composer = "A & B" }
\markup { "Before playing" }
music = { \mark \markup "A" \tempo "Adagio" 4 = 60 c'1^"dolce" | d'1 | }
\score { \new Staff \music \layout {} }
"#;
    let (a, x) = render(source);
    let (b, y) = render(
        &source
            .replace("晨曲", "晚曲")
            .replace("A & B", "B & C")
            .replace("Before playing", "After playing")
            .replace("\"A\"", "\"B\"")
            .replace("60", "80")
            .replace("dolce", "forte"),
    );
    let (_, bars) = ossia_score::compare_measures(&a, &b);
    let changes = ossia_score::compare_pages((&a, &x), (&b, &y), &bars).unwrap();
    for kind in [
        "header-title",
        "header-composer",
        "PageText",
        "RehearsalMark",
        "MetronomeMark",
        "TextScript",
    ] {
        let change = changes
            .iter()
            .find(|c| c.element_kind == kind)
            .unwrap_or_else(|| panic!("missing {kind}: {changes:?}"));
        assert_eq!(change.kind, ossia_types::DifferenceKind::Modified);
        assert!(change.left.as_ref().unwrap().bounds.x1 > change.left.as_ref().unwrap().bounds.x0);
        if kind == "TextScript" {
            assert_eq!(change.measure_index, Some(0));
        }
    }
    assert_eq!(changes.len(), 6, "{changes:?}");
}
