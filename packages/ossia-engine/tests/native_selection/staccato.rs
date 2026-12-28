use super::*;

#[test]
#[ignore = "requires OSSIA_TEST_LILYPOND_ROOT with the locked LilyPond distribution"]
fn staccato_follows_the_stem_only_when_sibling_voices_are_spacers() {
    let root = PathBuf::from(std::env::var_os("OSSIA_TEST_LILYPOND_ROOT").unwrap());
    let work = tempfile::tempdir().unwrap();
    let run = RunContext::default();
    let engine = Engine::verify(&root, &work.path().join("scratch"), &run).unwrap();
    let source = r#"\version "2.26.0"
\score { \new Staff {
  << \context Voice = "ossia-voice-a" { \voiceOne \revert Rest.staff-position
       <c' e'>4 \staccato d'4 ^\staccato \once \override Stem.direction = #DOWN d''2 \staccato }
     \context Voice = "ossia-voice-b" { \voiceTwo s1 } >> \bar "|"
  << \context Voice = "ossia-voice-a" { \voiceOne s1 }
     \context Voice = "ossia-voice-b" { \voiceTwo \revert Rest.staff-position g''2-. a''2 _\staccato } >> \bar "|"
  << \context Voice = "ossia-voice-a" { \voiceOne \revert Rest.staff-position c''2 \staccato r2 }
     \context Voice = "ossia-voice-b" { \voiceTwo \revert Rest.staff-position g'2 \staccato r2 } >> \bar "|."
} \layout {} }"#;
    assert_eq!(
        dot_sides(&engine, &run, work.path(), source),
        [false, true, true, true, false, true, false]
    );
    let snapshot = SourceSnapshot::new(DocumentId::new(), source.as_bytes().to_vec()).unwrap();
    let xml = engine.export_musicxml(&snapshot, &run).unwrap();
    let doc = roxmltree::Document::parse(std::str::from_utf8(&xml).unwrap()).unwrap();
    let placement = doc
        .descendants()
        .filter(|n| n.has_tag_name("staccato"))
        .map(|n| n.attribute("placement"))
        .collect::<Vec<_>>();
    assert_eq!(
        placement,
        [
            None,
            Some("above"),
            None,
            None,
            Some("below"),
            Some("above"),
            Some("below")
        ]
    );
}

#[test]
#[ignore = "requires OSSIA_TEST_LILYPOND_ROOT with the locked LilyPond distribution"]
fn staccato_tweaks_survive_musicxml_and_real_polyphony_stays_outward() {
    let root = PathBuf::from(std::env::var_os("OSSIA_TEST_LILYPOND_ROOT").unwrap());
    let work = tempfile::tempdir().unwrap();
    let run = RunContext::default();
    let engine = Engine::verify(&root, &work.path().join("scratch"), &run).unwrap();
    let source = r#"\version "2.26.0"
\score { \new Staff {
 << \context Voice = "ossia-voice-a" { \voiceOne c''2 -\tweak direction #DOWN \staccato d''2 \staccato }
    \context Voice = "ossia-voice-b" { \voiceTwo s1 } >> \bar "|"
 << \context Voice = "ossia-voice-a" { \voiceOne c''2 d''2 \staccato }
    \context Voice = "ossia-voice-b" { \voiceTwo s2 g'2_\staccato } >> \bar "|"
 << \context Voice = "ossia-voice-a" { \voiceOne \once \override Script.direction = #DOWN c''2 \staccato d''2 \staccato }
    \context Voice = "ossia-voice-b" { \voiceTwo s1 } >> \bar "|"
 << \context Voice = "ossia-voice-a" { \voiceOne <c'' e''>2 -\tweak Script.direction #DOWN \staccato d''2 -\tweak color #red \staccato }
    \context Voice = "ossia-voice-b" { \voiceTwo s1 } >> \bar "|."
} \layout {} }"#;
    let snapshot = SourceSnapshot::new(DocumentId::new(), source.as_bytes().to_vec()).unwrap();
    let xml = engine.export_musicxml(&snapshot, &run).unwrap();
    let xml = std::str::from_utf8(&xml).unwrap();
    let doc = roxmltree::Document::parse(xml).unwrap();
    let placements = doc
        .descendants()
        .filter(|n| n.has_tag_name("staccato"))
        .map(|n| n.attribute("placement"))
        .collect::<Vec<_>>();
    assert_eq!(
        placements,
        [
            Some("below"),
            None,
            Some("above"),
            Some("below"),
            Some("below"),
            None,
            Some("below"),
            None
        ]
    );
    let returned = ossia_musicxml2ly::convert(xml, Default::default()).unwrap();
    assert_eq!(returned.matches(r"_\staccato").count(), 4, "{returned}");
    assert_eq!(returned.matches(r"^\staccato").count(), 1, "{returned}");
    let expected = [false, false, true, false, false, false, false, false];
    assert_eq!(dot_sides(&engine, &run, work.path(), source), expected);
    assert_eq!(dot_sides(&engine, &run, work.path(), &returned), expected);
}

fn dot_sides(engine: &Engine, run: &RunContext, work: &std::path::Path, source: &str) -> Vec<bool> {
    let snapshot = SourceSnapshot::new(DocumentId::new(), source.as_bytes().to_vec()).unwrap();
    let assets = work.join("assets");
    let render = engine
        .compile(
            &snapshot,
            &CompileOptions {
                formats: vec![RenderFormat::Svg],
                point_and_click: true,
            },
            &assets,
            run,
        )
        .unwrap();
    assert!(
        render.format_errors.is_empty(),
        "{:?}",
        render.format_errors
    );
    let svg = fs::read_to_string(assets.join(&render.pages[0].artifact.path)).unwrap();
    let layout = build_layout(&build_index(source), &[SvgPage { page: 1, svg: &svg }]).unwrap();
    let objects = &layout.pages[0].objects;
    let mut dots = Vec::new();
    for dot in objects.iter().filter(|o| o.kind == "Script" && !o.hit_only) {
        let span = dot.span.unwrap();
        let mark = &source[span.byte_start..span.byte_end];
        assert!(
            mark.ends_with(r"\staccato") || matches!(mark, "-." | "_."),
            "{mark:?}"
        );
        let heads: Vec<_> = objects
            .iter()
            .filter(|o| {
                o.kind == "NoteHead"
                    && !o.hit_only
                    && o.graphic_id
                        .as_ref()
                        .is_some_and(|id| dot.owners.contains(id))
            })
            .collect();
        assert!(!heads.is_empty());
        let above = heads.iter().all(|head| dot.bbox.y1 < head.bbox.y0);
        assert!(above || heads.iter().all(|head| dot.bbox.y0 > head.bbox.y1));
        dots.push((span.byte_start, above));
    }
    dots.sort();
    dots.iter().map(|d| d.1).collect()
}

#[test]
#[ignore = "requires OSSIA_TEST_LILYPOND_ROOT with the locked LilyPond distribution"]
fn new_musicxml_staccato_needs_no_legacy_adjustment() {
    let root = PathBuf::from(std::env::var_os("OSSIA_TEST_LILYPOND_ROOT").unwrap());
    let work = tempfile::tempdir().unwrap();
    let run = RunContext::default();
    let engine = Engine::verify(&root, &work.path().join("scratch"), &run).unwrap();
    let xml = r#"<score-partwise version="4.0">
      <part-list><score-part id="P1"><part-name>Part</part-name></score-part></part-list>
      <part id="P1"><measure number="1">
        <attributes><divisions>1</divisions><time><beats>4</beats><beat-type>4</beat-type></time></attributes>
        <note><pitch><step>C</step><octave>4</octave></pitch><duration>2</duration><voice>1</voice><type>half</type><stem>up</stem>
            <notations><articulations><staccato/></articulations></notations></note>
        <note><pitch><step>D</step><octave>4</octave></pitch><duration>2</duration><voice>1</voice><type>half</type><stem>up</stem>
            <notations><articulations><staccato placement="above"/></articulations></notations></note>
        <backup><duration>4</duration></backup>
        <note print-object="no"><rest/><duration>4</duration><voice>2</voice><type>whole</type></note>
      </measure></part></score-partwise>"#;
    let source = ossia_musicxml2ly::convert(xml, Default::default()).unwrap();
    assert!(ossia_score::automatic_staccatos(&source).is_empty());
    assert_eq!(
        dot_sides(&engine, &run, work.path(), &source),
        [false, true]
    );
    let snapshot = SourceSnapshot::new(DocumentId::new(), source.into_bytes()).unwrap();
    let bytes = engine.export_musicxml(&snapshot, &run).unwrap();
    let doc = roxmltree::Document::parse(std::str::from_utf8(&bytes).unwrap()).unwrap();
    let placements = doc
        .descendants()
        .filter(|n| n.has_tag_name("staccato"))
        .map(|n| n.attribute("placement"))
        .collect::<Vec<_>>();
    assert_eq!(placements, [None, Some("above")]);
}

#[test]
#[ignore = "requires OSSIA_TEST_LILYPOND_ROOT with the locked LilyPond distribution"]
fn staccato_direction_does_not_leak_across_microtones_or_chained_tweaks() {
    let root = PathBuf::from(std::env::var_os("OSSIA_TEST_LILYPOND_ROOT").unwrap());
    let work = tempfile::tempdir().unwrap();
    let run = RunContext::default();
    let engine = Engine::verify(&root, &work.path().join("scratch"), &run).unwrap();
    let source = r#"\version "2.26.0"
\score { \new Staff {
 << \context Voice = "ossia-voice-a" { \voiceOne \once \override Script.direction = #UP gih'2 \staccato d''2 \staccato }
    \context Voice = "ossia-voice-b" { \voiceTwo s1 } >> \bar "|"
 << \context Voice = "ossia-voice-a" { \voiceOne c''2 -\tweak direction #UP -\tweak extra-offset #'(0 . 0) \staccato d''2 \staccato }
    \context Voice = "ossia-voice-b" { \voiceTwo s1 } >> \bar "|"
 << \context Voice = "ossia-voice-a" { \voiceOne c''2 -\tweak circled-tip ##t \< d''2 \staccato \! }
    \context Voice = "ossia-voice-b" { \voiceTwo s1 } >> \bar "|."
} \layout {} }"#;
    assert_eq!(
        dot_sides(&engine, &run, work.path(), source),
        [true, false, true, false, false]
    );
    let snapshot = SourceSnapshot::new(DocumentId::new(), source.as_bytes().to_vec()).unwrap();
    let bytes = engine.export_musicxml(&snapshot, &run).unwrap();
    let doc = roxmltree::Document::parse(std::str::from_utf8(&bytes).unwrap()).unwrap();
    let placements = doc
        .descendants()
        .filter(|n| n.has_tag_name("staccato"))
        .map(|n| n.attribute("placement"))
        .collect::<Vec<_>>();
    assert_eq!(placements, [Some("above"), None, Some("above"), None, None]);
}
