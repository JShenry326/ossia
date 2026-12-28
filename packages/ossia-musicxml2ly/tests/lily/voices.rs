use super::*;

#[test]
fn lyric_verses_align_with_attacks_skipping_rests_and_tied_continuations() {
    use crate::notation::{Lyric, Tie};
    let mut line = Stream::with_kind(StreamKind::Voice);
    let mut first = Note::from_name("C4")
        .unwrap()
        .with_duration(Duration::quarter());
    first.set_tie(Some(Tie::new(TieType::Start)));
    let mut last = first.clone();
    last.set_tie(Some(Tie::new(TieType::Stop)));
    first.lyrics_mut().push(Lyric::new("one"));
    line.insert(line.end_offset(), first);
    line.insert(line.end_offset(), last);
    line.insert(line.end_offset(), Rest::new(Duration::quarter()));
    let mut next = Note::from_name("E4")
        .unwrap()
        .with_duration(Duration::quarter());
    let mut second = Lyric::new("two");
    second.set_number(2);
    next.lyrics_mut().push(second);
    line.insert(line.end_offset(), next);
    let verses = stream_lyrics(&line);
    assert_eq!(verses.len(), 2);
    for ((number, lyrics), (expected, syllables)) in
        verses.iter().zip([(1, ["one", ""]), (2, ["", "two"])])
    {
        assert_eq!(*number, expected);
        assert_eq!(
            lyrics
                .iter()
                .map(|l| l.map(Lyric::text).unwrap_or_default())
                .collect::<Vec<_>>(),
            syllables
        );
    }
}

