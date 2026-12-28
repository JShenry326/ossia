use super::*;

#[test]
fn accidental_marks_belong_to_the_preceding_ornament_and_correct_turn_neighbour() {
    let measure = parse_measure(
        r#"<measure><attributes><divisions>1</divisions></attributes>
        <note><pitch><step>D</step><octave>4</octave></pitch><duration>1</duration>
            <notations><ornaments>
                <delayed-inverted-turn placement="below"/>
                <accidental-mark placement="above">flat</accidental-mark>
                <accidental-mark placement="below">sharp</accidental-mark>
                <trill-mark/><accidental-mark>natural</accidental-mark>
            </ornaments></notations>
        </note></measure>"#,
    )
    .unwrap();
    let StreamElement::Note(note) = &measure.items[0].element else {
        panic!("expected a note");
    };
    let [Expression::Ornament(turn), Expression::Ornament(trill)] = note.expressions() else {
        panic!("expected a turn and a trill");
    };
    assert_eq!(turn.kind(), OrnamentKind::InvertedTurn);
    assert_eq!(turn.delay(), OrnamentDelay::Default);
    assert_eq!(turn.placement(), Some("below"));
    assert_eq!(turn.upper_accidental().unwrap().alter(), -1.0);
    assert_eq!(turn.lower_accidental().unwrap().alter(), 1.0);
    assert_eq!(trill.kind(), OrnamentKind::Trill);
    assert_eq!(trill.accidental().unwrap().alter(), 0.0);
    assert_eq!(trill.accidental().unwrap().display_status(), Some(true));
}

#[test]
fn a_single_tremolo_stays_on_the_note_without_starting_a_span() {
    let (measure, spans) = parse_measure_with_spanners(r##"<measure><attributes><divisions>1</divisions></attributes>
        <note color="#112233"><pitch><step>F</step><octave>4</octave></pitch><duration>1</duration>
        <tie type="start"/><notations><tied type="start"/><non-arpeggiate type="top"/>
        <ornaments><accidental-mark>sharp</accidental-mark><tremolo type="single">2</tremolo></ornaments>
        </notations></note></measure>"##).unwrap();
    assert!(spans.is_empty());
    let StreamElement::Note(note) = &measure.items[0].element else {
        panic!("expected note")
    };
    assert_eq!(note.color(), Some("#112233"));
    assert_eq!(note.tie().unwrap().tie_type(), TieType::Start);
    let [
        Expression::Arpeggio(ArpeggioType::NonArpeggio),
        Expression::Ornament(tremolo),
    ] = note.expressions()
    else {
        panic!("expected non-arpeggiation and a single tremolo")
    };
    assert_eq!(tremolo.kind(), OrnamentKind::Tremolo);
    assert_eq!(tremolo.number_of_marks(), 2);
}

#[test]
fn shake_and_mordents_accept_accidental_marks_but_schleifer_does_not() {
    for (tag, expected) in [
        ("shake", Some(-1.0)),
        ("mordent", Some(-1.0)),
        ("inverted-mordent", Some(-1.0)),
        ("schleifer", None),
        ("other-ornament", None),
    ] {
        let measure = parse_measure(&format!("<measure><note><pitch><step>C</step><octave>4</octave></pitch><duration>1</duration>
            <notations><ornaments><{tag}/><accidental-mark>flat</accidental-mark></ornaments></notations>
        </note></measure>")).unwrap();
        let StreamElement::Note(note) = &measure.items[0].element else {
            panic!("expected note")
        };
        let [Expression::Ornament(ornament)] = note.expressions() else {
            panic!("missing {tag}")
        };
        assert_eq!(
            ornament.accidental().map(Accidental::alter),
            expected,
            "{tag}"
        );
        assert_eq!(ornament.placement(), expected.map(|_| "above"));
    }
}

#[test]
fn a_turn_with_no_accidental_placement_alters_only_the_upper_neighbor() {
    let measure = parse_measure(r#"<measure><note>
        <pitch><step>C</step><octave>4</octave></pitch><duration>1</duration>
        <notations><ornaments><turn/><accidental-mark>sharp</accidental-mark></ornaments></notations>
    </note></measure>"#).unwrap();
    let StreamElement::Note(note) = &measure.items[0].element else {
        panic!("expected a note");
    };
    let [Expression::Ornament(turn)] = note.expressions() else {
        panic!("expected a turn");
    };
    assert_eq!(turn.kind(), OrnamentKind::Turn);
    assert_eq!(turn.upper_accidental().unwrap().alter(), 1.0);
    assert!(turn.lower_accidental().is_none());
    assert!(turn.accidental().is_none());
}
