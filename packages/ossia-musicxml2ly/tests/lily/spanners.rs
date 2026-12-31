use super::*;

#[test]
fn grace_slash_selects_the_command_and_preserves_written_dots() {
    for (slash, expected) in [(true, r"\acciaccatura"), (false, r"\grace")] {
        let mut duration =
            Duration::from_type_with_dots(DurationType::Sixteenth, 1).grace_duration();
        let mut marks = crate::duration::Grace::new();
        marks.set_slash(slash);
        duration.set_grace(Some(marks));
        let element = StreamElement::Note(Note::from_name("D4").unwrap().with_duration(duration));
        let mut converter = Converter::new();
        converter.append_element(&element).unwrap();
        let text = converter.tree.str_of(converter.top);
        assert_eq!(
            text.split_whitespace().collect::<Vec<_>>(),
            [expected, "{", "d'", "16.", "}"]
        );
    }
}

#[test]
fn grace_padding_only_counts_other_grace_notes_at_the_same_onset() {
    let mut stream = Stream::with_kind(StreamKind::Voice);
    for (offset, kind) in [
        (0.0, DurationType::Eighth),
        (0.0, DurationType::Sixteenth),
        (0.0, DurationType::ThirtySecond),
        (1.0, DurationType::Eighth),
    ] {
        let duration = Duration::from_type(kind).grace_duration();
        stream.insert(
            offset,
            Note::from_name("C4").unwrap().with_duration(duration),
        );
    }
    stream.insert(
        0.0,
        Note::from_name("D4")
            .unwrap()
            .with_duration(Duration::quarter()),
    );

    let mut padding = HashMap::new();
    collect_grace_padding(&stream, &mut padding).unwrap();
    assert_eq!(padding.len(), 4);
    let middle = padding.values().find(|p| p.index == 1).unwrap();
    assert_eq!(middle.skips(true).trim(), "s8");
    assert_eq!(middle.skips(false).trim(), "s32");
    assert_eq!(middle.total, 0.875);
    assert_eq!(middle.remaining, 0.375);
}

#[test]
fn partial_chord_ties_attach_to_individual_pitches_before_the_duration() {
    let mut chord = Chord::new(
        "C4 E4 G4"
            .split_whitespace()
            .map(|name| Note::from_name(name).unwrap())
            .collect(),
    );
    chord.set_duration(Duration::from_type(DurationType::Half));
    chord.notes_mut()[0].set_tie(Some(crate::notation::Tie::new(TieType::Stop)));
    chord.notes_mut()[1].set_tie(Some(crate::notation::Tie::new(TieType::Start)));
    let element = StreamElement::Chord(chord);
    let mut converter = Converter::new();
    converter.append_element(&element).unwrap();
    let text = converter.tree.str_of(converter.top);
    assert_eq!(text.split_whitespace().collect::<String>(), "<c'e'~g'>2");
}

#[test]
fn a_cross_staff_grace_slur_keeps_both_endpoints_at_the_same_onset() {
    let mut score = Stream::with_kind(StreamKind::Score);
    for (staff, pitch, duration) in [
        (
            "Upper",
            "D5",
            Duration::from_type(DurationType::Eighth).grace_duration(),
        ),
        ("Lower", "C4", Duration::quarter()),
    ] {
        let mut part = Stream::with_kind(StreamKind::PartStaff);
        part.set_id(Some(staff.into()));
        part.insert(0.0, Note::from_name(pitch).unwrap().with_duration(duration));
        score.insert(0.0, part);
    }
    score.add_spanner(crate::spanner::Spanner::new(
        crate::spanner::SpannerKind::Slur,
        vec![0, 1],
    ));
    let mut converter = Converter::new();
    converter.load_score(&score).unwrap();
    let [slur] = converter.cross_voice_slurs.as_slice() else {
        panic!("expected one cross-staff slur");
    };
    assert_eq!(slur.start_staff, "Upper");
    assert_eq!(slur.end_staff, "Lower");
    assert_eq!(slur.start_pitch.name_with_octave(), "D5");
    assert_eq!(slur.end_pitch.name_with_octave(), "C4");
    assert_eq!((slur.start_time, slur.end_time), (0.0, 0.0));
    assert_eq!(slur.start_grace.as_deref(), Some("8"));
    assert_eq!(slur.end_grace, None);
    assert_eq!(slur.end_duration, 1.0);
}

