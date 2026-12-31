use super::*;

#[test]
fn simultaneous_tie_stop_and_start_keep_notation_on_the_continuation() {
    let note = Xml::parse(
        r#"<note><tie type="stop"/><tie type="start"/>
            <notations><tied type="start" line-type="dashed" orientation="under"/></notations>
        </note>"#,
    )
    .unwrap();
    let tie = tie_of(&note).unwrap();
    assert_eq!(tie.tie_type(), TieType::Continue);
    assert_eq!(tie.style(), TieStyle::Dashed);
    assert_eq!(tie.placement(), Some(Placement::Below));
}

fn slur_stop(voice: &str) -> EngravingSlurMark {
    EngravingSlurMark {
        time: 1.0,
        uid: 3,
        number: Some("1".into()),
        voice: voice.into(),
        pitch: None,
        start: false,
        placement: None,
        line_type: None,
    }
}

#[test]
fn slur_closes_in_the_same_voice_when_a_number_is_reused() {
    let mut start = Building::new(SpannerKind::Slur, Some("1"));
    start.add(1);
    let mut other = Building::new(SpannerKind::Slur, Some("1"));
    other.add(2);
    let mut open = vec![("upper".into(), start), ("lower".into(), other)];
    let mut closed = Vec::new();
    close_engraving_slur(slur_stop("lower"), &mut open, &mut closed);
    assert_eq!(open.len(), 1);
    assert_eq!(open[0].1.uids, [1]);
    assert_eq!(closed.len(), 1);
    assert_eq!(closed[0].uids, [2, 3]);
    assert!(closed[0].complete);
}

#[test]
fn cross_voice_slur_requires_a_unique_start_with_the_same_number() {
    let stop = slur_stop("lower");
    let mut open = vec![("lower".into(), Building::new(SpannerKind::Slur, Some("2")))];
    assert_eq!(matching_engraving_slur(&stop, &open), None);
    open.push(("upper".into(), Building::new(SpannerKind::Slur, Some("1"))));
    assert_eq!(matching_engraving_slur(&stop, &open), Some(1));
    open.push(("middle".into(), Building::new(SpannerKind::Slur, Some("1"))));
    assert_eq!(matching_engraving_slur(&stop, &open), None);
}

