use super::*;

#[test]
#[ignore = "requires OSSIA_TEST_LILYPOND_ROOT with the locked LilyPond distribution"]
fn tab_staff_notes_are_independent_and_playable() {
    let root = PathBuf::from(
        std::env::var_os("OSSIA_TEST_LILYPOND_ROOT").expect("set OSSIA_TEST_LILYPOND_ROOT"),
    );
    let work = tempfile::tempdir().unwrap();
    let artifacts = work.path().join("artifacts");
    let engine =
        Engine::verify(&root, &work.path().join("scratch"), &RunContext::default()).unwrap();
    let source = r#"\version "2.26.0"
music = {
  a,8\5 c\5 e\4 a\3 e\4 c\5 e\4 c\5 |
  <a,\5 e\4 a\3 c'\2 e'\1>1 \bar "|."
}
\score {
  \new StaffGroup <<
    \new Staff \with { \clef "treble_8" } { \omit StringNumber \music }
    \new TabStaff { \music }
  >>
  \layout { }
  \midi { \context { \TabStaff \remove "Staff_performer" } }
}
"#;
    let snapshot = SourceSnapshot::new(DocumentId::new(), source.as_bytes().to_vec()).unwrap();
    let render = engine
        .compile(
            &snapshot,
            &CompileOptions {
                formats: vec![RenderFormat::Svg, RenderFormat::Midi],
                point_and_click: true,
            },
            &artifacts,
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
    let notes = pages
        .iter()
        .flat_map(|page| &page.elements)
        .filter(|element| {
            matches!(
                element.region.element_kind.as_deref(),
                Some("NoteHead" | "TabNoteHead")
            )
        })
        .collect::<Vec<_>>();
    let staff_notes = notes
        .iter()
        .copied()
        .filter(|element| element.region.staff_index == Some(0))
        .collect::<Vec<_>>();
    let tab_notes = notes
        .iter()
        .copied()
        .filter(|element| element.region.staff_index == Some(1))
        .collect::<Vec<_>>();
    assert_eq!(tab_notes.len(), 13, "{notes:#?}");
    assert_eq!(index.staves.len(), 2);
    assert_eq!(layout.pages[0].systems.len(), 1);
    assert_eq!(layout.pages[0].systems[0].staves.len(), 2);

    let midi = ossia_score::parse_midi(
        &fs::read(artifacts.join(&render.midi.as_ref().unwrap().path)).unwrap(),
    )
    .unwrap();
    let playback =
        ossia_score::build_playback(&index, &layout, &midi, ossia_score::ContentHash::of(b"tab"))
            .unwrap();
    let system = &layout.pages[0].systems[0];
    let tab_staff = &system.staves[1];
    let staff_space = layout.pages[0].staff_space;
    for tab in &tab_notes {
        assert!(
            tab.hit_bounds.iter().all(|bounds| {
                bounds.y0 >= tab_staff.top - staff_space * 2.
                    && bounds.y1 <= tab_staff.bot + staff_space * 2.
            }),
            "tab hit bounds include another staff: {tab:#?}"
        );
    }
    assert!(
        playback
            .systems
            .iter()
            .any(|span| { span.y0 <= system.top && span.y1 >= system.bot })
    );
    for tab in &tab_notes {
        let staff_note = staff_notes
            .iter()
            .find(|note| note.region.spans == tab.region.spans)
            .expect("tab note has no matching staff note");
        assert_ne!(
            staff_note.region.target, tab.region.target,
            "different staves must use different element ids"
        );
        assert_eq!(
            tab.region.occurrences.len(),
            1,
            "tab annotation must stay on the tab staff"
        );
        let selected = ossia_score::hit_selection(
            &index,
            &pages,
            pages[0].page,
            (tab.bounds.x0 + tab.bounds.x1) / 2.,
            (tab.bounds.y0 + tab.bounds.y1) / 2.,
        )
        .unwrap()
        .expect("tab note is not selectable");
        assert_eq!(selected.target, tab.region.target);
        let ossia_types::SelectionTarget::Element { element_id } = &selected.target else {
            panic!("tab note selected as a measure");
        };
        let group = playback
            .groups
            .iter()
            .find(|group| group.element_ids.contains(element_id))
            .expect("tab note is missing from playback groups");
        let ossia_types::SelectionTarget::Element {
            element_id: staff_element_id,
        } = &staff_note.region.target
        else {
            panic!("staff note is not an element");
        };
        assert!(
            group.element_ids.contains(staff_element_id),
            "the tab note and its staff note must share a playback group: tab={tab:#?} group={group:#?} groups={:#?}",
            playback.groups
        );
    }
}

#[test]
#[ignore = "requires OSSIA_TEST_LILYPOND_ROOT with the locked LilyPond distribution"]
fn standalone_tab_staff_is_selectable_and_playable() {
    let root = PathBuf::from(
        std::env::var_os("OSSIA_TEST_LILYPOND_ROOT").expect("set OSSIA_TEST_LILYPOND_ROOT"),
    );
    let work = tempfile::tempdir().unwrap();
    let artifacts = work.path().join("artifacts");
    let engine =
        Engine::verify(&root, &work.path().join("scratch"), &RunContext::default()).unwrap();
    let source = r#"\version "2.26.0"
music = {
  \time 4/4
  \key a \minor
  a,8\5 c\5 e\4 a\3 e\4 c\5 e\4 c\5 |
  <a,\5 e\4 a\3 c'\2 e'\1>1 \bar "|."
}
\score {
  \new TabStaff {
    \set Staff.midiInstrument = "acoustic guitar (nylon)"
    \music
  }
  \layout { }
  \midi { }
}
"#;
    let snapshot = SourceSnapshot::new(DocumentId::new(), source.as_bytes().to_vec()).unwrap();
    let render = engine
        .compile(
            &snapshot,
            &CompileOptions {
                formats: vec![RenderFormat::Svg, RenderFormat::Midi],
                point_and_click: true,
            },
            &artifacts,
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
                fs::read_to_string(artifacts.join(&page.artifact.path)).unwrap(),
            )
        })
        .collect();
    let index = build_index(source);
    assert_eq!(index.staves.len(), 1);
    assert_eq!(index.staves[0].kind, ossia_score::StaffKind::Tablature);
    let layout = build_layout(
        &index,
        &svgs
            .iter()
            .map(|(page, svg)| SvgPage { page: *page, svg })
            .collect::<Vec<_>>(),
    )
    .unwrap();
    assert_eq!(layout.pages[0].systems.len(), 1);
    assert_eq!(layout.pages[0].systems[0].staves.len(), 1);
    let pages = selection_geometry(&index, &layout).unwrap();
    let notes = pages
        .iter()
        .flat_map(|page| &page.elements)
        .filter(|element| {
            matches!(
                element.region.element_kind.as_deref(),
                Some("NoteHead" | "TabNoteHead")
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(notes.len(), 13, "{notes:#?}");
    assert!(
        notes
            .iter()
            .all(|note| note.region.element_kind.as_deref() == Some("TabNoteHead"))
    );
    let midi = ossia_score::parse_midi(
        &fs::read(artifacts.join(&render.midi.as_ref().unwrap().path)).unwrap(),
    )
    .unwrap();
    let playback =
        ossia_score::build_playback(&index, &layout, &midi, ossia_score::ContentHash::of(b"tab"))
            .unwrap();
    let system = &layout.pages[0].systems[0];
    assert!(
        playback
            .systems
            .iter()
            .any(|span| { span.y0 <= system.top && span.y1 >= system.bot })
    );
    for note in notes {
        assert_eq!(note.region.staff_index, Some(0));
        let selected = ossia_score::hit_selection(
            &index,
            &pages,
            pages[0].page,
            (note.bounds.x0 + note.bounds.x1) / 2.,
            (note.bounds.y0 + note.bounds.y1) / 2.,
        )
        .unwrap()
        .expect("tab note is not selectable");
        assert_eq!(selected.target, note.region.target);
        let ossia_types::SelectionTarget::Element { element_id } = &selected.target else {
            panic!("tab note selected as a measure");
        };
        assert!(
            playback
                .groups
                .iter()
                .any(|group| group.element_ids.contains(element_id)),
            "tab note is missing from playback groups: {element_id}"
        );
    }
}

#[test]
#[ignore = "requires OSSIA_TEST_LILYPOND_ROOT with the locked LilyPond distribution"]
fn simultaneous_notes_on_multiple_staves_reach_playback() {
    let root = PathBuf::from(
        std::env::var_os("OSSIA_TEST_LILYPOND_ROOT").expect("set OSSIA_TEST_LILYPOND_ROOT"),
    );
    let work = tempfile::tempdir().unwrap();
    let artifacts = work.path().join("artifacts");
    let engine =
        Engine::verify(&root, &work.path().join("scratch"), &RunContext::default()).unwrap();
    let source = r#"\version "2.26.0"
music = { c'1 }
\score {
  <<
    \new Staff { \set Staff.midiInstrument = "acoustic grand" \music }
    \new Staff { \set Staff.midiInstrument = "violin" \music }
  >>
  \layout { }
  \midi { }
}
"#;
    let snapshot = SourceSnapshot::new(DocumentId::new(), source.as_bytes().to_vec()).unwrap();
    let render = engine
        .compile(
            &snapshot,
            &CompileOptions {
                formats: vec![RenderFormat::Svg, RenderFormat::Midi],
                point_and_click: true,
            },
            &artifacts,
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
    let notes = pages
        .iter()
        .flat_map(|page| &page.elements)
        .filter(|element| element.region.element_kind.as_deref() == Some("NoteHead"))
        .collect::<Vec<_>>();
    assert_eq!(notes.len(), 2);
    assert_ne!(notes[0].region.target, notes[1].region.target);
    assert!(notes.iter().all(|note| note.region.occurrences.len() == 1));
    let midi = ossia_score::parse_midi(
        &fs::read(artifacts.join(&render.midi.as_ref().unwrap().path)).unwrap(),
    )
    .unwrap();
    assert_eq!(
        midi.tracks
            .iter()
            .flat_map(|track| &track.notes)
            .filter(|note| note.time == 0 && note.note == 60)
            .count(),
        2
    );
    let playback = ossia_score::build_playback(
        &index,
        &layout,
        &midi,
        ossia_score::ContentHash::of(b"staves"),
    )
    .unwrap();
    assert_eq!(
        playback
            .notes
            .iter()
            .filter(|note| note.start_seconds == 0.0 && note.pitch == 60)
            .count(),
        2
    );
    assert_eq!(playback.groups.len(), 2);
    assert!(
        playback
            .parts
            .iter()
            .all(|part| part.id.starts_with("part:")),
        "{:?}",
        playback.parts
    );
    for group in &playback.groups {
        assert_eq!(group.element_ids.len(), 1);
        assert_eq!(group.pitches, vec![60]);
        let note = playback
            .notes
            .iter()
            .find(|note| Some(&note.part_id) == group.part_id.as_ref())
            .unwrap();
        assert_eq!(
            note.instrument,
            if group.staff_index == Some(0) {
                SampleInstrument::Piano
            } else {
                SampleInstrument::Violin
            }
        );
    }
}
