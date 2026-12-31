use super::*;

#[test]
fn unpaired_repeat_start_prints_a_barline_without_opening_a_volta() {
    let mut measure = Stream::with_kind(StreamKind::Measure);
    measure.set_left_barline(Some(crate::bar::Barline::repeat(
        RepeatDirection::Start,
        None,
    )));
    measure.insert(0.0, Rest::new(Duration::from_type(DurationType::Whole)));
    let text = written(&measure);
    assert!(text.contains(r#"\bar ".|:""#));
    assert!(!text.contains(r"\repeat"));
}

#[test]
fn implicit_repeat_start_and_numbered_endings_form_one_volta_group() {
    use crate::bar::{Barline, Ending};

    let mut part = Stream::with_kind(StreamKind::Part);
    for (index, pitch) in ["C4", "D4", "E4"].into_iter().enumerate() {
        let mut measure = Stream::with_kind(StreamKind::Measure);
        measure.insert(
            0.0,
            Note::from_name(pitch)
                .unwrap()
                .with_duration(Duration::from_type(DurationType::Whole)),
        );
        if index == 1 {
            measure.set_right_barline(Some(Barline::repeat(RepeatDirection::End, Some(3))));
            measure.set_ending(Some(Ending::new(vec![1, 2], true, true)));
        } else if index == 2 {
            measure.set_ending(Some(Ending::new(vec![3], true, true)));
        }
        part.insert(4.0 * index as f64, StreamElement::Stream(Box::new(measure)));
    }

    let text = written(&part);
    assert_eq!(text.matches(r"\repeat").count(), 1);
    assert_eq!(text.matches(r"\alternative").count(), 1);
    assert_in_order(
        &text,
        &[
            r"\repeat volta 3",
            "c' 1",
            r"\alternative",
            r"\volta #'(1 2)",
            "d' 1",
            r"\volta 3",
            "e' 1",
        ],
    );
}

#[test]
fn closing_a_measure_emits_its_explicit_barline_only_once() {
    for (kind, sign) in [
        (BarlineType::Regular, "|"),
        (BarlineType::Dotted, ";"),
        (BarlineType::Heavy, "."),
        (BarlineType::HeavyLight, ".|"),
        (BarlineType::HeavyHeavy, ".."),
        (BarlineType::Tick, "'"),
        (BarlineType::Short, ","),
        (BarlineType::Double, "||"),
        (BarlineType::Final, "|."),
        (BarlineType::Dashed, "!"),
        (BarlineType::None, ""),
    ] {
        let mut measure = Stream::with_kind(StreamKind::Measure);
        let mut bar = crate::bar::Barline::default();
        bar.set_bar_type(kind);
        measure.set_right_barline(Some(bar));
        let mut converter = Converter::new();
        converter.current_measure = Some(&measure);
        let bar = converter.close_measure().unwrap();
        assert!(
            converter
                .tree
                .str_of(bar)
                .contains(&format!(r#"\bar "{sign}""#))
        );
        assert!(converter.close_measure().is_none());
    }
}

#[test]
fn triplet_closes_before_the_next_regular_note() {
    use crate::duration::{Tuplet, TupletType};

    let mut notes = Vec::new();
    for boundary in [Some(TupletType::Start), None, Some(TupletType::Stop)] {
        let mut tuplet = Tuplet::new(3, 2, DurationType::Eighth, 0);
        tuplet.set_tuplet_type(boundary);
        let mut duration = Duration::from_type(DurationType::Eighth);
        duration.set_tuplets(vec![tuplet]);
        let note = Note::from_name("C4").unwrap().with_duration(duration);
        notes.push(StreamElement::Note(note));
    }
    let next = Note::from_name("D4")
        .unwrap()
        .with_duration(Duration::quarter());
    notes.push(StreamElement::Note(next));
    let mut converter = Converter::new();
    for note in &notes {
        converter.append_element(note).unwrap();
    }
    let text = converter.tree.str_of(converter.top);
    assert_eq!(
        text.split_whitespace().collect::<Vec<_>>(),
        [
            r"\tuplet", "3/2", "{", "c'", "8", "c'", "8", "c'", "8", "}", "d'", "4"
        ]
    );
}

#[test]
fn pickup_uses_the_actual_span_even_when_it_is_shorter_than_a_thirty_second() {
    for (length, written) in [(0.5, r"\partial 32*4"), (1.0 / 12.0, r"\partial 1*1/48")] {
        let mut measure = Stream::with_kind(StreamKind::Measure);
        measure.set_padding_left(3.0 - length);
        measure.insert(0.0, Rest::new(Duration::new(length).unwrap()));
        let mut converter = Converter::new();
        let partial = converter.padding(&measure).unwrap().unwrap();
        assert_eq!(converter.tree.str_of(partial).trim(), written);
        measure.set_padding_left(0.0);
        assert!(converter.padding(&measure).unwrap().is_none());
    }
}

#[test]
fn a_complex_forward_is_one_exact_spacer_without_a_visible_rest_or_tie() {
    let mut rest = Rest::new(Duration::new(1.25).unwrap());
    rest.set_hidden(true);
    let mut converter = Converter::new();
    converter.append_rest(&rest).unwrap();
    let text = converter.tree.str_of(converter.top);
    let tokens = text.split_whitespace().collect::<Vec<_>>();
    assert_eq!(tokens.len(), 2);
    assert_eq!(tokens[0], "s");
    let ratio = tokens[1].strip_prefix("1*").unwrap();
    let (n, d) = ratio.split_once('/').unwrap();
    assert_eq!(
        n.parse::<u32>().unwrap() * 16,
        d.parse::<u32>().unwrap() * 5
    );
}

#[test]
fn leaving_free_meter_restores_the_signature_before_the_new_tempo() {
    let mut free = TimeSignature::common();
    free.set_symbol(Some("senza:".into()));
    let mut tempo = MetronomeMark::default();
    tempo.set_number(108.0);
    let mut converter = Converter::new();
    for element in [
        free.into(),
        TimeSignature::new(3, 4).unwrap().into(),
        tempo.into(),
    ] {
        converter
            .append_owned(element, &Default::default())
            .unwrap();
    }
    let text = converter.tree.str_of(converter.top);
    assert_in_order(
        &text,
        &[
            r"\cadenzaOn",
            r"\cadenzaOff",
            r"\undo \omit Staff.TimeSignature",
            r"\time 3/4",
            r"\tempo 4 = 108",
        ],
    );
}

#[test]
fn overfull_bar_uses_the_longest_staff_and_restores_the_printed_meter() {
    let upper = metered_part(&[4.0, 5.0, 4.0], 4);
    let lower = metered_part(&[4.0, 4.0, 4.0], 4);
    let mut converter = Converter::new();
    converter
        .prepare_irregular_measures(&[&upper, &lower])
        .unwrap();
    let plan = |measure: &Stream| {
        converter
            .irregular_measures
            .get(&(measure as *const Stream as usize))
            .map(|(m, p)| (m.as_deref(), *p))
    };
    for (part, padding) in [(&upper, 0.0), (&lower, 1.0)] {
        let bars = part.measures();
        assert_eq!(plan(bars[0]), None);
        assert_eq!(plan(bars[1]), Some((Some("5/4"), padding)));
        assert_eq!(plan(bars[2]), Some((Some("4/4"), 0.0)));
    }
}

#[test]
fn timing_overrides_leave_opening_meter_and_polymeter_intact() {
    for (first, second) in [
        (metered_part(&[5.0, 4.0], 4), metered_part(&[4.0, 4.0], 4)),
        (metered_part(&[4.0, 5.0], 4), metered_part(&[3.0, 3.0], 3)),
    ] {
        let mut converter = Converter::new();
        converter
            .prepare_irregular_measures(&[&first, &second])
            .unwrap();
        assert!(converter.irregular_measures.is_empty());
    }
}

#[test]
fn unmarked_triplet_scales_the_written_duration_exactly_once() {
    use crate::duration::Tuplet;
    let mut duration = Duration::from_type(DurationType::Eighth);
    duration.set_tuplets(vec![Tuplet::new(3, 2, DurationType::Eighth, 0)]);
    let mut converter = Converter::new();
    converter
        .append_note(&Note::from_name("A4").unwrap().with_duration(duration))
        .unwrap();
    let text = converter.tree.str_of(converter.top);
    assert_eq!(text.split_whitespace().collect::<Vec<_>>(), ["a'", "8*2/3"]);
}

#[test]
fn an_unfinished_alternative_does_not_swallow_the_repeat_end() {
    use crate::bar::{Barline, Ending};
    for (interrupted, last) in [
        (false, None),
        (false, Some(Ending::new(vec![2], true, false))),
        (true, Some(Ending::new(vec![2], true, true))),
    ] {
        let mut part = Stream::with_kind(StreamKind::Part);
        let mut start = Stream::with_kind(StreamKind::Measure);
        start.insert(0.0, quarter("C4"));
        let mut first = Stream::with_kind(StreamKind::Measure);
        first.insert(0.0, quarter("D4"));
        if interrupted {
            start.set_ending(Some(Ending::new(vec![1], true, false)));
        }
        first.set_ending(Some(Ending::new(vec![1], !interrupted, true)));
        first.set_right_barline(Some(Barline::repeat(RepeatDirection::End, None)));
        let mut next = Stream::with_kind(StreamKind::Measure);
        next.insert(0.0, quarter("E4"));
        next.set_ending(last);
        part.insert(0.0, start);
        if interrupted {
            let mut gap = Stream::with_kind(StreamKind::Measure);
            gap.insert(0.0, quarter("G4"));
            part.insert(1.0, gap);
        }
        part.insert(part.end_offset(), first);
        part.insert(part.end_offset(), next);
        let text = written(&part);
        assert!(!text.contains(r"\alternative"));
        assert_in_order(&text, &[r"\repeat volta 2", "c' 4", "d' 4", "}", "e' 4"]);
    }
}

#[test]
fn an_unclosed_tuplet_reports_a_notation_error_when_finishing_the_score() {
    use crate::duration::{Tuplet, TupletType};
    let mut tuplet = Tuplet::new(3, 2, DurationType::Eighth, 0);
    tuplet.set_tuplet_type(Some(TupletType::Start));
    let mut duration = Duration::from_type(DurationType::Eighth);
    duration.set_tuplets(vec![tuplet]);
    let mut part = Stream::with_kind(StreamKind::Part);
    part.insert(0.0, Note::from_name("C4").unwrap().with_duration(duration));
    let mut score = Stream::with_kind(StreamKind::Score);
    score.insert(0.0, part);
    let error = to_lilypond_with_layout(score, false).unwrap_err();
    assert!(
        matches!(error, Error::Notation(message) if message.contains("tuplet opened and never closed"))
    );
}

#[test]
fn fractional_skips_convert_quarter_lengths_to_whole_note_multipliers() {
    assert_eq!(scaled_duration(1.0 / 3.0).unwrap(), "1*1/12");
    assert_eq!(scaled_duration(5.0 / 7.0).unwrap(), "1*5/28");
    assert!(scaled_duration(FloatType::NAN).is_err());
}

#[test]
fn timing_changes_are_abandoned_for_misaligned_or_unrepresentable_bars() {
    let upper = metered_part(&[4.0, 5.0, 4.0], 4);
    let mut renumbered = metered_part(&[4.0, 4.0], 4);
    let mut last = Stream::with_kind(StreamKind::Measure);
    last.set_number(4);
    last.insert(0.0, Rest::new(Duration::new(4.0).unwrap()));
    renumbered.insert(8.0, last);
    for lower in [
        renumbered,
        metered_part(&[4.0, 4.0], 4),
        metered_part(&[4.0, 16.0 / 3.0, 4.0], 4),
    ] {
        let mut converter = Converter::new();
        converter
            .prepare_irregular_measures(&[&upper, &lower])
            .unwrap();
        assert!(converter.irregular_measures.is_empty());
    }
}

#[test]
fn complete_peer_anchors_short_bars_without_changing_the_meter() {
    let full = metered_part(&[3.0, 3.0, 3.0, 3.0], 3);
    let short = metered_part(&[3.0, 1.5, 2.0, 3.0], 3);
    let mut converter = Converter::new();
    converter
        .prepare_irregular_measures(&[&full, &short])
        .unwrap();
    for (bar, gap) in [(1, 1.5), (2, 1.0)] {
        let key = short.measures()[bar] as *const Stream as usize;
        assert_eq!(converter.irregular_measures.get(&key), Some(&(None, gap)));
    }
}

#[test]
fn short_bar_can_share_the_restored_meter_after_an_overfull_bar() {
    let upper = metered_part(&[4.0, 5.0, 4.0], 4);
    let lower = metered_part(&[4.0, 4.0, 3.5], 4);
    let mut converter = Converter::new();
    assert!(
        converter
            .prepare_irregular_measures(&[&upper, &lower])
            .unwrap()
    );
    let key = lower.measures()[2] as *const Stream as usize;
    assert_eq!(
        converter.irregular_measures.get(&key),
        Some(&(Some("4/4".into()), 0.5))
    );
}

#[test]
fn no_inferred_padding_for_opening_or_unconfirmed_short_bars() {
    for (a, b) in [
        ([1.0, 3.0], [3.0, 3.0]),
        ([3.0, 1.0], [3.0, 2.0]),
        ([3.0, 1.0], [3.0, 1.0]),
    ] {
        let upper = metered_part(&a, 3);
        let lower = metered_part(&b, 3);
        let mut converter = Converter::new();
        converter
            .prepare_irregular_measures(&[&upper, &lower])
            .unwrap();
        assert!(converter.irregular_measures.is_empty());
    }
}

#[test]
fn a_complete_bar_does_not_resync_parts_after_an_ambiguous_pickup() {
    let upper = metered_part(&[1.0, 3.0, 3.0], 3);
    let lower = metered_part(&[2.0, 2.0, 3.0], 3);
    let mut converter = Converter::new();
    converter
        .prepare_irregular_measures(&[&upper, &lower])
        .unwrap();
    assert!(converter.irregular_measures.is_empty());
}

#[test]
fn unrelated_fragments_do_not_establish_a_common_bar_grid() {
    let upper = metered_part(&[3.0, 3.0, 1.0, 3.0], 3);
    let lower = metered_part(&[3.0, 2.0, 2.0, 3.0], 3);
    let mut converter = Converter::new();
    converter
        .prepare_irregular_measures(&[&upper, &lower])
        .unwrap();
    assert!(converter.irregular_measures.is_empty());
}

#[test]
fn implicit_and_suffixed_fragments_do_not_claim_the_rest_of_a_bar() {
    for implicit in [true, false] {
        let upper = metered_part(&[3.0, 3.0, 3.0], 3);
        let mut lower = metered_part(&[3.0], 3);
        let mut fragment = Stream::with_kind(StreamKind::Measure);
        fragment.set_number(2);
        fragment.set_number_hidden(implicit);
        if !implicit {
            fragment.set_number_suffix(Some("a".into()));
        }
        fragment.insert(0.0, quarter("C4"));
        lower.insert(3.0, fragment);
        let mut last = Stream::with_kind(StreamKind::Measure);
        last.set_number(3);
        last.insert(0.0, Rest::new(Duration::new(3.0).unwrap()));
        lower.insert(4.0, last);
        let mut converter = Converter::new();
        assert!(
            !converter
                .prepare_irregular_measures(&[&upper, &lower])
                .unwrap()
        );
        assert!(converter.irregular_measures.is_empty());
    }
}