#[test]
fn slurs_missing_either_endpoint_do_not_emit_unpaired_marks() {
    use crate::spanner::{Spanner, SpannerKind};
    let mut line = Stream::with_kind(StreamKind::Voice);
    line.insert(line.end_offset(), Note::from_name("C4").unwrap());
    for positions in [vec![None, Some(0)], vec![Some(0), None]] {
        line.add_spanner(Spanner::with_unplaced(SpannerKind::Slur, positions));
    }
    let mut converter = Converter::new();
    converter.prepare_spanners(&line).unwrap();
    assert!(converter.marks.is_empty());
    assert!(converter.cross_voice_slurs.is_empty());
}

#[test]
fn pedal_bounce_releases_before_reengaging_only_for_sustain() {
    use crate::spanner::{Pedal, PedalObject, PedalObjectKind, PedalType, Spanner, SpannerKind};
    use crate::stream::PedalBoundary;
    for (pedal_type, expected) in [(PedalType::Sustain, 2), (PedalType::Sostenuto, 1)] {
        let mut measure = Stream::with_kind(StreamKind::Measure);
        measure.insert(0.0, StreamElement::PedalBoundary(PedalBoundary::Start));
        measure.insert(0.0, quarter("D4"));
        measure.insert(1.0, PedalObject::new(PedalObjectKind::Bounce));
        measure.insert(1.0, quarter("G4"));
        measure.insert(2.0, StreamElement::PedalBoundary(PedalBoundary::Stop));
        let mut part = Stream::with_kind(StreamKind::Part);
        part.insert(0.0, measure);
        let mut score = Stream::with_kind(StreamKind::Score);
        score.insert(0.0, part);
        let mut span = Spanner::new(SpannerKind::PedalMark, vec![1, 2, 3]);
        span.set_pedal(Some(Pedal {
            pedal_type: Some(pedal_type),
            ..Default::default()
        }));
        score.add_spanner(span);
        let text = written(&score);
        assert_eq!(text.matches(r"\sustainOn").count(), expected, "{text}");
        assert_eq!(text.matches(r"\sustainOff").count(), expected);
        assert_eq!(
            text.contains(r"<>\sustainOff <>\sustainOn"),
            pedal_type == PedalType::Sustain
        );
    }
}

#[test]
fn same_voice_slur_attaches_to_the_first_piece_of_a_split_note() {
    use crate::spanner::{Spanner, SpannerKind};
    let mut duration = Duration::quarter();
    duration.add_duration_tuple(DurationType::Sixteenth, 0);
    let mut score = Stream::with_kind(StreamKind::Score);
    let mut part = Stream::with_kind(StreamKind::Part);
    part.insert(0.0, Note::from_name("C4").unwrap().with_duration(duration));
    part.insert(1.25, quarter("D4"));
    score.insert(0.0, part);
    score.add_spanner(Spanner::new(SpannerKind::Slur, vec![0, 1]));
    let text = written(&score);
    assert_in_order(&text, &["c' 4", "~", r"\=1(", "c' 16", "d' 4", r"\=1)"]);
    assert_eq!(text.matches(r"\=1(").count(), 1);
}

#[test]
fn a_late_cross_staff_slur_uses_a_silent_voice_for_the_exact_gap() {
    use crate::notation::Placement;
    use crate::spanner::{Spanner, SpannerKind};
    let mut score = Stream::with_kind(StreamKind::Score);
    for (staff, pitch, at) in [("Upper", "E5", 1.0), ("Lower", "G3", 3.0)] {
        let mut part = Stream::with_kind(StreamKind::PartStaff);
        part.set_id(Some(staff.into()));
        part.insert(at, quarter(pitch));
        score.insert(0.0, part);
    }
    let mut slur = Spanner::new(SpannerKind::Slur, vec![0, 1]);
    slur.set_placement(Some(Placement::Below));
    score.add_spanner(slur);
    let text = written(&score);
    assert_in_order(
        &text,
        &[
            r"\context Staff = Upper",
            r#"\remove "Note_performer""#,
            r"\hideNotes",
            r"\slurDown",
            "s1*65536/262144",
            r"e''1*131072/262144\=1 (",
            r"\change Staff = Lower",
            r"g1*65536/262144\=1 )",
        ],
    );
    assert_eq!(text.matches(r"\=1").count(), 2);
}