#[test]
fn lyric_gaps_preserve_an_unfinished_word_until_the_end_syllable() {
    use crate::notation::Lyric;

    let mut converter = Converter::new();
    let mut lyric = Lyric::new("mu");
    lyric.set_syllabic(Syllabic::Begin);
    assert_eq!(converter.lyric_text(Some(&lyric)), r#""mu" --"#);
    assert_eq!(converter.lyric_text(None).trim(), "_");
    assert!(converter.in_word);
    let mut end = Lyric::new("sic");
    end.set_syllabic(Syllabic::End);
    assert_eq!(converter.lyric_text(Some(&end)), r#""sic""#);
    assert!(!converter.in_word);
}

#[test]
fn voices_keep_independent_gaps_and_share_one_printed_dynamic() {
    use crate::dynamics::Dynamic;
    let mut measure = Stream::with_kind(StreamKind::Measure);
    let mut upper = Stream::with_kind(StreamKind::Voice);
    upper.set_id(Some("upper".into()));
    upper.insert(0.0, quarter("G4"));
    upper.insert(1.0, quarter("A4"));
    let mut lower = Stream::with_kind(StreamKind::Voice);
    lower.set_id(Some("lower".into()));
    lower.insert(0.0, Rest::new(Duration::quarter()));
    lower.insert(1.0, quarter("D4"));
    lower.insert(3.0, quarter("E4"));
    measure.insert(0.0, upper);
    measure.insert(0.0, lower);
    measure.insert(0.0, Dynamic::new("molto forte"));
    measure.insert(1.0, Dynamic::new("mf"));

    let text = written(&measure);
    assert_in_order(
        &text,
        &[
            "ossia-voice-upper",
            r"\voiceOne",
            "g' 4",
            r"\once \omit DynamicText <>\mf",
            "a' 4",
            "ossia-voice-lower",
            r"\voiceTwo",
            "r 4",
            r"\once \omit DynamicText <>\mf",
            "d' 4",
            "s1*65536/262144",
            "e' 4",
            r"\new Voice",
            "s1*65536/262144",
            r"<>\mf",
        ],
    );
    assert!(!text.contains("molto forte"));
    assert_eq!(text.matches(r"<>\mf").count(), 3);
    assert_eq!(text.matches(r"\omit DynamicText").count(), 2);
}

#[test]
fn a_single_named_voice_resets_polyphonic_rest_placement() {
    let mut voice = Stream::with_kind(StreamKind::Voice);
    voice.set_id(Some("solo".into()));
    voice.insert(0.0, quarter("F4"));
    let mut measure = Stream::with_kind(StreamKind::Measure);
    measure.insert(0.0, voice);
    let text = written(&measure);
    assert_in_order(
        &text,
        &[
            "ossia-voice-solo",
            r"\oneVoice",
            r"\revert Rest.staff-position",
            "f' 4",
        ],
    );
    assert!(!text.contains(r"\voiceOne"));

    measure.insert(0.0, TimeSignature::common());
    let with_meter = written(&measure);
    assert_in_order(
        &with_meter,
        &[
            "ossia-voice-solo",
            r"\oneVoice",
            r"\revert NoteColumn.horizontal-shift",
            "f' 4",
        ],
    );
}

#[test]
fn clef_and_key_changes_use_the_metadata_voice_at_their_written_offsets() {
    use crate::key::KeySignature;
    let mut measure = Stream::with_kind(StreamKind::Measure);
    measure.insert(0.0, Clef::from_string("G2", 0).unwrap());
    measure.insert(0.0, KeySignature::new(-2));
    measure.insert(0.0, TimeSignature::common());
    measure.insert(0.0, quarter("C4"));
    measure.insert(1.0, Clef::from_string("F4", 0).unwrap());
    measure.insert(1.0, KeySignature::new(1).try_as_key("minor").unwrap());
    measure.insert(1.0, quarter("E3"));
    let text = written(&measure);
    assert_in_order(
        &text,
        &[
            "c' 4",
            "e 4",
            r"\new Voice",
            r#"\clef "treble""#,
            r"\key bes \major",
            r"\time 4/4",
            "s1*65536/262144",
            r#"\clef "bass""#,
            r"\key e \minor",
        ],
    );
    assert_eq!(text.matches(r"\clef").count(), 2);
}

#[test]
fn braces_group_only_adjacent_staves_with_shared_barlines() {
    use crate::stream::{BarTogether, StaffGroup};
    for (indices, barlines, expected) in [
        (vec![0, 1], BarTogether::Yes, 1),
        (vec![0, 2], BarTogether::Yes, 0),
        (vec![0, 1], BarTogether::No, 0),
    ] {
        let mut score = Stream::with_kind(StreamKind::Score);
        for name in ["C5", "C3", "G4"] {
            let mut part = Stream::with_kind(StreamKind::Part);
            part.insert(0.0, quarter(name));
            score.insert(0.0, part);
        }
        let mut group = StaffGroup::new(indices);
        group.set_symbol(Some("brace")).unwrap();
        group.set_bar_together(Some(barlines));
        score.add_staff_group(group);
        let text = written(&score);
        assert_eq!(text.matches(r"\new PianoStaff").count(), expected, "{text}");
        assert_eq!(text.matches(r"\new Staff ").count(), 3);
        if expected == 1 {
            assert_in_order(&text, &[r"\new PianoStaff", "c'' 4", "c 4", ">>", "g' 4"]);
        }
    }
}

#[test]
fn attached_lyrics_keep_separate_verses_and_skip_missing_chord_syllables() {
    use crate::notation::Lyric;
    let mut first = quarter("C4");
    let mut sung = Lyric::new("sun");
    sung.set_syllabic(Syllabic::Begin);
    first.lyrics_mut().push(sung);
    let mut other = Lyric::new("day");
    other.set_number(2);
    first.lyrics_mut().push(other);
    let mut second = quarter("F4");
    let mut end = Lyric::new("rise");
    end.set_syllabic(Syllabic::End);
    second.lyrics_mut().push(end);
    let mut chord = Chord::new(vec![second, quarter("A4")]);
    chord.set_duration(Duration::quarter());
    let mut part = Stream::with_kind(StreamKind::Part);
    part.insert(0.0, first);
    part.insert(1.0, chord);
    let text = written(&part);
    assert_eq!(
        text.matches(r"\set ignoreMelismata = ##t").count(),
        2,
        "{text}"
    );
    assert_in_order(&text, &[r#""sun" --"#, r#""rise""#, r#""day""#, "_"]);
}

#[test]
fn split_rests_keep_their_position_when_only_upper_voices_rest() {
    let mut measure = Stream::with_kind(StreamKind::Measure);
    for id in ["one", "two", "three"] {
        let mut voice = Stream::with_kind(StreamKind::Voice);
        voice.set_id(Some(id.into()));
        if id == "two" {
            let mut hidden = Rest::new(Duration::new(1.25).unwrap());
            hidden.set_hidden(true);
            voice.insert(0.0, hidden);
        } else {
            voice.insert(0.0, Rest::new(Duration::new(1.25).unwrap()));
        }
        measure.insert(0.0, voice);
    }
    let text = written(&measure);
    let positions: Vec<_> = text
        .split(r"\once \override Rest.staff-position = ")
        .skip(1)
        .map(|suffix| suffix.split_whitespace().next().unwrap())
        .collect();
    assert_eq!(positions.len(), 4, "{text}");
    assert_eq!(positions[0], positions[1]);
    assert_eq!(positions[2], positions[3]);
    assert_ne!(positions[0], positions[2]);
    assert_eq!(text.matches("Rest.direction = #DOWN").count(), 1);
    assert_in_order(
        &text,
        &[
            r"\voiceOne",
            "r 4",
            "r 16",
            r"\voiceTwo",
            "s 4 s 16",
            r"\voiceThree",
            "Rest.direction = #DOWN",
            "r 4",
            "r 16",
        ],
    );
}

#[test]
fn unpitched_attacks_leave_a_gap_in_the_lyric_line() {
    use crate::notation::Lyric;
    let mut voice = Stream::with_kind(StreamKind::Voice);
    voice.insert(
        0.0,
        StreamElement::Unpitched(crate::percussion::Unpitched::new()),
    );
    let mut sung = quarter("C4");
    sung.lyrics_mut().push(Lyric::new("sing"));
    voice.insert(1.0, sung);
    let verses = stream_lyrics(&voice);
    assert_eq!(verses.len(), 1);
    assert_eq!(
        verses[0]
            .1
            .iter()
            .map(|l| l.map(Lyric::text))
            .collect::<Vec<_>>(),
        [None, Some("sing".to_string())]
    );
}

#[test]
fn polyphonic_rests_clear_sounding_chord_tones_according_to_glyph_height() {
    for (kind, position) in [
        (DurationType::Half, 6),
        (DurationType::Quarter, 12),
        (DurationType::ThirtySecond, 16),
        (DurationType::SixtyFourth, 18),
        (DurationType::HundredTwentyEighth, 20),
        (DurationType::TwoHundredFiftySixth, 24),
    ] {
        let mut measure = Stream::with_kind(StreamKind::Measure);
        let mut rests = Stream::with_kind(StreamKind::Voice);
        rests.insert(0.0, Rest::new(Duration::from_type(kind)));
        let mut middle = Stream::with_kind(StreamKind::Voice);
        middle.insert(0.0, quarter("B4"));
        middle.insert(1.0, quarter("G5"));
        let mut harmony = Stream::with_kind(StreamKind::Voice);
        let mut chord = Chord::new(vec![quarter("G4"), quarter("D5")]);
        chord.set_duration(Duration::quarter());
        harmony.insert(0.0, chord);
        for voice in [rests, middle, harmony] {
            measure.insert(0.0, voice);
        }
        let text = written(&measure);
        let actual = text
            .split_once("Rest.staff-position = #")
            .unwrap()
            .1
            .split_whitespace()
            .next()
            .unwrap();
        assert_eq!(actual, position.to_string(), "{kind:?}: {text}");
    }
}

#[test]
fn fifth_and_sixth_voices_reuse_stem_directions_with_extra_horizontal_space() {
    let mut measure = Stream::with_kind(StreamKind::Measure);
    for pitch in ["B4", "A4", "G4", "F4", "E4", "D4"] {
        let mut voice = Stream::with_kind(StreamKind::Voice);
        voice.insert(0.0, quarter(pitch));
        measure.insert(0.0, voice);
    }
    assert_in_order(
        &written(&measure),
        &[
            r"\voiceFour",
            "f' 4",
            r"\voiceOne",
            "NoteColumn.horizontal-shift = #2",
            "e' 4",
            r"\voiceTwo",
            "NoteColumn.horizontal-shift = #2",
            "d' 4",
        ],
    );
}
