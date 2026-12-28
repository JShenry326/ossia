use super::*;

#[test]
fn quarter_tone_alteration_and_cautionary_display_are_independent() {
    let mut note = Xml::parse(
        r#"<note><pitch><step>C</step><alter>0.5</alter><octave>4</octave></pitch>
            <accidental parentheses="yes">quarter-sharp</accidental></note>"#,
    )
    .unwrap();
    let shown = pitch_of(&note).unwrap();
    let accidental = shown.written_accidental().unwrap();
    assert_eq!(accidental.display_status(), Some(true));
    assert_eq!(accidental.display_style(), "parentheses");
    assert_eq!(shown.ps(), 60.5);

    note.children.retain(|child| child.tag != "accidental");
    let implicit = pitch_of(&note).unwrap();
    assert_eq!(implicit.ps(), 60.5);
    assert_eq!(
        implicit.written_accidental().unwrap().display_status(),
        Some(false)
    );
}

#[test]
fn a_key_without_a_mode_preserves_the_signature_without_assuming_major() {
    let unspecified = Xml::parse("<key><fifths>-2</fifths></key>").unwrap();
    let StreamElement::KeySignature(signature) = key_signature(&unspecified).unwrap() else {
        panic!("expected a key signature without a tonic");
    };
    assert_eq!(signature.sharps(), -2);
    let minor = Xml::parse("<key><fifths>-2</fifths><mode>minor</mode></key>").unwrap();
    let StreamElement::Key(key) = key_signature(&minor).unwrap() else {
        panic!("expected a minor key");
    };
    assert_eq!(key.tonic().name(), "G");
    assert_eq!(key.mode(), "minor");
}

#[test]
fn nontraditional_key_octaves_refer_to_the_written_order_of_alterations() {
    let xml = Xml::parse(
        r#"<key>
            <key-step>E</key-step><key-alter>-1</key-alter>
            <key-step>F</key-step><key-alter>1</key-alter>
            <key-octave number="2">5</key-octave>
            <key-octave number="1">3</key-octave>
        </key>"#,
    )
    .unwrap();
    let StreamElement::KeySignature(signature) = key_signature(&xml).unwrap() else {
        panic!("expected a nontraditional signature");
    };
    assert!(signature.is_non_traditional());
    let pitches = signature.altered_pitches().unwrap();
    assert_eq!(
        pitches
            .iter()
            .map(Pitch::name_with_octave)
            .collect::<Vec<_>>(),
        ["Eb3", "F#5"]
    );
}

#[test]
fn nontraditional_key_rejects_a_step_without_an_alteration() {
    let xml = Xml::parse("<key><key-step>G</key-step></key>").unwrap();
    assert!(matches!(key_signature(&xml), Err(Error::MusicXml(_))));
}

#[test]
fn transpose_combines_octave_change_with_diatonic_and_chromatic_steps() {
    let xml = Xml::parse(
        "<transpose><diatonic>-1</diatonic><chromatic>-2</chromatic>
        <octave-change>-1</octave-change></transpose>",
    )
    .unwrap();
    let interval = transpose_interval(&xml).unwrap();
    assert_eq!(interval.directed_name(), "M-9");
    assert_eq!(interval.semitones(), -14.0);
}

#[test]
fn chromatic_only_transpose_keeps_the_octave_change() {
    let xml = Xml::parse(
        "<transpose><chromatic>3</chromatic><octave-change>1</octave-change></transpose>",
    )
    .unwrap();
    assert_eq!(transpose_interval(&xml).unwrap().semitones(), 15.0);
}

#[test]
fn rejects_transpose_values_that_overflow_the_interval() {
    for fields in [
        "<chromatic>0</chromatic><octave-change>2147483647</octave-change>",
        "<chromatic>2147483647</chromatic><octave-change>1</octave-change>",
        "<diatonic>-2147483648</diatonic><chromatic>-1</chromatic>",
    ] {
        let xml = Xml::parse(&format!("<transpose>{fields}</transpose>")).unwrap();
        assert!(
            matches!(transpose_interval(&xml), Err(Error::MusicXml(_))),
            "{fields}"
        );
    }
}

#[test]
fn repeated_transpositions_do_not_create_an_extra_instrument_change() {
    let score = read_part(
        r#"
        <measure number="1"><attributes><divisions>1</divisions>
        <transpose><diatonic>-1</diatonic><chromatic>-2</chromatic></transpose></attributes>
        <note><rest/><duration>4</duration></note></measure>
        <measure number="2"><attributes>
        <transpose><diatonic>-1</diatonic><chromatic>-2</chromatic></transpose></attributes>
        <note><rest/><duration>4</duration></note></measure>
        <measure number="3"><attributes>
        <transpose><diatonic>-4</diatonic><chromatic>-7</chromatic></transpose></attributes>
        <note><rest/><duration>4</duration></note></measure>"#,
    );
    let changes: Vec<_> = score
        .leaves()
        .into_iter()
        .filter_map(|(at, el)| match el {
            StreamElement::Instrument(instrument) => {
                Some((at, instrument.transposition()?.directed_name()))
            }
            _ => None,
        })
        .collect();
    assert_eq!(
        changes,
        [(0.0, "M-2".to_string()), (8.0, "P-5".to_string())]
    );
}

