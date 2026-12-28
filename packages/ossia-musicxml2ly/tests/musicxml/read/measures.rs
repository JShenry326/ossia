use super::*;

#[test]
fn backup_and_forward_place_a_hidden_rest_in_the_second_voice() {
    let measure = parse_measure(
        r#"<measure>
            <attributes><divisions>4</divisions></attributes>
            <note><rest/><duration>8</duration><voice>1</voice></note>
            <backup><duration>8</duration></backup>
            <forward><duration>2</duration><voice>2</voice></forward>
            <note><pitch><step>D</step><octave>4</octave></pitch>
                <duration>4</duration><voice>2</voice></note>
        </measure>"#,
    )
    .unwrap();
    assert_eq!(measure.voices.len(), 2);
    assert_eq!(measure.highest_time(), 2.0);
    let lower = measure.voices.iter().find(|voice| voice.id == "2").unwrap();
    let [gap, note] = lower.items.as_slice() else {
        panic!("expected a gap and a note");
    };
    assert!(matches!(&gap.element, StreamElement::Rest(rest) if rest.hidden()));
    assert_eq!(gap.offset, 0.0);
    assert_eq!(gap.element.quarter_length(), 0.5);
    assert_eq!(note.offset, 0.5);
    assert_eq!(note.element.quarter_length(), 1.0);
}

#[test]
fn a_chord_advances_the_cursor_once_and_a_grace_note_takes_no_time() {
    let measure = parse_measure(
        r#"<measure>
            <attributes><divisions>2</divisions></attributes>
            <note><pitch><step>C</step><octave>4</octave></pitch><duration>2</duration></note>
            <note><chord/><pitch><step>E</step><octave>4</octave></pitch><duration>2</duration></note>
            <note><grace slash="no"/><pitch><step>D</step><octave>4</octave></pitch><type>16th</type></note>
            <note><pitch><step>C</step><octave>4</octave></pitch><duration>1</duration></note>
        </measure>"#,
    )
    .unwrap();
    let [chord, grace, main] = measure.items.as_slice() else {
        panic!("expected a chord, grace note and main note");
    };
    assert!(matches!(&chord.element, StreamElement::Chord(c) if c.notes().len() == 2));
    assert_eq!((chord.offset, grace.offset, main.offset), (0.0, 1.0, 1.0));
    let duration = grace.element.duration().unwrap();
    assert!(!duration.grace().unwrap().slash());
    assert_eq!(duration.type_and_dots(), Some((DurationType::Sixteenth, 0)));
    assert_eq!(measure.highest_time(), 1.5);
}

#[test]
fn mismatched_ticks_control_onset_without_rewriting_the_note_value() {
    let measure = parse_measure(
        r#"<measure>
            <attributes><divisions>8</divisions></attributes>
            <note><pitch><step>F</step><octave>4</octave></pitch>
                <duration>7</duration><type>quarter</type></note>
            <note><rest/><duration>1</duration></note>
        </measure>"#,
    )
    .unwrap();
    let duration = measure.items[0].element.duration().unwrap();
    assert_eq!(duration.type_and_dots(), Some((DurationType::Quarter, 0)));
    assert_eq!(measure.items[1].offset, 0.875);
    assert_eq!(measure.highest_time(), 1.0);
}

#[test]
fn invalid_note_duration_is_reported_instead_of_becoming_a_zero_length_event() {
    let error = parse_measure("<measure><note><rest/><duration>abc</duration></note></measure>")
        .unwrap_err();
    assert!(matches!(error, Error::MusicXml(_)));
    assert!(error.to_string().contains("<duration>"));
}

const COMMON_TIME: FitAsked = FitAsked {
    highest: 4.0,
    bar_length: 4.0,
    has_notes: true,
    at_start: false,
    last_was_short: false,
};

#[test]
fn opening_pickup_pads_the_left_without_delaying_the_next_bar() {
    let fit = measure_fit(&FitAsked {
        highest: 1.0,
        at_start: true,
        ..COMMON_TIME
    });
    assert_eq!(
        fit,
        MeasureFit {
            shift: 1.0,
            padding_left: Some(3.0),
            ..Default::default()
        }
    );
}

#[test]
fn consecutive_short_measures_pad_opposite_sides() {
    let first = measure_fit(&FitAsked {
        highest: 3.0,
        ..COMMON_TIME
    });
    assert_eq!(first.padding_right, Some(1.0));
    assert_eq!(first.padding_left, None);
    let next = measure_fit(&FitAsked {
        highest: 1.0,
        last_was_short: first.last_was_short,
        ..COMMON_TIME
    });
    assert_eq!(next.padding_left, Some(3.0));
    assert_eq!(next.padding_right, None);
    assert!(!next.last_was_short);
    assert_eq!(first.shift + next.shift, 4.0);
}

