use super::*;

#[test]
fn escapes_quotes_and_backslashes_in_lilypond_strings() {
    assert_eq!(string_literal(r#"A "B" \ C♯"#), r#""A \"B\" \\ C♯""#);
}

#[test]
fn spells_accidentals_and_octaves_in_absolute_pitch() {
    for (name, expected) in [
        ("B-1", "bes,,"),
        ("C3", "c"),
        ("D`4", "deh'"),
        ("F#4", "fis'"),
        ("G##5", "gisis''"),
    ] {
        let pitch = Pitch::from_name(name).unwrap();
        assert_eq!(base_name(&pitch) + &octave_marks(&pitch).unwrap(), expected);
    }
    let mut natural = Pitch::from_name("F4").unwrap();
    natural.set_written_accidental(Some(crate::pitch::Accidental::natural()));
    assert_eq!(base_name(&natural), "f");
    assert!(octave_marks(&Pitch::from_name("C").unwrap()).is_err());
}

#[test]
fn duration_numbers_keep_dots_separate_from_the_base_value() {
    for (kind, dots, expected) in [
        (DurationType::Sixteenth, 2, "16"),
        (DurationType::Breve, 1, r"\breve"),
        (DurationType::Longa, 0, r"\longa"),
        (DurationType::Maxima, 0, r"\maxima"),
        (DurationType::DuplexMaxima, 0, r"\maxima*2"),
    ] {
        let written = Duration::from_type_with_dots(kind, dots);
        assert_eq!(
            duration_number(&written).unwrap(),
            (expected.to_owned(), dots)
        );
    }
}

#[test]
fn rejects_zero_and_unsplit_complex_durations_as_single_values() {
    for length in [0.0, 1.25] {
        let error = duration_number(&Duration::new(length).unwrap()).unwrap_err();
        assert!(matches!(error, Error::Notation(message) if message.contains("quarter notes")));
    }
}

#[test]
fn additive_meter_preserves_beat_groups_in_order() {
    let meter = TimeSignature::from_ratio_string("3/8+2/8").unwrap();
    assert_eq!(time_scheme(&meter).trim(), r"\time #'((3 . 8) (2 . 8))");
}

#[test]
fn free_meter_omits_the_signature_and_quotes_the_optional_label() {
    let mut meter = TimeSignature::common();
    meter.set_symbol(Some("senza:".into()));
    assert_eq!(
        time_scheme(&meter).trim(),
        r"\cadenzaOn \omit Staff.TimeSignature"
    );
    meter.set_symbol(Some(r#"senza:libero "A""#.into()));
    assert_eq!(
        time_scheme(&meter).trim(),
        r#"\cadenzaOn \omit Staff.TimeSignature \mark \markup "libero \"A\"""#
    );
}

#[test]
fn ignoring_page_layout_suppresses_both_page_and_system_breaks() {
    use crate::layout::Layout;

    let breaks = [
        StreamElement::Layout(Layout::System(Default::default())),
        StreamElement::Layout(Layout::Page(Default::default())),
    ];
    for ignore in [false, true] {
        let mut converter = Converter::new();
        converter.ignore_page_layout = ignore;
        for mark in &breaks {
            converter.append_element(mark).unwrap();
        }
        let text = converter.tree.str_of(converter.top);
        if ignore {
            assert!(text.trim().is_empty());
        } else {
            assert_eq!(
                text.split_whitespace().collect::<Vec<_>>(),
                [r"\break", r"\pageBreak"]
            );
        }
    }
}

#[test]
fn pitched_and_percussion_clefs_use_their_lilypond_names() {
    for (name, shift, expected) in [
        ("G2", -1, "treble_8"),
        ("F4", 1, "bass^8"),
        ("C3", 0, "alto"),
        ("C4", 0, "tenor"),
        ("percussion", 0, "percussion"),
    ] {
        let clef = Clef::from_string(name, shift).unwrap();
        assert_eq!(clef_scheme(&clef).trim(), format!(r#"\clef "{expected}""#));
    }
}

#[test]
fn tempo_uses_the_written_beat_and_omits_sound_only_marks() {
    let mut dotted = MetronomeMark::default();
    dotted.set_referent(Duration::new(1.5).unwrap());
    dotted.set_number(72.5);
    assert_eq!(
        tempo_scheme(&dotted)
            .unwrap()
            .unwrap()
            .split_whitespace()
            .collect::<Vec<_>>(),
        [r"\tempo", "4.", "=", "72.5"]
    );
    let sound = MetronomeMark::default().with_number_sounding(90.0);
    assert_eq!(tempo_scheme(&sound).unwrap(), None);
}

#[test]
fn dynamics_distinguish_native_commands_custom_scripts_and_unknown_text() {
    assert_eq!(dynamic_expression(dynamic_command("sfz").unwrap()), r"\sfz");
    assert_eq!(
        dynamic_expression(dynamic_command("sffz").unwrap()),
        r#"#(make-dynamic-script "sffz")"#
    );
    assert_eq!(dynamic_command("molto forte"), None);
    let mut converter = Converter::new();
    converter
        .append_owned(
            crate::dynamics::Dynamic::new("molto forte").into(),
            &Default::default(),
        )
        .unwrap();
    assert!(converter.tree.str_of(converter.top).trim().is_empty());
}

#[test]
fn key_commands_preserve_accidental_spelling_and_mode() {
    for (fifths, mode, expected) in [
        (-2, "major", r"\key bes \major"),
        (3, "minor", r"\key fis \minor"),
        (0, "dorian", r"\key d \dorian"),
    ] {
        let key = crate::key::KeySignature::new(fifths)
            .try_as_key(mode)
            .unwrap();
        assert_eq!(key_scheme(&key).trim(), expected);
    }
}

#[test]
fn harmony_markup_keeps_modified_degrees_and_the_fret_diagram_together() {
    use crate::chordsymbol::{ChordStepModification, ChordStepModificationType::*, ChordSymbol};
    let mut symbol = ChordSymbol::from_harmony(
        Pitch::from_name("C").unwrap(),
        "dominant-seventh",
        Some(Pitch::from_name("G").unwrap()),
        "7",
    )
    .unwrap();
    for (action, degree, alter) in [(Subtract, 5, 0), (Add, 9, -1), (Alter, 11, 1)] {
        symbol.add_chord_step_modification(
            ChordStepModification::new(action, degree, alter).unwrap(),
        );
    }
    symbol.set_frame("x;3;2;o;1;o;".into());
    let mut converter = Converter::new();
    converter
        .append_owned(symbol.into(), &Default::default())
        .unwrap();
    let text = converter.tree.str_of(converter.top);
    assert_eq!(
        text.split_whitespace().collect::<Vec<_>>().join(" "),
        r##"<>^\markup \center-column { "C7/G(omit5)(add♭9)(♯11)" \fret-diagram-terse #"x;3;2;o;1;o;" }"##
    );
}

#[test]
fn no_chord_uses_the_written_label_or_the_standard_abbreviation() {
    use crate::chordsymbol::ChordSymbol;
    for (label, expected) in [(None, "N.C."), (Some("tacet"), "tacet")] {
        let mut converter = Converter::new();
        let symbol = ChordSymbol::no_chord(label.map(String::from));
        converter
            .append_owned(symbol.into(), &Default::default())
            .unwrap();
        assert_eq!(
            converter.tree.str_of(converter.top).trim(),
            format!(r#"<>^\markup "{expected}""#)
        );
    }
}

#[test]
fn title_and_subtitle_are_written_once_above_the_score() {
    let mut metadata = Metadata::new();
    metadata.add_text("title", "Nocturne");
    metadata.add_text("movementName", "I");
    metadata.add_text("alternativeTitle", "Evening");
    let mut score = Stream::with_kind(StreamKind::Score);
    score.set_metadata(Some(metadata));
    score.insert(0.0, metered_part(&[4.0], 4));
    let text = written(&score);
    assert_in_order(
        &text,
        &[
            r"\header",
            r#"title = "Nocturne""#,
            r#"subtitle = "Evening""#,
            r"\score",
        ],
    );
    assert_eq!(text.matches("Nocturne").count(), 1);
}

#[test]
fn ignoring_page_breaks_keeps_the_single_line_staff() {
    use crate::layout::{Layout, StaffLayout};
    let mut score = Stream::with_kind(StreamKind::Score);
    score.insert(0.0, StreamElement::Layout(Layout::Score(Box::default())));
    let mut part = Stream::with_kind(StreamKind::Part);
    let mut measure = Stream::with_kind(StreamKind::Measure);
    measure.insert(0.0, StreamElement::Layout(Layout::Page(Default::default())));
    measure.insert(
        0.0,
        StreamElement::Layout(Layout::Staff(StaffLayout {
            staff_lines: Some(1),
            ..Default::default()
        })),
    );
    measure.insert(0.0, quarter("B4"));
    part.insert(0.0, measure);
    score.insert(0.0, part);
    for ignore in [false, true] {
        let text = to_lilypond_with_layout(score.clone(), ignore).unwrap();
        assert_eq!(text.matches(r"\new Staff ").count(), 1);
        assert!(text.contains(r"\override StaffSymbol.line-count = #1"));
        assert_eq!(text.contains(r"\pageBreak"), !ignore);
        assert_eq!(
            text.contains("page-breaking = #ly:minimal-breaking"),
            !ignore
        );
    }
}

#[test]
fn a_chord_without_a_kind_label_uses_the_flat_root_and_slash_bass() {
    let chord = crate::chordsymbol::ChordSymbol::from_harmony(
        Pitch::from_name("B-").unwrap(),
        "minor",
        Some(Pitch::from_name("D-").unwrap()),
        "",
    )
    .unwrap();
    let mut converter = Converter::new();
    converter
        .append_owned(chord.into(), &Default::default())
        .unwrap();
    assert_eq!(
        converter.tree.str_of(converter.top).trim(),
        r#"<>^\markup "Bbm/Db""#
    );
}

#[test]
fn octave_clefs_and_soprano_use_distinct_engraving_names() {
    for (name, shift, expected) in [
        ("G2", 1, "treble^8"),
        ("F4", -1, "bass_8"),
        ("C1", 0, "soprano"),
    ] {
        let clef = Clef::from_string(name, shift).unwrap();
        assert_eq!(clef_scheme(&clef).trim(), format!(r#"\clef "{expected}""#));
    }
}

#[test]
fn tab_and_absent_clefs_do_not_introduce_a_pitched_clef() {
    for sign in ["TAB", "none"] {
        let clef = Clef::from_string(sign, 0).unwrap();
        assert_eq!(clef_scheme(&clef).trim(), r#"\clef """#, "{sign}");
    }
}

#[test]
fn hidden_time_signatures_emit_once_omit() {
    let xml = r#"<score-partwise version="4.0">
      <part-list><score-part id="P1"><part-name>Piano</part-name></score-part></part-list>
      <part id="P1"><measure number="1">
        <attributes><divisions>1</divisions><time><beats>4</beats><beat-type>4</beat-type></time></attributes>
        <note><pitch><step>C</step><octave>4</octave></pitch><duration>4</duration><type>whole</type></note>
      </measure><measure number="2">
        <attributes><time print-object="no"><beats>5</beats><beat-type>4</beat-type></time></attributes>
        <note><pitch><step>D</step><octave>4</octave></pitch><duration>4</duration><type>whole</type></note>
        <forward><duration>1</duration></forward>
      </measure><measure number="3">
        <attributes><time print-object="no"><beats>4</beats><beat-type>4</beat-type></time></attributes>
        <note><pitch><step>E</step><octave>4</octave></pitch><duration>4</duration><type>whole</type></note>
      </measure></part></score-partwise>"#;
    let text = crate::convert(xml, crate::Options::default()).unwrap();
    assert_in_order(
        &text,
        &[
            r"\time 4/4",
            r"\once \omit Staff.TimeSignature \time 5/4",
            r"\once \omit Staff.TimeSignature \time 4/4",
        ],
    );
}