#[test]
fn bracketed_naturals_can_also_be_parenthesized() {
    for (parentheses, style) in [("no", "bracket"), ("yes", "both")] {
        let xml = Xml::parse(&format!(r#"<accidental bracket="yes" parentheses="{parentheses}" color="blue">natural</accidental>"#)).unwrap();
        let accidental = accidental_of(&xml).unwrap();
        assert_eq!(accidental.display_style(), style);
        assert_eq!(accidental.alter(), 0.0);
    }
}

#[test]
fn ascending_transposition_counts_the_starting_pitch() {
    let transpose =
        Xml::parse("<transpose><diatonic>2</diatonic><chromatic>3</chromatic></transpose>")
            .unwrap();
    let interval = transpose_interval(&transpose).unwrap();
    assert_eq!(interval.directed_name(), "m3");
    assert_eq!(interval.semitones(), 3.0);
}

#[test]
fn an_unknown_mode_retains_the_written_fifths_without_creating_a_key_command() {
    let xml = Xml::parse("<key><fifths>-3</fifths><mode>other</mode></key>").unwrap();
    let StreamElement::KeySignature(signature) = key_signature(&xml).unwrap() else {
        panic!("expected the original signature")
    };
    assert_eq!(signature.sharps(), -3);
}

#[test]
fn an_explicit_accidental_can_differ_from_the_sounding_alteration() {
    let note = Xml::parse(
        r#"<note><pitch><step>G</step><alter>0.75</alter><octave>4</octave></pitch>
        <accidental parentheses="yes">quarter-sharp</accidental></note>"#,
    )
    .unwrap();
    let pitch = pitch_of(&note).unwrap();
    assert_eq!(pitch.name_with_octave(), "G~4");
    assert_eq!(pitch.ps(), 67.75);
    let written = pitch.written_accidental().unwrap();
    assert_eq!(written.display_status(), Some(true));
    assert_eq!(written.display_style(), "parentheses");

    let implicit = Xml::parse(
        "<note><pitch><step>G</step><alter>0.75</alter><octave>4</octave></pitch></note>",
    )
    .unwrap();
    let Err(Error::MusicXml(error)) = pitch_of(&implicit) else {
        panic!("expected an unsupported alteration without a written accidental");
    };
    assert_eq!(error.message, "incorrect accidental 0.75 for pitch");
}

#[test]
fn key_alterations_are_paired_with_only_their_own_written_accidentals() {
    let key = Xml::parse("<key>
        <key-step>F</key-step><key-alter>1</key-alter>
        <key-step>C</key-step><key-alter>0.75</key-alter><key-accidental>sharp-up</key-accidental>
        <key-step>B</key-step><key-alter>-0.5</key-alter><key-accidental>quarter-flat</key-accidental>
    </key>").unwrap();
    let pitches = non_traditional_key(&key)
        .unwrap()
        .altered_pitches()
        .unwrap();
    let values: Vec<_> = pitches
        .iter()
        .map(|pitch| (pitch.accidental().name(), pitch.alter()))
        .collect();
    assert_eq!(
        values,
        [("sharp", 1.0), ("sharp-up", 0.75), ("half-flat", -0.5)]
    );
}

#[test]
fn out_of_range_diatonic_transposition_is_a_read_error() {
    let xml = Xml::parse(
        "<transpose><diatonic>2147483646</diatonic><chromatic>1</chromatic></transpose>",
    )
    .unwrap();
    assert!(transpose_interval(&xml).is_err());
}

#[test]
fn omitted_clef_lines_and_nonpitched_signs_follow_musicxml_import_defaults() {
    use crate::clef::ClefKind;
    for (sign, kind) in [
        ("G", ClefKind::TrebleClef),
        ("F", ClefKind::BassClef),
        ("C", ClefKind::TenorClef),
        ("TAB", ClefKind::TabClef),
        ("none", ClefKind::NoClef),
        ("jianpu", ClefKind::JianpuClef),
    ] {
        let xml = Xml::parse(&format!("<clef><sign>{sign}</sign></clef>")).unwrap();
        assert_eq!(clef_of(&xml).unwrap().kind(), kind);
    }
}