#[test]
fn empty_measure_fills_a_bar_and_clears_the_short_measure_flag() {
    let fit = measure_fit(&FitAsked {
        highest: 0.0,
        has_notes: false,
        last_was_short: true,
        ..COMMON_TIME
    });
    assert_eq!(
        fit,
        MeasureFit {
            shift: 4.0,
            fill_with_rest: true,
            ..Default::default()
        }
    );
}

#[test]
fn overfull_measures_keep_rhythmic_offsets_but_discard_small_irregular_excess() {
    for excess in [1.0 / 16.0, 1.0 / 12.0, 0.51] {
        let highest = 4.0 + excess;
        let fit = measure_fit(&FitAsked {
            highest,
            ..COMMON_TIME
        });
        assert_eq!(fit.shift, highest);
        assert!(!fit.overfull_ignored);
    }
    let fit = measure_fit(&FitAsked {
        highest: 4.01,
        ..COMMON_TIME
    });
    assert_eq!(fit.shift, 4.0);
    assert!(fit.overfull_ignored);
}

#[test]
fn additive_meter_keeps_the_primary_groups_before_an_interchangeable_meter() {
    let xml = Xml::parse(
        "<time><beats>2</beats><beat-type>4</beat-type><beats>3</beats><beat-type>8</beat-type>
        <interchangeable><beats>7</beats><beat-type>8</beat-type></interchangeable></time>",
    )
    .unwrap();
    let meter = time_signature(&xml).unwrap().unwrap();
    assert_eq!(meter.ratio_string(), "2/4+3/8");
    assert_eq!(meter.bar_quarter_length(), 3.5);
    let (relation, alternate) = meter.alternate.unwrap();
    assert_eq!(relation, crate::meter::TimeRelation::Parentheses);
    assert_eq!(alternate.ratio_string(), "7/8");
}

#[test]
fn printed_tuplet_boundaries_do_not_apply_the_ratio_twice() {
    let mut xml = String::from("<measure><attributes><divisions>3</divisions></attributes>");
    for mark in [
        r#"<tuplet type="start" bracket="yes" placement="above"/>"#,
        "",
        r#"<tuplet type="stop"/>"#,
    ] {
        xml.push_str(&format!(
            "<note><pitch><step>A</step><octave>4</octave></pitch>
            <duration>1</duration><type>eighth</type><time-modification>
            <actual-notes>3</actual-notes><normal-notes>2</normal-notes>
            </time-modification><notations>{mark}</notations></note>"
        ));
    }
    xml.push_str("</measure>");
    let measure = parse_measure(&xml).unwrap();
    assert_eq!(measure.highest_time(), 1.0);
    assert_eq!(measure.items.len(), 3);
    let expected = [Some(TupletType::Start), None, Some(TupletType::Stop)];
    for (item, boundary) in measure.items.iter().zip(expected) {
        let duration = item.element.duration().unwrap();
        let tuplets = duration.tuplets();
        assert_eq!(tuplets.len(), 1);
        let tuplet = tuplets[0];
        assert_eq!(tuplet.tuplet_type(), boundary);
        assert_eq!((tuplet.tuplet_actual().0, tuplet.tuplet_normal().0), (3, 2));
        assert_eq!(tuplet.placement(), Some(Placement::Above));
        assert_eq!(tuplet.bracket(), TupletBracket::Bracket);
        assert_eq!(duration.quarter_length(), 1.0 / 3.0);
    }
}