#[test]
fn tremolo_and_trill_spanners_map_the_same_attacks_to_their_final_positions() {
    let (measure, spans) = parse_measure_with_spanners(r#"<measure><attributes><divisions>1</divisions></attributes>
        <note><pitch><step>C</step><octave>4</octave></pitch><duration>1</duration>
        <notations><ornaments><tremolo type="start">2</tremolo><wavy-line type="start" placement="below"/></ornaments></notations></note>
        <note><pitch><step>E</step><octave>4</octave></pitch><duration>1</duration>
        <notations><ornaments><tremolo type="stop">2</tremolo><wavy-line type="stop"/></ornaments></notations></note>
    </measure>"#).unwrap();
    assert_eq!(spans.len(), 2);
    for kind in [SpannerKind::TremoloSpanner, SpannerKind::TrillExtension] {
        let span = spans.iter().find(|span| span.kind == kind).unwrap();
        assert!(span.complete);
        if kind == SpannerKind::TremoloSpanner {
            assert_eq!(span.marks, 2);
        }
        let finished = span.finish(&|uid| {
            measure
                .items
                .iter()
                .position(|item| item.uid == Some(uid))
                .map(|i| i + 3)
        });
        assert_eq!(finished.kind(), kind);
        if kind == SpannerKind::TrillExtension {
            assert_eq!(finished.placement(), Some(Placement::Below));
        }
        assert_eq!(finished.spanned(), [Some(3), Some(4)]);
    }
}

#[test]
fn completed_slur_resolves_pitches_and_positions_across_measures() {
    let score = read_part(
        r#"
        <measure number="1"><attributes><divisions>1</divisions></attributes>
        <note><pitch><step>F</step><alter>1</alter><octave>4</octave></pitch><duration>4</duration>
        <notations><slur number="2" type="start" placement="below" line-type="dashed"/></notations></note></measure>
        <measure number="2"><note><pitch><step>G</step><octave>4</octave></pitch><duration>4</duration>
        <notations><slur number="2" type="stop"/></notations></note></measure>"#,
    );
    let [slur] = score.spanners() else {
        panic!("expected a single slur")
    };
    assert_eq!(slur.kind(), SpannerKind::Slur);
    assert_eq!(slur.placement(), Some(Placement::Below));
    assert_eq!(slur.line_type(), Some("dashed"));
    let (start, end) = slur.slur_pitches().unwrap();
    assert_eq!(start.name_with_octave(), "F#4");
    assert_eq!(end.name_with_octave(), "G4");
    let leaves = score.leaves();
    let offsets: Vec<_> = slur
        .spanned()
        .iter()
        .map(|i| leaves[i.unwrap()].0)
        .collect();
    assert_eq!(offsets, [0.0, 4.0]);
}

#[test]
fn arpeggios_join_simultaneous_staves_but_reused_numbers_start_new_spans() {
    let score = read_part(
        r#"<measure number="1"><attributes><divisions>1</divisions><staves>2</staves></attributes>
        <note><pitch><step>E</step><octave>5</octave></pitch><duration>1</duration><staff>1</staff>
          <notations><arpeggiate number="1" direction="up"/></notations></note>
        <note><pitch><step>F</step><octave>5</octave></pitch><duration>1</duration><staff>1</staff>
          <notations><arpeggiate number="1"/></notations></note>
        <backup><duration>2</duration></backup>
        <note><pitch><step>C</step><octave>3</octave></pitch><duration>1</duration><staff>2</staff>
          <notations><arpeggiate number="1" direction="up"/></notations></note>
        <note><pitch><step>D</step><octave>3</octave></pitch><duration>1</duration><staff>2</staff>
          <notations><arpeggiate number="1"/></notations></note>
    </measure>"#,
    );
    let leaves = score.leaves();
    let groups: Vec<Vec<_>> = score
        .spanners()
        .iter()
        .filter(|s| s.kind() == SpannerKind::ArpeggioMark)
        .map(|span| {
            span.spanned()
                .iter()
                .map(|i| match leaves[i.unwrap()].1 {
                    StreamElement::Note(note) => note.pitch().name_with_octave(),
                    _ => panic!("arpeggio must point to a note"),
                })
                .collect()
        })
        .collect();
    assert_eq!(groups, [["E5", "C3"], ["F5", "D3"]]);
}

#[test]
fn slides_and_glissandi_keep_distinct_playback_and_line_types() {
    for (start, stop, slide, line) in [
        (
            r#"<slide type="start"/>"#,
            r#"<slide type="stop"/>"#,
            SlideType::Continuous,
            "solid",
        ),
        (
            r#"<glissando type="start" line-type="Wavy"/>"#,
            r#"<glissando type="stop"/>"#,
            SlideType::Chromatic,
            "wavy",
        ),
    ] {
        let (measure, spans) = parse_measure_with_spanners(&format!(r#"<measure>
            <attributes><divisions>1</divisions></attributes>
            <note><pitch><step>D</step><octave>4</octave></pitch><duration>1</duration><notations>{start}</notations></note>
            <note><pitch><step>A</step><octave>4</octave></pitch><duration>1</duration><notations>{stop}</notations></note>
        </measure>"#)).unwrap();
        let [span] = spans.as_slice() else {
            panic!("expected a single glissando")
        };
        assert!(span.complete);
        assert_eq!(span.slide, slide);
        let finished =
            span.finish(&|uid| measure.items.iter().position(|item| item.uid == Some(uid)));
        assert_eq!(finished.kind(), SpannerKind::Glissando);
        assert_eq!(finished.spanned(), [Some(0), Some(1)]);
        assert_eq!(finished.line_type(), Some(line));
    }
}

#[test]
fn octave_lines_attach_to_attacks_and_invert_the_musicxml_direction() {
    for (direction, size, shift, side) in [
        ("down", 8, 1, Placement::Above),
        ("up", 8, -1, Placement::Below),
        ("down", 15, 2, Placement::Above),
        ("up", 15, -2, Placement::Below),
    ] {
        let (measure,spans) = parse_measure_with_spanners(&format!(r#"<measure>
            <attributes><divisions>1</divisions></attributes>
            <direction><direction-type><octave-shift type="{direction}" size="{size}" number="2"/></direction-type></direction>
            <note><pitch><step>D</step><octave>4</octave></pitch><duration>1</duration></note>
            <note><pitch><step>A</step><octave>4</octave></pitch><duration>1</duration></note>
            <direction><direction-type><octave-shift type="stop" number="2"/></direction-type></direction>
            <note><rest/><duration>2</duration></note></measure>"#)).unwrap();
        let [span] = spans.as_slice() else {
            panic!("expected an octave line")
        };
        assert!(span.complete);
        assert_eq!(span.kind, SpannerKind::Ottava);
        assert_eq!(span.shift.unwrap().octaves(), shift);
        assert_eq!(span.placement, Some(side));
        assert_eq!(
            span.uids,
            [measure.items[0].uid.unwrap(), measure.items[1].uid.unwrap()]
        );
    }
}

#[test]
fn a_slur_stop_can_precede_its_start_in_another_voice_at_the_same_beat() {
    let score = read_part(
        r#"<measure number="1"><attributes><divisions>1</divisions></attributes>
        <note><pitch><step>D</step><octave>4</octave></pitch><duration>1</duration><voice>1</voice>
        <notations><slur type="stop" number="3"/></notations></note>
        <backup><duration>1</duration></backup>
        <note><grace/><pitch><step>G</step><octave>3</octave></pitch><voice>2</voice>
        <notations><slur type="start" number="3"/></notations></note>
        <note><pitch><step>A</step><octave>3</octave></pitch><duration>1</duration><voice>2</voice></note></measure>"#,
    );
    let [slur] = score.spanners() else {
        panic!("expected a cross-voice slur")
    };
    let (start, end) = slur.slur_pitches().unwrap();
    assert_eq!(start.name_with_octave(), "G3");
    assert_eq!(end.name_with_octave(), "D4");
    let leaves = score.leaves();
    let (offset, StreamElement::Note(grace)) = leaves[slur.spanned()[0].unwrap()] else {
        panic!("expected a grace note");
    };
    assert_eq!(offset, 0.0);
    let duration = grace.duration().unwrap();
    assert!(duration.grace().unwrap().slash());
    assert_eq!(duration.quarter_length(), 0.0);
    assert_eq!(duration.components(), [(DurationType::Eighth, 0)]);
}

#[test]
fn tied_line_style_survives_an_unknown_placement() {
    let xml = Xml::parse(
        r#"<note><tie type="start"/>
        <notations><tied line-type="hidden" placement="sideways"/></notations></note>"#,
    )
    .unwrap();
    let tie = tie_of(&xml).unwrap();
    assert_eq!(tie.style(), TieStyle::Hidden);
    assert_eq!(tie.placement(), None);
}

#[test]
fn unknown_tie_line_type_keeps_the_default_style() {
    let xml = Xml::parse(
        r#"<note><tie type="stop"/>
        <notations><tied line-type="other"/></notations></note>"#,
    )
    .unwrap();
    let tie = tie_of(&xml).unwrap();
    assert_eq!(tie.tie_type(), TieType::Stop);
    assert_eq!(tie.style(), TieStyle::Normal);
}
