use super::*;

#[test]
#[ignore = "requires OSSIA_TEST_LILYPOND_ROOT with the locked LilyPond distribution"]
fn instrument_names_have_selectable_source_bounds() {
    let root = PathBuf::from(
        std::env::var_os("OSSIA_TEST_LILYPOND_ROOT").expect("set OSSIA_TEST_LILYPOND_ROOT"),
    );
    let work = tempfile::tempdir().unwrap();
    let engine =
        Engine::verify(&root, &work.path().join("scratch"), &RunContext::default()).unwrap();
    let source = r#"\version "2.26.0"
\score { << \new PianoStaff <<
  \set PianoStaff.instrumentName = "Piano"
  \set PianoStaff.shortInstrumentName = "Pno"
  \new Staff { c'1 \break d'1 \bar "|." }
  \new Staff { c1 }
>> >> \layout {} }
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
    let svgs: Vec<_> = render
        .pages
        .iter()
        .map(|page| {
            (
                page.page,
                fs::read_to_string(work.path().join("artifacts").join(&page.artifact.path))
                    .unwrap(),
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
    for (kind, raw) in [
        (
            "InstrumentName",
            "\\set PianoStaff.instrumentName = \"Piano\"",
        ),
        (
            "ShortInstrumentName",
            "\\set PianoStaff.shortInstrumentName = \"Pno\"",
        ),
    ] {
        let name = elements
            .iter()
            .find(|element| element.region.element_kind.as_deref() == Some(kind))
            .unwrap_or_else(|| panic!("missing {kind}: {elements:#?}"));
        assert_eq!(
            &source[name.region.spans[0].byte_start..name.region.spans[0].byte_end],
            raw,
            "{kind}"
        );
        let hit = ossia_score::hit_selection(
            &index,
            &pages,
            pages[0].page,
            (name.bounds.x0 + name.bounds.x1) / 2.,
            (name.bounds.y0 + name.bounds.y1) / 2.,
        )
        .unwrap()
        .expect("instrument name is not selectable");
        assert_eq!(hit.target, name.region.target, "{kind}");
    }
}

#[test]
#[ignore = "requires OSSIA_TEST_LILYPOND_ROOT with the locked LilyPond distribution"]
fn chord_mode_symbols_are_selectable_source_elements() {
    let root = PathBuf::from(
        std::env::var_os("OSSIA_TEST_LILYPOND_ROOT").expect("set OSSIA_TEST_LILYPOND_ROOT"),
    );
    let work = tempfile::tempdir().unwrap();
    let engine =
        Engine::verify(&root, &work.path().join("scratch"), &RunContext::default()).unwrap();
    let source = r#"\version "2.26.0"
harmonies = \chordmode {
  b1:m7 |
  a1/e |
}
\score {
  <<
    \new ChordNames \harmonies
    \new Staff { b'1 | a'1 }
  >>
  \layout {}
}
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
        "{:#?}",
        render.format_errors
    );
    let svgs: Vec<_> = render
        .pages
        .iter()
        .map(|page| {
            (
                page.page,
                fs::read_to_string(work.path().join("artifacts").join(&page.artifact.path))
                    .unwrap(),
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
    let symbols = pages
        .iter()
        .flat_map(|page| &page.elements)
        .filter(|element| element.region.element_kind.as_deref() == Some("ChordName"))
        .collect::<Vec<_>>();
    assert_eq!(symbols.len(), 2, "{symbols:#?}");
    for (symbol, expected) in symbols.iter().zip(["b1:m7", "a1/e"]) {
        assert!(
            !symbol.graphic_ids.is_empty(),
            "chord symbol has no annotation graphics: {symbol:#?}"
        );
        assert_eq!(
            &source[symbol.region.spans[0].byte_start..symbol.region.spans[0].byte_end],
            expected
        );
        let hit = ossia_score::hit_selection(
            &index,
            &pages,
            pages[0].page,
            (symbol.bounds.x0 + symbol.bounds.x1) / 2.,
            (symbol.bounds.y0 + symbol.bounds.y1) / 2.,
        )
        .unwrap()
        .expect("chord symbol is not selectable");
        assert_eq!(hit.target, symbol.region.target);
    }
}

#[test]
#[ignore = "requires OSSIA_TEST_LILYPOND_ROOT with the locked LilyPond distribution"]
fn interactive_elements_have_exact_source_bounds_without_changing_the_score() {
    let root = PathBuf::from(
        std::env::var_os("OSSIA_TEST_LILYPOND_ROOT").expect("set OSSIA_TEST_LILYPOND_ROOT"),
    );
    let work = tempfile::tempdir().unwrap();
    let engine =
        Engine::verify(&root, &work.path().join("scratch"), &RunContext::default()).unwrap();
    let source = r#"\version "2.26.0"
\header {
  "title" = "点选测试"
  subtitle = \markup { \italic "第二行" }
  composer = "作者"
  copyright = "版权"
  "id: software" = "music21 v.10.5.2"
  "id: encoding-date" = "2026-11-07"
}
\layout { \context { \Staff printKeyCancellation = ##f } \context { \Score autoBeaming = ##f } }
Music = { \clef treble \key g \major \time 4/4 \tempo "Andante" 4 = 80
  <c' e' g'>4\p-. d'4^\markup { "表情" } e'4\< ( f'4 | g'1 )\! \mark \markup { "A" } \break
  r1 | c'1 \bar "|." }
\score { \new Staff \Music \layout {} \midi {} }
"#;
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
            "{:#?}",
            render.format_errors
        );
        renders.push(render);
    }
    assert_eq!(
        renders[0].midi.as_ref().unwrap().sha256,
        renders[1].midi.as_ref().unwrap().sha256
    );
    let pngs = renders
        .iter()
        .map(|render| {
            let svg = fs::read(
                work.path()
                    .join("artifacts")
                    .join(&render.pages[0].artifact.path),
            )
            .unwrap();
            engine
                .rasterize_svg(
                    &svg,
                    1200,
                    &work.path().join("pixels"),
                    &RunContext::default(),
                )
                .unwrap()
                .sha256
        })
        .collect::<Vec<_>>();
    assert_eq!(
        pngs[0], pngs[1],
        "interactive metadata must not change visible pixels"
    );
    let svgs: Vec<_> = renders[1]
        .pages
        .iter()
        .map(|p| {
            (
                p.page,
                fs::read_to_string(work.path().join("artifacts").join(&p.artifact.path)).unwrap(),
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
    let elements = pages.iter().flat_map(|p| &p.elements).collect::<Vec<_>>();
    for kind in ["Slur", "Hairpin"] {
        let curve = elements
            .iter()
            .find(|e| e.region.element_kind.as_deref() == Some(kind))
            .unwrap();
        assert!(
            !curve.hit_bounds.is_empty(),
            "missing ink bounds for {kind}"
        );
    }
    for (kind, raw) in [
        ("Clef", "\\clef treble"),
        ("TimeSignature", "\\time 4/4"),
        ("KeySignature", "\\key g \\major"),
        ("DynamicText", "\\p"),
        ("TextScript", "^\\markup { \"表情\" }"),
        ("RehearsalMark", "\\mark \\markup { \"A\" }"),
    ] {
        let object = elements
            .iter()
            .find(|e| e.region.element_kind.as_deref() == Some(kind))
            .unwrap();
        assert_eq!(
            &source[object.region.spans[0].byte_start..object.region.spans[0].byte_end],
            raw,
            "{kind}"
        );
    }
    for kind in [
        "header-title",
        "header-subtitle",
        "header-composer",
        "header-copyright",
        "NoteHead",
        "Rest",
        "Clef",
        "KeySignature",
        "TimeSignature",
        "DynamicText",
        "Script",
        "TextScript",
        "MetronomeMark",
        "RehearsalMark",
        "Hairpin",
        "Slur",
    ] {
        assert!(
            elements
                .iter()
                .any(|e| e.region.element_kind.as_deref() == Some(kind)),
            "missing {kind}: {elements:#?}"
        );
    }
    let chord: Vec<_> = elements
        .iter()
        .filter(|e| {
            e.region.element_kind.as_deref() == Some("NoteHead")
                && e.region
                    .spans
                    .iter()
                    .any(|s| ["c'", "e'", "g'"].contains(&&source[s.byte_start..s.byte_end]))
        })
        .collect();
    assert!(chord.len() >= 3, "{chord:#?}");
    assert!(
        pages.iter().any(|p| !p.regions.is_empty()),
        "index={index:?}; columns={:?}",
        layout.columns
    );
    for e in elements {
        assert!(
            e.bounds.x1 > e.bounds.x0 && e.bounds.y1 > e.bounds.y0,
            "{e:?}"
        );
        for span in &e.region.spans {
            assert!(
                !ossia_score::SourceMap::new(source)
                    .slice(*span)
                    .unwrap()
                    .is_empty()
            )
        }
    }
}

#[test]
#[ignore = "requires OSSIA_TEST_LILYPOND_ROOT with the locked LilyPond distribution"]
fn long_score_preserves_dot_and_accidental_owners_across_pages() {
    let root = PathBuf::from(std::env::var_os("OSSIA_TEST_LILYPOND_ROOT").unwrap());
    let work = tempfile::tempdir().unwrap();
    let engine =
        Engine::verify(&root, &work.path().join("scratch"), &RunContext::default()).unwrap();
    let mut source = String::from("\\version \"2.26.0\"\n{\n");
    for _ in 0..384 {
        source.push_str("cis'8. d'16 <ees' g'>8. fis'16 a'8 b' c'' d'' |\n");
    }
    source.push('}');
    let snapshot = SourceSnapshot::new(DocumentId::new(), source.into_bytes()).unwrap();
    let assets = work.path().join("assets");
    let render = engine
        .compile(
            &snapshot,
            &CompileOptions {
                formats: vec![RenderFormat::Svg],
                point_and_click: true,
            },
            &assets,
            &RunContext::default(),
        )
        .unwrap();
    assert!(
        render.format_errors.is_empty(),
        "{:?}",
        render.format_errors
    );
    assert!(render.pages.len() > 1);
    for page in render.pages {
        let svg = fs::read_to_string(assets.join(page.artifact.path)).unwrap();
        let doc = roxmltree::Document::parse(&svg).unwrap();
        let heads: std::collections::HashSet<_> = doc
            .descendants()
            .filter(|node| node.attribute("data-ossia-kind") == Some("NoteHead"))
            .map(|node| node.attribute("data-ossia-id").unwrap())
            .collect();
        for kind in ["Dots", "Accidental"] {
            let mut count = 0;
            for mark in doc
                .descendants()
                .filter(|node| node.attribute("data-ossia-kind") == Some(kind))
            {
                let owners = mark.attribute("data-ossia-owners").unwrap();
                assert!(
                    owners.split(',').all(|id| heads.contains(id)),
                    "{kind}: {owners}"
                );
                count += 1;
            }
            assert!(count > 0, "missing {kind} on page {}", page.page);
        }
    }
}