#[test]
fn a_mid_measure_clef_change_keeps_the_staff_and_beat() {
    let measure = parse_measure(r#"<measure>
        <attributes><divisions>2</divisions><staves>2</staves></attributes>
        <note><rest/><duration>3</duration><staff>2</staff></note>
        <attributes><clef number="2"><sign>G</sign><clef-octave-change>-1</clef-octave-change></clef></attributes>
    </measure>"#).unwrap();
    let item = measure.items.last().unwrap();
    let StreamElement::Clef(clef) = &item.element else {
        panic!("expected a clef");
    };
    assert_eq!((item.staff, item.offset), (2, 1.5));
    assert_eq!(clef.kind(), crate::clef::ClefKind::Treble8vbClef);
}

#[test]
fn repeat_counts_belong_only_to_backward_barlines() {
    let bar = |direction: &str| {
        let xml = Xml::parse(&format!(
            r#"<barline><repeat direction="{direction}" times="3"/></barline>"#
        ))
        .unwrap();
        barline_of(&xml)
    };
    let start = bar("forward").unwrap();
    assert_eq!(start.repeat_direction(), Some(RepeatDirection::Start));
    assert_eq!(start.repeat_times(), None);
    let end = bar("backward").unwrap();
    assert_eq!(end.repeat_direction(), Some(RepeatDirection::End));
    assert_eq!(end.repeat_times(), Some(3));
    assert!(bar("unknown").is_err());
}

#[test]
fn barlines_keep_mid_measure_marks_separate_from_the_final_bar() {
    let measure = parse_measure(
        r#"<measure>
        <attributes><divisions>1</divisions></attributes>
        <barline location="left"><segno/><repeat direction="forward"/></barline>
        <note><rest/><duration>1</duration></note>
        <barline location="middle"><bar-style>light-light</bar-style></barline>
        <note><rest/><duration>1</duration></note>
        <barline><bar-style>light-heavy</bar-style><coda/></barline>
    </measure>"#,
    )
    .unwrap();
    assert_eq!(
        measure.left.unwrap().repeat_direction(),
        Some(RepeatDirection::Start)
    );
    assert_eq!(measure.right.unwrap().bar_type(), BarlineType::Final);
    let [start, _, middle, _, end] = measure.items.as_slice() else {
        panic!("expected three marks and two rests")
    };
    assert_eq!((start.offset, middle.offset, end.offset), (0.0, 1.0, 2.0));
    assert!(
        matches!(&start.element, StreamElement::RepeatExpression(mark) if mark.kind() == RepeatExpressionKind::Segno)
    );
    assert!(
        matches!(&middle.element, StreamElement::Barline(bar) if bar.bar_type() == BarlineType::Double)
    );
    assert!(
        matches!(&end.element, StreamElement::RepeatExpression(mark) if mark.kind() == RepeatExpressionKind::Coda)
    );
}

#[test]
fn ending_ranges_span_measures_and_printed_numbers_override_attributes() {
    let score = from_musicxml_for_lilypond(r#"<score-partwise>
        <part-list><score-part id="P1"><part-name>Voice</part-name></score-part></part-list>
        <part id="P1">
        <measure number="1"><attributes><divisions>1</divisions></attributes>
            <barline location="left"><ending type="start" number="1-3"/></barline>
            <note><rest/><duration>4</duration></note></measure>
        <measure number="2"><note><rest/><duration>4</duration></note>
            <barline><ending type="stop" number="1-3"/><repeat direction="backward"/></barline></measure>
        <measure number="3"><barline location="left"><ending type="start" number="1">4.</ending></barline>
            <note><rest/><duration>4</duration></note>
            <barline><ending type="discontinue" number="4"/></barline></measure>
        </part></score-partwise>"#).unwrap();
    let measures = score.parts()[0].measures();
    assert_eq!(measures.len(), 3);
    for (measure, (numbers, starts, stops)) in measures.iter().zip([
        (&[1, 2, 3][..], true, false),
        (&[1, 2, 3][..], false, true),
        (&[4][..], true, true),
    ]) {
        let ending = measure.ending().unwrap();
        assert_eq!(ending.numbers(), numbers);
        assert_eq!((ending.starts(), ending.stops()), (starts, stops));
    }
}

#[test]
fn multi_measure_rest_spans_only_the_requested_bars_in_three_four() {
    let score = read_part(
        r#"
        <measure number="1"><attributes><divisions>1</divisions>
        <time><beats>3</beats><beat-type>4</beat-type></time>
        <measure-style><multiple-rest use-symbols="yes">2</multiple-rest></measure-style></attributes>
        <note><rest measure="yes"/><duration>4</duration><type>whole</type></note></measure>
        <measure number="2"><note><rest measure="yes"/><duration>3</duration></note></measure>
        <measure number="3"/>"#,
    );
    let leaves = score.leaves();
    let rests: Vec<_> = leaves
        .iter()
        .enumerate()
        .filter_map(|(i, (at, el))| match el {
            StreamElement::Rest(rest) => Some((Some(i), *at, rest.duration().quarter_length())),
            _ => None,
        })
        .collect();
    assert_eq!(
        rests.iter().map(|r| (r.1, r.2)).collect::<Vec<_>>(),
        [(0.0, 3.0), (3.0, 3.0), (6.0, 3.0)]
    );
    let span = score
        .spanners()
        .iter()
        .find(|s| s.kind() == SpannerKind::MultiMeasureRest)
        .unwrap();
    assert_eq!(span.spanned(), [rests[0].0, rests[1].0]);
}

#[test]
fn free_meter_advances_by_the_music_before_a_return_to_cut_time() {
    let score = read_part(
        r#"<measure number="1"><attributes><divisions>2</divisions>
        <time><senza-misura>libero</senza-misura></time></attributes>
        <note><pitch><step>D</step><octave>4</octave></pitch><duration>3</duration></note></measure>
        <measure number="2"><attributes><key><fifths>-2</fifths></key>
        <time symbol="cut" color="black"><beats>2</beats><beat-type>2</beat-type></time></attributes>
        <note><rest/><duration>8</duration></note></measure>"#,
    );
    let meters: Vec<_> = score
        .leaves()
        .into_iter()
        .filter_map(|(at, el)| match el {
            StreamElement::TimeSignature(m) => Some((at, m.symbol())),
            _ => None,
        })
        .collect();
    assert_eq!(meters, [(0.0, Some("senza:libero")), (1.5, Some("cut"))]);
    assert!(score
        .leaves()
        .iter()
        .any(|(at, el)| *at == 1.5
            && matches!(el, StreamElement::KeySignature(k) if k.sharps() == -2)));
}

#[test]
fn irregular_x_numbers_extend_the_previous_measure_number() {
    let xml = Xml::parse(r#"<measure number="X3" implicit="yes"/>"#).unwrap();
    let mut importer = Importer::default();
    let part_xml = Xml::default();
    let mut part = PartParser::new(&mut importer, &part_xml, &part_xml, "P1");
    part.last_measure_number = 12;
    part.last_number_suffix = Some("a".into());
    let mut parser = MeasureParser::new(&mut part, &xml);
    parser.measure_attributes();
    assert!(parser.measure.hidden);
    assert_eq!(parser.measure.number, 12);
    assert_eq!(parser.measure.suffix.as_deref(), Some("aX3"));
}

#[test]
fn very_fine_offsets_round_to_the_nearest_representable_fraction() {
    assert_eq!(op_frac(1.0 / 65536.0), 1.0 / 65535.0);
    assert_eq!(op_frac(-1.0 / 65536.0), -1.0 / 65535.0);
    assert_eq!(op_frac(1.0 / 150000.0), 0.0);
}

#[test]
fn a_full_measure_rest_in_another_voice_follows_the_meter() {
    let score = read_part(
        r#"<measure number="1"><attributes><divisions>1</divisions>
        <time><beats>3</beats><beat-type>4</beat-type></time></attributes>
        <note><pitch><step>G</step><octave>4</octave></pitch><duration>3</duration><voice>1</voice></note>
        <backup><duration>3</duration></backup>
        <note><rest measure="yes"/><duration>4</duration><voice>2</voice><type>whole</type></note>
    </measure>"#,
    );
    let lengths: Vec<_> = score
        .leaves()
        .iter()
        .filter_map(|(_, el)| el.duration().map(Duration::quarter_length))
        .collect();
    assert_eq!(lengths, [3.0, 3.0]);
}

#[test]
fn only_finale_loses_the_trailing_forward_in_the_last_measure() {
    for (software, expected) in [("Finale 27", 1), ("MuseScore", 2)] {
        let score = from_musicxml_for_lilypond(&format!(r#"<score-partwise>
            <identification><encoding><software>{software}</software></encoding></identification>
            <part-list><score-part id="P1"><part-name>Music</part-name></score-part></part-list>
            <part id="P1"><measure number="1"><attributes><divisions>1</divisions></attributes>
            <note><rest/><duration>1</duration></note><forward><duration>1</duration></forward></measure>
            <measure number="2"><note><rest/><duration>1</duration></note>
            <forward><duration>1</duration></forward></measure></part></score-partwise>"#)).unwrap();
        assert_eq!(
            score
                .leaves()
                .iter()
                .filter(|(_, element)| matches!(element, StreamElement::Rest(r) if r.hidden()))
                .count(),
            expected,
            "{software}"
        );
    }
}

#[test]
fn anonymous_forward_after_backup_only_moves_the_cursor() {
    let measure = parse_measure(
        r#"<measure>
            <attributes><divisions>2</divisions></attributes>
            <note><rest/><duration>6</duration><voice>A</voice></note>
            <backup><duration>6</duration></backup>
            <forward><duration>1</duration></forward>
            <forward><duration>2</duration></forward>
            <note><rest/><duration>2</duration><voice>B</voice></note>
            <forward><duration>3</duration></forward>
        </measure>"#,
    )
    .unwrap();
    assert_eq!(measure.voices[0].items.len(), 1);
    assert_eq!(measure.voices[1].items[0].offset, 1.5);
    assert_eq!(measure.highest_time(), 4.0);
}
