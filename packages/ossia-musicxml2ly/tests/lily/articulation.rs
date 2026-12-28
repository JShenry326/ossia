use super::*;

#[test]
fn hidden_notes_keep_duration_without_leaking_color_or_accidental_marks() {
    let mut pitch = Pitch::from_name("C~4").unwrap();
    pitch
        .written_accidental_mut()
        .unwrap()
        .set_display_style("parentheses")
        .unwrap();
    let mut note = Note::from_pitch(pitch).with_duration(Duration::quarter());
    note.set_color(Some("red".into()));
    for hidden in [false, true] {
        note.set_hidden(hidden);
        let mut converter = Converter::new();
        converter.append_note(&note).unwrap();
        let text = converter.tree.str_of(converter.top);
        if hidden {
            assert_eq!(
                text.split_whitespace().collect::<Vec<_>>(),
                [r"\once", r"\hideNotes", "cih'", "4"]
            );
        } else {
            assert_in_order(
                &text,
                &[
                    r#"\override NoteHead.color = "red""#,
                    r#"\override Stem.color = "red""#,
                    "cih'",
                    "?",
                    "4",
                ],
            );
        }
    }
}

#[test]
fn explicit_beams_and_stems_survive_a_chord_to_note_transition() {
    use crate::articulations::{Articulation, ArticulationKind};
    let mut converter = Converter::new();
    let eighth = Duration::from_type(DurationType::Eighth);
    let mut chord = Chord::new(vec![quarter("C4"), quarter("G4")]);
    chord.set_duration(eighth.clone());
    chord.set_stem_direction(StemDirection::Up);
    let mut beams = Beams::new();
    beams.beams_mut().push(Beam::Start);
    chord.set_beams(beams);
    converter.append_chord(&chord, chord.duration()).unwrap();
    for (name, kind) in [("D4", Beam::Continue), ("E4", Beam::Stop)] {
        let mut note = Note::from_name(name).unwrap().with_duration(eighth.clone());
        let mut beams = Beams::new();
        beams.beams_mut().push(kind);
        note.set_beams(beams);
        note.set_stem_direction(StemDirection::Down);
        note.articulations_mut()
            .push(Articulation::of_kind(ArticulationKind::Staccato));
        converter.append_note(&note).unwrap();
    }
    let text = converter.tree.str_of(converter.top);
    assert_eq!(text.matches("stemLeftBeamCount = #1").count(), 2, "{text}");
    assert_eq!(text.matches("stemRightBeamCount = #1").count(), 2);
    assert_in_order(
        &text,
        &[
            "Stem.direction = #UP",
            "[",
            "Stem.direction = #DOWN",
            "d' 8",
            r"\staccato",
            "e' 8",
            "]",
            r"\staccato",
        ],
    );
}

#[test]
fn a_final_beamed_chord_closes_the_group_and_keeps_its_marks() {
    use crate::expressions::{ArpeggioType, Fermata};
    let mut part = Stream::with_kind(StreamKind::Part);
    for (at, names, beam) in [
        (0.0, ["C4", "E4"], Beam::Start),
        (0.5, ["B3", "D4"], Beam::Continue),
        (1.0, ["D4", "F4"], Beam::Continue),
    ] {
        let mut chord = Chord::new(names.map(quarter).to_vec());
        chord.set_duration(Duration::from_type(DurationType::Eighth));
        let mut beams = Beams::new();
        beams.beams_mut().push(beam);
        chord.set_beams(beams);
        if at == 1.0 {
            chord.expressions_mut().extend([
                Expression::Arpeggio(ArpeggioType::Normal),
                Expression::Fermata(Fermata::new()),
            ]);
        }
        part.insert(at, chord);
    }
    let text = written(&part);
    assert_in_order(
        &text,
        &[
            "c'",
            "e'",
            "8",
            "[",
            "b",
            "d'",
            "8",
            "d'",
            "f'",
            "8",
            "]",
            r"\arpeggio",
            r"\fermata",
        ],
    );
    assert_eq!(text.matches('[').count(), 1);
    assert_eq!(text.matches(']').count(), 1);
}

#[test]
fn only_normal_arpeggios_emit_the_plain_arpeggio_command() {
    use crate::expressions::ArpeggioType;
    let marks = [Expression::Arpeggio(ArpeggioType::NonArpeggio)];
    assert!(post_events(None, &marks).is_empty());
}

#[test]
fn partial_beams_add_only_to_the_side_of_the_hook() {
    for (hook, left, right) in [(Beam::BackwardHook, 2, 1), (Beam::ForwardHook, 1, 2)] {
        let mut beams = Beams::new();
        beams.beams_mut().extend([Beam::Continue, hook]);
        let mut converter = Converter::new();
        converter.beam_code(&beams).unwrap();
        let text = converter.tree.str_of(converter.top);
        assert_in_order(
            &text,
            &[
                &format!(r"\set stemLeftBeamCount = #{left}"),
                &format!(r"\set stemRightBeamCount = #{right}"),
            ],
        );
    }
}

