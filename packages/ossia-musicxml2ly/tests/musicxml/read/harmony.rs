use super::*;

#[test]
fn harmony_preserves_the_slash_bass_altered_extension_and_offset() {
    let measure = parse_measure(
        r#"<measure>
            <attributes><divisions>4</divisions></attributes>
            <harmony>
                <root><root-step>B</root-step><root-alter>-1</root-alter></root>
                <kind text="7">dominant</kind>
                <bass><bass-step>D</bass-step></bass>
                <degree><degree-value>9</degree-value><degree-alter>-1</degree-alter>
                    <degree-type>add</degree-type></degree>
                <offset>2</offset>
            </harmony>
            <note><rest/><duration>4</duration></note>
        </measure>"#,
    )
    .unwrap();
    let StreamElement::ChordSymbol(symbol) = &measure.items[0].element else {
        panic!("expected a chord symbol");
    };
    assert_eq!(measure.items[0].offset, 0.5);
    assert_eq!(measure.items[1].offset, 0.0);
    assert_eq!(symbol.root().name(), "Bb");
    assert_eq!(symbol.bass().unwrap().name(), "D");
    assert_eq!(symbol.kind(), "dominant-seventh");
    let [ninth] = symbol.chord_step_modifications() else {
        panic!("expected a single added ninth");
    };
    assert_eq!(
        ninth.modification_type(),
        crate::chordsymbol::ChordStepModificationType::Add
    );
    assert_eq!(ninth.degree(), 9);
    assert_eq!(ninth.interval().semitones(), -1.0);
}

#[test]
fn harmony_inversion_supplies_a_bass_only_when_none_is_written() {
    for (bass, expected) in [("", "E"), ("<bass><bass-step>G</bass-step></bass>", "G")] {
        let measure = parse_measure(&format!(
            "<measure><harmony><root><root-step>C</root-step></root>
            <kind>major</kind><inversion>1</inversion>{bass}</harmony></measure>"
        ))
        .unwrap();
        let StreamElement::ChordSymbol(symbol) = &measure.items[0].element else {
            panic!("expected a chord symbol");
        };
        assert_eq!(symbol.bass().unwrap().name(), expected);
    }
}

#[test]
fn harmony_frame_orders_strings_low_to_high_and_keeps_fingers_and_barres() {
    let measure = parse_measure(r#"<measure><harmony><root><root-step>F</root-step></root>
        <kind>major</kind><frame><frame-strings>4</frame-strings>
        <frame-note><string>1</string><fret>1</fret><barre type="stop"/></frame-note>
        <frame-note><string>4</string><fret>1</fret><fingering>1</fingering><barre type="start"/></frame-note>
        <frame-note><string>2</string><fret>0</fret></frame-note>
        </frame></harmony></measure>"#).unwrap();
    let StreamElement::ChordSymbol(symbol) = &measure.items[0].element else {
        panic!("expected a chord symbol");
    };
    assert_eq!(symbol.frame(), Some("1-1-(;x;o;1-);"));
}

#[test]
fn suppressed_fret_diagrams_skip_validation_of_hidden_strings() {
    let xml = r#"<measure><harmony print-frame="no"><kind>none</kind>
        <frame><frame-strings>6</frame-strings>
        <frame-note><string>7</string><fret>3</fret></frame-note>
        </frame></harmony></measure>"#;
    let measure = parse_measure(xml).unwrap();
    let StreamElement::ChordSymbol(symbol) = &measure.items[0].element else {
        panic!("expected a chord symbol");
    };
    assert!(symbol.is_no_chord());
    assert!(symbol.frame().is_none());
    let visible = xml.replace(r#"print-frame="no""#, r#"print-frame="yes""#);
    assert!(
        matches!(parse_measure(&visible), Err(error) if error.to_string().contains("invalid frame string"))
    );
}

#[test]
fn a_frame_rejects_invalid_markings_on_an_otherwise_valid_fret() {
    for (mark, message) in [
        ("<fingering>10</fingering>", "unsupported frame fingering"),
        (r#"<barre type="continue"/>"#, "unsupported frame barre"),
    ] {
        let xml = format!(
            "<measure><harmony><root><root-step>C</root-step></root><kind>major</kind>
            <frame><frame-strings>6</frame-strings><frame-note><string>1</string><fret>3</fret>
            {mark}</frame-note></frame></harmony></measure>"
        );
        let Err(Error::MusicXml(error)) = parse_measure(&xml) else {
            panic!("expected a frame error for {mark}");
        };
        assert_eq!(error.message, message);
    }
}
