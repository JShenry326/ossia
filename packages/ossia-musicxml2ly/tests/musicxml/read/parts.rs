use super::*;

#[test]
fn splitting_piano_staves_shares_meter_but_keeps_voices_and_clefs_separate() {
    let score = from_musicxml_for_lilypond(r#"<score-partwise>
        <part-list><score-part id="P1"><part-name>Piano</part-name></score-part></part-list>
        <part id="P1"><measure number="1"><attributes>
            <divisions>4</divisions><time><beats>2</beats><beat-type>4</beat-type></time><staves>2</staves>
            <clef number="1"><sign>G</sign><line>2</line></clef>
            <clef number="2"><sign>F</sign><line>4</line></clef>
        </attributes>
        <note><pitch><step>E</step><octave>5</octave></pitch><duration>8</duration><voice>1</voice><staff>1</staff></note>
        <backup><duration>8</duration></backup>
        <note><pitch><step>C</step><octave>3</octave></pitch><duration>8</duration><voice>2</voice><staff>2</staff></note>
        </measure></part></score-partwise>"#).unwrap();
    let staves = score.parts();
    assert_eq!(staves.len(), 2);
    assert_eq!(score.staff_groups()[0].parts(), [0, 1]);
    assert_eq!(score.staff_groups()[0].symbol(), Some("brace"));
    use crate::clef::ClefKind;
    for (staff, voice, pitch, kind) in [
        (staves[0], "1", "E5", ClefKind::TrebleClef),
        (staves[1], "2", "C3", ClefKind::BassClef),
    ] {
        assert_eq!(staff.kind(), StreamKind::PartStaff);
        assert_eq!(
            staff
                .leaves()
                .into_iter()
                .find_map(|(offset, el)| match el {
                    StreamElement::TimeSignature(meter) if offset == 0.0 =>
                        Some(meter.ratio_string()),
                    _ => None,
                })
                .unwrap(),
            "2/4"
        );
        let voices = staff.measures()[0].voices();
        assert_eq!(voices.len(), 1);
        assert_eq!(voices[0].id(), Some(voice));
        assert_eq!(
            staff
                .leaves()
                .into_iter()
                .filter_map(|(_, el)| match el {
                    StreamElement::Note(note) => Some(note.pitch().name_with_octave()),
                    _ => None,
                })
                .collect::<Vec<_>>(),
            [pitch]
        );
        let clefs: Vec<_> = staff
            .leaves()
            .into_iter()
            .filter_map(|(_, el)| match el {
                StreamElement::Clef(clef) => Some(clef.kind()),
                _ => None,
            })
            .collect();
        assert_eq!(clefs, [kind]);
    }
}

#[test]
fn shared_divisions_keep_parts_in_sync_when_the_second_omits_the_unit() {
    let score = from_musicxml_for_lilypond(r#"<score-partwise><part-list>
        <score-part id="P1"><part-name>Violin</part-name></score-part>
        <score-part id="P2"><part-name>Viola</part-name></score-part></part-list>
        <part id="P1"><measure number="1"><attributes><divisions>12</divisions></attributes>
        <note><pitch><step>A</step><octave>4</octave></pitch><duration>18</duration></note></measure></part>
        <part id="P2"><measure number="1">
        <note><pitch><step>E</step><octave>4</octave></pitch><duration>18</duration></note></measure></part>
    </score-partwise>"#).unwrap();
    let lengths: Vec<_> = score
        .parts()
        .iter()
        .map(|part| {
            part.leaves()
                .into_iter()
                .find(|(_, el)| matches!(el, StreamElement::Note(_)))
                .unwrap()
                .1
                .quarter_length()
        })
        .collect();
    assert_eq!(lengths, [1.5, 1.5]);
}

#[test]
fn score_instrument_refines_the_default_piano_and_keeps_the_midi_channel() {
    let part = Xml::parse(r#"<score-part id="P1">
        <score-instrument id="I1"><instrument-name>Flute</instrument-name>
        <instrument-abbreviation>Fl.</instrument-abbreviation>
        <instrument-sound>wind.flutes.flute</instrument-sound></score-instrument>
        <midi-instrument id="I1"><midi-channel>3</midi-channel><midi-program>1</midi-program></midi-instrument>
    </score-part>"#).unwrap();
    let mut warnings = Vec::new();
    let instrument = default_instrument(&part, &mut warnings);
    assert!(warnings.is_empty());
    assert_eq!(instrument.kind(), "Flute");
    assert_eq!(instrument.midi_channel(), Some(2));
    assert_eq!(instrument.midi_program(), Some(73));
    assert_eq!(instrument.abbreviation(), Some("Fl."));
    assert_eq!(instrument.sound(), Some("wind.flutes.flute"));
}

#[test]
fn unpitched_midi_keys_override_the_program_and_warn_only_for_unknown_drums() {
    for (key, expected, warnings) in [(39, "SnareDrum", 0), (23, "UnpitchedPercussion", 1)] {
        let part = Xml::parse(&format!(
            r#"<score-part id="P1">
            <midi-instrument id="I1"><midi-program>1</midi-program>
            <midi-unpitched>{key}</midi-unpitched></midi-instrument>
        </score-part>"#
        ))
        .unwrap();
        let mut diagnostics = Vec::new();
        let drum = default_instrument(&part, &mut diagnostics);
        assert_eq!(drum.kind(), expected);
        assert_eq!(drum.percussion_pitch(), Some(key - 1));
        assert_eq!(diagnostics.len(), warnings);
    }
}

#[test]
fn conflicting_divisions_do_not_supply_a_unit_to_an_undeclared_part() {
    let score = from_musicxml_for_lilypond(r#"<score-partwise><part-list>
        <score-part id="P1"><part-name>Violin</part-name></score-part>
        <score-part id="P2"><part-name>Viola</part-name></score-part>
        <score-part id="P3"><part-name>Cello</part-name></score-part></part-list>
        <part id="P1"><measure number="1"><attributes><divisions>12</divisions></attributes>
        <note><rest/><duration>12</duration></note></measure></part>
        <part id="P2"><measure number="1"><attributes><divisions>24</divisions></attributes>
        <note><rest/><duration>12</duration></note></measure></part>
        <part id="P3"><measure number="1">
        <note><pitch><step>C</step><octave>3</octave></pitch><duration>10080</duration></note></measure></part>
    </score-partwise>"#).unwrap();
    let lengths: Vec<_> = score
        .parts()
        .iter()
        .map(|part| {
            part.leaves()
                .into_iter()
                .find(|(_, el)| matches!(el, StreamElement::Rest(_) | StreamElement::Note(_)))
                .unwrap()
                .1
                .quarter_length()
        })
        .collect();
    assert_eq!(lengths, [1.0, 0.5, 1.0]);
}

#[test]
fn numbered_part_groups_expand_split_staves_and_close_independently() {
    let score = from_musicxml_for_lilypond(r#"<score-partwise><part-list>
        <part-group type="start" number="1"><group-name>Ensemble</group-name>
            <group-symbol default-x="-10">bracket</group-symbol><group-barline>Mensurstrich</group-barline></part-group>
        <part-group type="start" number="2"><group-barline>no</group-barline></part-group>
        <score-part id="P1"><part-name>Piano</part-name></score-part>
        <part-group type="stop" number="2"/>
        <score-part id="P2"><part-name>Flute</part-name></score-part>
        <part-group type="stop" number="1"/>
        <score-part id="P3"><part-name>Violin</part-name></score-part></part-list>
        <part id="P1"><measure number="1"><attributes><divisions>1</divisions><staves>2</staves></attributes>
            <note><rest/><duration>4</duration><staff>1</staff></note><backup><duration>4</duration></backup>
            <note><rest/><duration>4</duration><staff>2</staff></note></measure></part>
        <part id="P2"><measure number="1"/></part><part id="P3"><measure number="1"/></part>
    </score-partwise>"#).unwrap();
    assert_eq!(score.parts().len(), 4);
    let [piano, outer, inner] = score.staff_groups() else {
        panic!("expected automatic and explicit groups")
    };
    assert_eq!(piano.parts(), [0, 1]);
    assert_eq!(outer.parts(), [0, 1, 2]);
    assert_eq!(outer.symbol(), Some("bracket"));
    assert_eq!(outer.bar_together(), Some(BarTogether::Mensurstrich));
    assert_eq!(inner.parts(), [0, 1]);
    assert_eq!(inner.symbol(), Some("brace"));
    assert_eq!(inner.bar_together(), Some(BarTogether::No));
}

#[test]
fn missing_part_id_uses_the_first_declaration_and_unknown_ids_are_skipped() {
    let score = from_musicxml_for_lilypond(r#"<score-partwise>
        <part-list><score-part id="P1"><part-name>Oboe</part-name></score-part></part-list>
        <part id="missing"><measure number="1"/></part>
        <part><measure number="1"><attributes><divisions>1</divisions></attributes>
        <note><pitch><step>D</step><octave>4</octave></pitch><duration>4</duration></note></measure></part>
    </score-partwise>"#).unwrap();
    let parts = score.parts();
    assert_eq!(parts.len(), 1);
    assert!(
        parts[0].leaves().iter().any(
            |(_, el)| matches!(el, StreamElement::Note(n) if n.pitch().name_with_octave()=="D4")
        )
    );
}

#[test]
fn a_part_group_shares_barlines_by_default() {
    let score = from_musicxml_for_lilypond(
        r#"<score-partwise><part-list>
        <part-group type="start" number="1"><group-symbol>bracket</group-symbol></part-group>
        <score-part id="P1"><part-name>Violin</part-name></score-part>
        <score-part id="P2"><part-name>Viola</part-name></score-part>
        <part-group type="stop" number="1"/></part-list>
        <part id="P1"><measure number="1"/></part><part id="P2"><measure number="1"/></part>
    </score-partwise>"#,
    )
    .unwrap();
    let [group] = score.staff_groups() else {
        panic!("expected one group")
    };
    assert_eq!(group.parts(), [0, 1]);
    assert_eq!(group.bar_together(), Some(BarTogether::Yes));
}

#[test]
fn import_errors_identify_the_part_and_the_original_measure_number() {
    for (element, message) in [
        (
            r#"<barline><repeat/></barline>"#,
            "Repeat sign direction is required",
        ),
        (
            r#"<direction><direction-type><rehearsal enclosure="cloud">A</rehearsal></direction-type></direction>"#,
            "Not a supported enclosure: 'cloud'",
        ),
        (
            "<attributes><measure-style><multiple-rest>2.5</multiple-rest></measure-style></attributes>",
            "invalid literal for int() with base 10: '2.5'",
        ),
        (
            "<harmony><bass/><kind>major</kind></harmony>",
            "bass-step missing",
        ),
        (
            "<harmony><function>V</function><kind>major</kind></harmony>",
            "reading a chord symbol given by function is not supported yet",
        ),
        (
            "<note><pitch><step>C</step><octave>4</octave></pitch><duration>1</duration><beam>sideways</beam></note>",
            "unexpected beam type encountered (sideways)",
        ),
        (
            r#"<note><pitch><step>F</step><octave>4</octave></pitch><duration>1</duration><notations><slide type="start" line-type="curl"/></notations></note>"#,
            "not a valid value: curl",
        ),
    ] {
        let xml = format!(
            r#"<score-partwise><part-list>
            <score-part id="P2"><part-name>Violin</part-name></score-part></part-list>
            <part id="P2"><measure number="12a">{element}</measure></part></score-partwise>"#
        );
        let Error::MusicXml(error) = from_musicxml_for_lilypond(&xml).unwrap_err() else {
            panic!("missing import diagnostic for {element}");
        };
        assert_eq!(error.message, message);
        assert_eq!(error.position.unwrap().to_string(), "part P2, measure 12a");
    }
}

#[test]
fn oversized_midi_numbers_do_not_wrap_to_valid_programs_channels_or_drums() {
    for (fields, kind, warning_count) in [
        (
            "<midi-program>257</midi-program><midi-channel>257</midi-channel>",
            "Instrument",
            0,
        ),
        (
            "<midi-unpitched>296</midi-unpitched>",
            "UnpitchedPercussion",
            1,
        ),
    ] {
        let part = Xml::parse(&format!(
            "<score-part><midi-instrument>{fields}</midi-instrument></score-part>"
        ))
        .unwrap();
        let mut warnings = Vec::new();
        let instrument = default_instrument(&part, &mut warnings);
        assert_eq!(instrument.kind(), kind, "{fields}");
        assert_ne!(instrument.midi_channel(), Some(0));
        assert_eq!(warnings.len(), warning_count);
    }
}

#[test]
fn unpitched_strokes_retain_their_own_instrument_in_an_unmapped_part() {
    let (score, _) = read_score(r#"<score-partwise><part-list><score-part id="P">
        <part-name>Percussion</part-name>
        <score-instrument id="S"><instrument-name>Snare</instrument-name></score-instrument>
        <score-instrument id="T"><instrument-name>Triangle</instrument-name>
            <instrument-sound>metal.triangle</instrument-sound></score-instrument>
        <midi-instrument id="T"><midi-channel>3</midi-channel><midi-unpitched>82</midi-unpitched></midi-instrument>
        </score-part></part-list><part id="P"><measure number="1">
        <attributes><divisions>1</divisions></attributes>
        <note><unpitched/><duration>1</duration><instrument id="T"/></note>
        <note><unpitched/><duration>1</duration><instrument id="S"/></note>
        </measure></part></score-partwise>"#).unwrap();
    let strokes: Vec<_> = score
        .recurse()
        .into_iter()
        .filter_map(|(_, element)| {
            if let StreamElement::Unpitched(stroke) = element {
                stroke.stored_instrument()
            } else {
                None
            }
        })
        .collect();
    assert_eq!(strokes.len(), 2);
    assert_eq!(strokes[0].best_name(), Some("Triangle"));
    assert_eq!(strokes[0].midi_channel(), Some(2));
    assert_eq!(strokes[0].percussion_pitch(), Some(81));
    assert_eq!(strokes[0].sound(), Some("metal.triangle"));
    assert_eq!(strokes[1].best_name(), Some("Snare"));
}