#[test]
fn hooks_on_sixteenths_share_one_pair_of_beam_brackets() {
    let mut converter = Converter::new();
    for (name, levels) in [
        ("C4", [Beam::Start, Beam::ForwardHook]),
        ("D4", [Beam::Stop, Beam::BackwardHook]),
    ] {
        let mut beams = Beams::new();
        beams.beams_mut().extend(levels);
        let mut note = Note::from_name(name)
            .unwrap()
            .with_duration(Duration::from_type(DurationType::Sixteenth));
        note.set_beams(beams);
        converter.append_note(&note).unwrap();
    }
    let text = converter.tree.str_of(converter.top);
    assert_in_order(
        &text,
        &[
            r"\set stemRightBeamCount = #2",
            "c' 16 [",
            r"\set stemLeftBeamCount = #2",
            "d' 16 ]",
        ],
    );
    assert_eq!(text.matches('[').count(), 1);
    assert_eq!(text.matches(']').count(), 1);
}

#[test]
fn staccato_variants_emit_one_distinct_mark_on_notes_and_chords() {
    use crate::articulations::{Articulation, ArticulationKind};
    for kind in [ArticulationKind::Spiccato, ArticulationKind::Staccatissimo] {
        let mut converter = Converter::new();
        let mut note = quarter("C4");
        note.articulations_mut().push(Articulation::of_kind(kind));
        let mut chord = Chord::new(vec![quarter("D4"), quarter("F4")]);
        chord.set_duration(Duration::quarter());
        chord
            .articulations_mut()
            .extend([kind, ArticulationKind::Staccato].map(Articulation::of_kind));
        converter.append_note(&note).unwrap();
        converter.append_chord(&chord, chord.duration()).unwrap();
        let text = converter.tree.str_of(converter.top);
        let mark = if kind == ArticulationKind::Staccatissimo {
            r"\staccatissimo"
        } else {
            r"\staccato"
        };
        assert_in_order(&text, &["c' 4", mark, "d'", "f'", mark]);
        assert_eq!(text.matches(r"\staccat").count(), 2);
    }
}

#[test]
fn staccato_preserves_explicit_placement_on_notes_and_chords() {
    use crate::articulations::{Articulation, ArticulationKind};
    let mut converter = Converter::new();
    let mut note = quarter("C4");
    let mut dot = Articulation::of_kind(ArticulationKind::Staccato);
    dot.set_placement(Some("above".into()));
    note.articulations_mut().push(dot.clone());
    let mut chord = Chord::new(vec![quarter("D5"), quarter("F5")]);
    chord.set_duration(Duration::quarter());
    dot.set_placement(Some("below".into()));
    chord.articulations_mut().push(dot);
    converter.append_note(&note).unwrap();
    converter.append_chord(&chord, chord.duration()).unwrap();
    assert_in_order(
        &converter.tree.str_of(converter.top),
        &[r"^\staccato", r"_\staccato"],
    );
}

#[test]
fn staccato_in_spacer_groups_is_portable_without_changing_voice_style() {
    use crate::articulations::{Articulation, ArticulationKind};
    for (hidden, placed, expected) in [
        (true, None, true),
        (false, None, false),
        (true, Some("below"), false),
    ] {
        let mut bar = Stream::with_kind(StreamKind::Measure);
        let mut voice = Stream::with_kind(StreamKind::Voice);
        let mut note = quarter("C4");
        let mut dot = Articulation::of_kind(ArticulationKind::Staccato);
        dot.set_placement(placed.map(String::from));
        note.articulations_mut().push(dot);
        voice.insert(0., note);
        let mut spare = Stream::with_kind(StreamKind::Voice);
        let mut rest = Rest::new(Duration::quarter());
        rest.set_hidden(hidden);
        spare.insert(0., rest);
        bar.insert(0., voice);
        bar.insert(0., spare);
        let text = written(&bar);
        assert!(text.contains(r"\voiceOne") && text.contains(r"\voiceTwo"));
        assert_eq!(
            text.contains(r"-\tweak direction #ly:script-interface::calc-direction \staccato"),
            expected,
            "{text}"
        );
        assert_eq!(text.contains(r"_\staccato"), placed.is_some());
    }
}

#[test]
fn staccato_on_a_chord_keeps_polyphonic_direction_for_real_or_cross_staff_siblings() {
    use crate::articulations::{Articulation, ArticulationKind};
    for (real, incoming) in [(false, false), (true, false), (false, true)] {
        let mut bar = Stream::with_kind(StreamKind::Measure);
        bar.receives_cross_staff_notes = incoming;
        let mut voice = Stream::with_kind(StreamKind::Voice);
        let mut chord = Chord::new(vec![quarter("C4"), quarter("E4")]);
        chord.set_duration(Duration::quarter());
        chord
            .articulations_mut()
            .push(Articulation::of_kind(ArticulationKind::Staccato));
        voice.insert(0., chord);
        let mut spare = Stream::with_kind(StreamKind::Voice);
        let mut rest = Rest::new(Duration::quarter());
        rest.set_hidden(true);
        spare.insert(0., rest);
        if real {
            spare.insert(1., quarter("G3"));
        }
        bar.insert(0., voice);
        bar.insert(0., spare);
        let text = written(&bar);
        assert!(text.contains(r"\staccato"));
        assert_eq!(
            text.contains("calc-direction"),
            !real && !incoming,
            "{text}"
        );
    }
}
