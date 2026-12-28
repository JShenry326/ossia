use super::*;

#[test]
fn printed_metronome_and_sound_tempo_create_one_dotted_mark() {
    let measure = parse_measure(
        r#"<measure><direction placement="above">
        <direction-type><metronome parentheses="yes">
            <beat-unit>quarter</beat-unit><beat-unit-dot/><per-minute>80</per-minute>
        </metronome></direction-type><sound tempo="120"/>
    </direction></measure>"#,
    )
    .unwrap();
    let [
        Item {
            element: StreamElement::MetronomeMark(mark),
            ..
        },
    ] = measure.items.as_slice()
    else {
        panic!("expected exactly one tempo mark");
    };
    assert_eq!(mark.number(), Some(80.0));
    assert_eq!(mark.referent().quarter_length(), 1.5);
    assert_eq!(mark.placement(), Some(Placement::Above));
    assert!(mark.parentheses());
}

#[test]
fn sound_only_tempo_is_unprinted_and_zero_tempo_is_ignored() {
    let measure =
        parse_measure(r#"<measure><sound tempo="0"/><sound tempo="72"/></measure>"#).unwrap();
    let [
        Item {
            element: StreamElement::MetronomeMark(mark),
            ..
        },
    ] = measure.items.as_slice()
    else {
        panic!("expected a single sounding tempo");
    };
    assert_eq!(mark.number(), None);
    assert_eq!(mark.number_sounding(), Some(72.0));
}

#[test]
fn metronome_reads_two_units_as_a_modulation_and_rejects_a_leading_dot() {
    let xml = Xml::parse(
        "<metronome><beat-unit>quarter</beat-unit><beat-unit>eighth</beat-unit>
        <beat-unit-dot/></metronome>",
    )
    .unwrap();
    let StreamElement::MetricModulation(change) = metronome(&xml, None).unwrap() else {
        panic!("expected a metric modulation");
    };
    assert_eq!(change.units().0.quarter_length(), 1.0);
    assert_eq!(change.units().1.quarter_length(), 0.75);
    let invalid = Xml::parse("<metronome><beat-unit-dot/></metronome>").unwrap();
    assert!(matches!(metronome(&invalid, None), Err(Error::MusicXml(_))));
}

#[test]
fn dynamic_offsets_are_relative_to_the_cursor_and_do_not_advance_it() {
    let measure = parse_measure(
        r#"<measure><attributes><divisions>4</divisions></attributes>
        <note><rest/><duration>4</duration></note>
        <direction placement="below"><direction-type><dynamics><sfz/></dynamics></direction-type>
            <offset>-2</offset><staff>2</staff></direction>
        <note><rest/><duration>4</duration></note>
    </measure>"#,
    )
    .unwrap();
    let item = &measure.items[1];
    let StreamElement::Dynamic(mark) = &item.element else {
        panic!("expected a dynamic");
    };
    assert_eq!((item.offset, item.staff), (0.5, 2));
    assert_eq!(mark.value(), "sfz");
    assert_eq!(mark.placement(), Some(Placement::Below));
    assert_eq!(measure.items[2].offset, 1.0);
}

#[test]
fn navigation_words_are_distinct_from_playing_instructions() {
    let measure = parse_measure(
        r#"<measure><direction placement="above"><direction-type>
        <words>D.S. al Fine</words><words>dolce</words>
    </direction-type></direction></measure>"#,
    )
    .unwrap();
    let StreamElement::RepeatExpression(jump) = &measure.items[0].element else {
        panic!("expected a jump");
    };
    assert_eq!(jump.kind(), RepeatExpressionKind::DalSegnoAlFine);
    assert_eq!(jump.text(), "D.S. al Fine");
    let StreamElement::TextExpression(words) = &measure.items[1].element else {
        panic!("expected text");
    };
    assert_eq!(words.content(), "dolce");
    assert_eq!(words.placement(), Some(Placement::Above));
}

#[test]
fn pedal_change_is_a_bounce_inside_the_same_sustain_span() {
    let (measure, spans) = parse_measure_with_spanners(
        r#"<measure>
        <attributes><divisions>1</divisions></attributes>
        <direction><direction-type><pedal type="start" line="yes"/></direction-type></direction>
        <note><pitch><step>C</step><octave>4</octave></pitch><duration>1</duration></note>
        <direction><direction-type><pedal type="change"/></direction-type></direction>
        <note><pitch><step>D</step><octave>4</octave></pitch><duration>1</duration></note>
        <direction><direction-type><pedal type="stop"/></direction-type></direction>
    </measure>"#,
    )
    .unwrap();
    let [start, first, change, last, stop] = measure.items.as_slice() else {
        panic!("expected two notes and three pedal events");
    };
    assert!(matches!(
        start.element,
        StreamElement::PedalBoundary(PedalBoundary::Start)
    ));
    assert!(
        matches!(&change.element, StreamElement::PedalObject(p) if p.kind()==PedalObjectKind::Bounce)
    );
    assert!(matches!(
        stop.element,
        StreamElement::PedalBoundary(PedalBoundary::Stop)
    ));
    assert_eq!((start.offset, change.offset, stop.offset), (0.0, 1.0, 2.0));
    let [span] = spans.as_slice() else {
        panic!("expected a single pedal span");
    };
    assert!(span.complete);
    assert_eq!(
        span.finish(&Some).pedal().unwrap().form,
        Some(PedalForm::Line)
    );
    assert_eq!(
        span.uids,
        [first.uid.unwrap(), change.uid.unwrap(), last.uid.unwrap()]
    );
}

#[test]
fn crescendo_connects_the_next_attack_to_the_last_note_before_stop() {
    let (measure, spans) = parse_measure_with_spanners(
        r#"<measure>
        <attributes><divisions>1</divisions></attributes>
        <direction><direction-type><wedge type="crescendo" number="2" placement="above"/></direction-type></direction>
        <note><pitch><step>C</step><octave>4</octave></pitch><duration>1</duration></note>
        <note><pitch><step>D</step><octave>4</octave></pitch><duration>1</duration></note>
        <direction><direction-type><wedge type="stop" number="2"/></direction-type></direction>
        <note><rest/><duration>1</duration></note>
    </measure>"#,
    )
    .unwrap();
    let [span] = spans.as_slice() else {
        panic!("expected one wedge");
    };
    let wedge = span.finish(&|uid| measure.items.iter().position(|item| item.uid == Some(uid)));
    assert_eq!(wedge.kind(), SpannerKind::Crescendo);
    assert_eq!(wedge.hairpin().unwrap().spread, 15.0);
    assert_eq!(wedge.placement(), Some(Placement::Above));
    assert_eq!(wedge.spanned(), &[Some(0), Some(1)]);
    assert!(span.complete);
    assert_eq!(
        span.uids,
        [measure.items[0].uid.unwrap(), measure.items[1].uid.unwrap()]
    );
}

#[test]
fn bracket_and_dashes_close_by_number_when_their_spans_overlap() {
    let (measure, spans) = parse_measure_with_spanners(r#"<measure>
        <attributes><divisions>1</divisions></attributes>
        <direction><direction-type><bracket number="1" type="start" line-type="dotted" line-end="up" end-length="4"/></direction-type></direction>
        <note><pitch><step>C</step><octave>4</octave></pitch><duration>1</duration></note>
        <direction><direction-type><dashes number="2" type="start"/></direction-type></direction>
        <note><pitch><step>D</step><octave>4</octave></pitch><duration>1</duration></note>
        <direction><direction-type><bracket number="1" type="stop" line-end="arrow" end-length="6"/></direction-type></direction>
        <note><pitch><step>E</step><octave>4</octave></pitch><duration>1</duration></note>
        <direction><direction-type><dashes number="2" type="stop"/></direction-type></direction>
    </measure>"#).unwrap();
    let [bracket, dashes] = spans.as_slice() else {
        panic!("expected bracket and dashes")
    };
    let ids: Vec<_> = measure.items.iter().map(|item| item.uid.unwrap()).collect();
    assert!(bracket.complete && dashes.complete);
    assert_eq!(bracket.uids, ids[..2]);
    assert_eq!(dashes.uids, ids[1..]);
    assert_eq!(
        (bracket.ends.start, bracket.ends.end),
        (LineEnd::Up, LineEnd::Arrow)
    );
    assert_eq!(
        (bracket.ends.start_height, bracket.ends.end_height),
        (Some(4.0), Some(6.0))
    );
    assert_eq!(bracket.finish(&Some).line_type(), Some("dotted"));
    assert_eq!(dashes.finish(&Some).line_type(), Some("dashed"));
    assert_eq!(
        (dashes.ends.start, dashes.ends.end),
        (LineEnd::None, LineEnd::None)
    );
}

#[test]
fn rehearsal_and_navigation_directions_keep_their_staff_and_offset() {
    let measure = parse_measure(r#"<measure><attributes><divisions>2</divisions></attributes>
        <direction placement="above"><direction-type><rehearsal enclosure="Square"> B </rehearsal></direction-type>
        <direction-type><segno/></direction-type><offset>1</offset><staff>2</staff></direction>
        <direction><direction-type><coda/></direction-type><offset>3</offset></direction>
    </measure>"#).unwrap();
    let [mark, segno, coda] = measure.items.as_slice() else {
        panic!("expected three directions")
    };
    assert_eq!((mark.offset, segno.offset, coda.offset), (0.5, 0.5, 1.5));
    assert_eq!((mark.staff, segno.staff), (2, 2));
    let StreamElement::RehearsalMark(mark) = &mark.element else {
        panic!("expected rehearsal mark")
    };
    assert_eq!(mark, &RehearsalMark::new("B"));
    assert_eq!(mark.enclosure(), Some("square"));
    assert_eq!(mark.placement(), Some(Placement::Above));
    assert!(
        matches!(&segno.element, StreamElement::RepeatExpression(m) if m.kind()==RepeatExpressionKind::Segno)
    );
    assert!(
        matches!(&coda.element, StreamElement::RepeatExpression(m) if m.kind()==RepeatExpressionKind::Coda)
    );
}

#[test]
fn symbol_only_pedal_is_distinct_from_a_pedal_line() {
    let (_, spans) = parse_measure_with_spanners(r#"<measure><attributes><divisions>1</divisions></attributes>
        <direction><direction-type><pedal type="start" sign="yes" abbreviated="yes"/></direction-type></direction>
        <note><rest/><duration>1</duration></note>
        <direction><direction-type><pedal type="stop"/></direction-type></direction>
    </measure>"#).unwrap();
    let pedal = spans[0].finish(&Some).pedal().unwrap();
    assert_eq!(pedal.pedal_type, Some(PedalType::Sustain));
    assert_eq!(pedal.form, Some(PedalForm::Symbol));
    assert!(pedal.abbreviated);
}

#[test]
fn unsupported_measure_and_direction_marks_do_not_move_the_cursor() {
    let measure = parse_measure(r#"<measure><attributes><divisions>1</divisions><instruments>1</instruments>
        <measure-style><slash type="start"/></measure-style></attributes>
        <note><rest/><duration>1</duration></note><bookmark id="entry"/>
        <direction><direction-type><other-direction>listen</other-direction></direction-type></direction>
        <note><pitch><step>G</step><octave>4</octave></pitch><duration>1</duration></note>
    </measure>"#).unwrap();
    let [rest, note] = measure.items.as_slice() else {
        panic!("expected a rest and a note")
    };
    assert_eq!(
        (rest.offset, note.offset, measure.highest_time()),
        (0.0, 1.0, 2.0)
    );
}

#[test]
fn resuming_a_symbol_at_its_start_adds_a_line_but_a_later_gap_has_two_events() {
    let (measure, spans) = parse_measure_with_spanners(
        r#"<measure>
        <attributes><divisions>1</divisions></attributes>
        <direction><direction-type><pedal type="start" sign="yes"/></direction-type></direction>
        <direction><direction-type><pedal type="resume"/></direction-type></direction>
        <note><rest/><duration>1</duration></note>
        <direction><direction-type><pedal type="discontinue"/></direction-type></direction>
        <note><rest/><duration>2</duration></note>
        <direction><direction-type><pedal type="resume"/></direction-type></direction>
        <note><rest/><duration>1</duration></note>
        <direction><direction-type><pedal type="stop"/></direction-type></direction>
    </measure>"#,
    )
    .unwrap();
    let [span] = spans.as_slice() else {
        panic!("expected one pedal span")
    };
    assert!(span.complete);
    assert_eq!(span.pedal.form, Some(PedalForm::SymbolLine));
    let gaps: Vec<_> = measure
        .items
        .iter()
        .filter_map(|item| match &item.element {
            StreamElement::PedalObject(event) => Some((item.offset, event.kind())),
            _ => None,
        })
        .collect();
    assert_eq!(
        gaps,
        [
            (1.0, PedalObjectKind::GapStart),
            (3.0, PedalObjectKind::GapEnd)
        ]
    );
}

#[test]
fn sostenuto_does_not_emit_sustain_playback_boundaries() {
    let (measure, spans) = parse_measure_with_spanners(
        r#"<measure>
        <direction><direction-type><pedal type="sostenuto" line="yes"/></direction-type></direction>
        <note><pitch><step>C</step><octave>4</octave></pitch><duration>1</duration></note>
        <direction><direction-type><pedal type="stop"/></direction-type></direction>
    </measure>"#,
    )
    .unwrap();
    assert_eq!(spans[0].pedal.pedal_type, Some(PedalType::Sostenuto));
    assert!(spans[0].complete);
    assert!(
        !measure
            .items
            .iter()
            .any(|item| matches!(item.element, StreamElement::PedalBoundary(_)))
    );
}

#[test]
fn unsupported_direction_types_do_not_create_spans_or_drop_the_next_note() {
    let (measure, spans) = parse_measure_with_spanners(
        r#"<measure>
        <direction><direction-type><wedge type="invalid"/></direction-type></direction>
        <direction><direction-type><bracket type="invalid"/></direction-type></direction>
        <direction><direction-type><octave-shift type="invalid"/></direction-type></direction>
        <direction><direction-type><pedal type="invalid"/></direction-type></direction>
        <note><pitch><step>D</step><octave>4</octave></pitch><duration>1</duration></note>
    </measure>"#,
    )
    .unwrap();
    assert!(spans.is_empty());
    assert_eq!(measure.items.len(), 1);
    assert!(
        matches!(&measure.items[0].element, StreamElement::Note(n) if n.pitch().name_with_octave()=="D4")
    );
}

#[test]
fn metronome_uses_the_first_numeric_count_and_defaults_to_quarters() {
    let xml = Xml::parse(
        "<metronome><per-minute>slow</per-minute>
        <per-minute>87.25</per-minute><per-minute>100</per-minute></metronome>",
    )
    .unwrap();
    let StreamElement::MetronomeMark(mark) = metronome(&xml, Some(Placement::Above)).unwrap()
    else {
        panic!("expected a tempo mark");
    };
    assert_eq!(mark.number(), Some(87.25));
    assert_eq!(mark.referent().quarter_length(), 1.0);
    assert_eq!(mark.placement(), Some(Placement::Above));
}

#[test]
fn same_beat_directions_and_harmony_sort_before_the_slurred_attack() {
    let score = read_part(
        r#"<measure number="1">
        <attributes><divisions>1</divisions></attributes>
        <harmony><root><root-step>C</root-step></root><kind>major</kind></harmony>
        <direction><direction-type><metronome><beat-unit>quarter</beat-unit>
            <per-minute>90</per-minute></metronome></direction-type></direction>
        <barline location="middle"><bar-style>light-light</bar-style></barline>
        <direction><direction-type><rehearsal>A</rehearsal></direction-type></direction>
        <note><pitch><step>C</step><octave>4</octave></pitch><duration>1</duration>
            <notations><slur type="start"/></notations></note>
        <note><pitch><step>D</step><octave>4</octave></pitch><duration>1</duration>
            <notations><slur type="stop"/></notations></note>
    </measure>"#,
    );
    let part = score.parts()[0];
    let measure = part.measures()[0];
    let leaves = measure.leaves();
    assert!(matches!(
        leaves.as_slice(),
        [
            (0.0, StreamElement::RehearsalMark(_)),
            (0.0, StreamElement::Barline(_)),
            (0.0, StreamElement::MetronomeMark(_)),
            (0.0, StreamElement::ChordSymbol(_)),
            (0.0, StreamElement::Note(_)),
            (1.0, StreamElement::Note(_)),
        ]
    ));
    let score_leaves = score.leaves();
    let slur = score
        .spanners()
        .iter()
        .find(|span| span.kind() == SpannerKind::Slur)
        .unwrap();
    let pitches: Vec<_> = slur
        .spanned()
        .iter()
        .map(|index| {
            let StreamElement::Note(note) = score_leaves[index.unwrap()].1 else {
                panic!("slur endpoint must be a note")
            };
            note.pitch().name_with_octave()
        })
        .collect();
    assert_eq!(pitches, ["C4", "D4"]);
}