#[test]
fn two_slurs_can_share_a_middle_attack_after_a_grace_note() {
    use crate::spanner::{Spanner, SpannerKind};
    let mut score = Stream::with_kind(StreamKind::Score);
    let mut part = Stream::with_kind(StreamKind::Part);
    let grace = Duration::from_type(DurationType::Eighth).grace_duration();
    part.insert(0.0, Note::from_name("C4").unwrap().with_duration(grace));
    part.insert(0.0, quarter("D4"));
    part.insert(1.0, quarter("E4"));
    score.insert(0.0, part);
    score.add_spanner(Spanner::new(SpannerKind::Slur, vec![0, 1]));
    score.add_spanner(Spanner::new(SpannerKind::Slur, vec![1, 2]));
    assert_in_order(
        &written(&score),
        &[
            "c' 8", r"\=1(", "}", "d' 4", r"\=1)", r"\=2(", "e' 4", r"\=2)",
        ],
    );
}

#[test]
fn same_beat_grace_slurs_align_the_two_staves_inside_one_silent_grace_group() {
    use crate::notation::Placement;
    use crate::spanner::{Spanner, SpannerKind};

    for (line, command) in [("dotted", r"\slurDotted"), ("dashed", r"\slurDashed")] {
        let mut score = Stream::with_kind(StreamKind::Score);
        for (staff, pitches, kind) in [
            ("Upper", &["B4", "D5"][..], DurationType::Eighth),
            ("Lower", &["G3"][..], DurationType::Sixteenth),
        ] {
            let mut part = Stream::with_kind(StreamKind::PartStaff);
            part.set_id(Some(staff.into()));
            for pitch in pitches {
                let duration = Duration::from_type(kind).grace_duration();
                part.insert(0.0, Note::from_name(pitch).unwrap().with_duration(duration));
            }
            score.insert(0.0, part);
        }
        let mut slur = Spanner::new(SpannerKind::Slur, vec![1, 2]);
        slur.set_placement(Some(Placement::Above));
        slur.set_line_type(Some(line.into()));
        score.add_spanner(slur);
        let text = written(&score);
        assert_in_order(
            &text,
            &[
                r#"\remove "Note_performer""#,
                r"\slurUp",
                command,
                r"\grace { s1*32768/262144 d''1*16384/262144\=1 ( \change Staff = Lower g1*16384/262144\=1 ) }",
            ],
        );
        assert_eq!(text.matches(r"\=1").count(), 2);
    }
}

#[test]
fn sustain_uses_one_continuous_voice_and_the_original_direction_grid() {
    let xml = r#"<score-partwise version="4.0">
      <part-list><score-part id="P1"><part-name>Piano</part-name></score-part></part-list>
      <part id="P1"><measure number="1">
        <attributes><divisions>100000</divisions><time><beats>1</beats><beat-type>4</beat-type></time></attributes>
        <direction><direction-type><pedal type="start"/></direction-type><offset>12347</offset></direction>
        <note><rest/><duration>100000</duration><type>quarter</type></note>
      </measure><measure number="2">
        <note><rest/><duration>100000</duration><type>quarter</type></note>
      </measure><measure number="3">
        <direction><direction-type><pedal type="stop"/></direction-type><offset>99999</offset></direction>
        <note><rest/><duration>100000</duration><type>quarter</type></note>
      </measure></part></score-partwise>"#;
    let text = crate::convert(xml, crate::Options::default()).unwrap();
    let voice = r#"\context Voice = "ossia-directions-0""#;
    assert_in_order(
        &text,
        &[
            voice,
            "s4*12347/100000",
            r"\sustainOn",
            "s4*87653/100000",
            voice,
            "s4*100000/100000",
            voice,
            "s4*99999/100000",
            r"\sustainOff",
        ],
    );
}
