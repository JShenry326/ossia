use super::{order::MidiOrder, plan};
use crate::{SvgPage, build_index, build_layout};

#[test]
fn identical_attacks_in_the_tail_cannot_prove_an_unfolded_performance() {
    let source = r"music = { \repeat volta 2 { c'4 } c'4 } \score { \new Staff \music }";
    let index = build_index(source);
    let heads = source
        .match_indices("c'4")
        .enumerate()
        .map(|(i, (start, _))| {
            format!(
                r#"<g data-ossia-kind="NoteHead" data-ossia-id="n{i}" data-ossia-staff="0"
            data-ossia-source="{start}:{}" data-ossia-note="60,{i},4,0,1"
            data-ossia-timing="{i},4,1,4" data-ossia-bounds="10 10 12 12"/>"#,
                start + 3
            )
        })
        .collect::<String>();
    let svg = format!(r#"<svg viewBox="0 0 100 60">{heads}</svg>"#);
    let layout = build_layout(&index, &[SvgPage { page: 1, svg: &svg }]).unwrap();
    assert!(plan(&index, &layout, 480, 1440, MidiOrder::Unfolded).is_some());
    assert!(plan(&index, &layout, 480, 960, MidiOrder::Unfolded).is_none());
}

#[test]
fn ending_brackets_on_one_staff_require_matching_first_passes() {
    let upper = r"\repeat volta 2 { c'4 } \alternative { \volta 1 { d'4 } \volta 2 { e'4 } }";
    let lower = r"\repeat volta 2 { c4 d4 } e4";
    for (first, second, compatible) in [
        (upper, lower, true),
        (lower, upper, true),
        (upper, r"\repeat volta 2 { c4 } d4 e4", false),
        (upper, r"\repeat volta 3 { c4 d4 } e4", false),
    ] {
        let source =
            format!(r"\score {{ << \new Staff {{ {first} }} \new Staff {{ {second} }} >> }}");
        let index = build_index(&source);
        let mut svg = String::from(r#"<svg viewBox="0 0 100 60">"#);
        for (i, token) in ["c'4", "d'4", "e'4", "c4", "d4", "e4"].iter().enumerate() {
            let start = source.find(token).unwrap();
            let beat = i % 3;
            svg.push_str(&format!(
                r#"<g data-ossia-kind="NoteHead" data-ossia-id="n{i}" data-ossia-staff="{}"
                data-ossia-source="{start}:{}" data-ossia-note="60,{beat},4,0,1"
                data-ossia-timing="{beat},4,1,4" data-ossia-bounds="10 10 12 12"/>"#,
                i / 3,
                start + token.len()
            ));
        }
        svg.push_str("</svg>");
        let layout = build_layout(&index, &[SvgPage { page: 1, svg: &svg }]).unwrap();
        for (mode, end) in [(MidiOrder::Folded, 1440), (MidiOrder::Unfolded, 1920)] {
            let plan = plan(&index, &layout, 480, end, mode);
            assert_eq!(plan.is_some(), compatible, "{source}");
            if let Some(plan) = plan {
                let order = plan.bar_order(&[0, 480, 960]).unwrap();
                assert_eq!(
                    order.iter().map(|v| v.bar).collect::<Vec<_>>(),
                    [0, 1, 0, 2]
                );
                assert_eq!(
                    order.iter().map(|v| v.passes[0].pass).collect::<Vec<_>>(),
                    [1, 1, 2, 2]
                );
                assert!(plan.bar_order(&[0, 960]).is_none());
            }
        }
    }
}

fn fragment_staff(label: &str, first: &str, count: u32) -> String {
    let fragment = |music: &str| {
        format!(
            r#"<< {{ \context Voice = "ossia-voice-{label}" {{ {music} }} }} \new Voice {{ }} >>"#
        )
    };
    let a = fragment(first);
    let b = fragment("d'1");
    let c = fragment("e'1");
    let start = if count == 1 {
        format!(r#"{a} \bar "|""#)
    } else {
        format!(r"\repeat volta {count} {{ {a} }}")
    };
    format!(r#"\new Staff {{ {start} {b} \bar "|" {c} \bar "|." }}"#)
}

fn visits(staves: &[String]) -> Option<Vec<usize>> {
    use crate::playback::MeasureTime;
    let source = format!(r"\score {{ << {} >> }}", staves.join(" "));
    let index = build_index(&source);
    assert_eq!(index.max_measures, 3);
    let mut svg = String::from(r#"<svg viewBox="0 0 100 60">"#);
    let mut beat = 0;
    for (i, token) in crate::tokenize(&source)
        .iter()
        .filter(|t| t.kind == crate::TokenKind::Note)
        .enumerate()
    {
        if i % 3 == 0 {
            beat = 0;
        }
        let len = if token.raw.ends_with('2') { 2 } else { 4 };
        svg.push_str(&format!(r#"<g data-ossia-kind="NoteHead" data-ossia-id="n{i}" data-ossia-staff="{}" data-ossia-source="{}:{}" data-ossia-note="60,{beat},4,0,1" data-ossia-timing="{beat},4,{len},4" data-ossia-bounds="10 10 12 12"/>"#,i/3, token.byte_start,token.byte_end));
        beat += len;
    }
    svg.push_str("</svg>");
    let layout = build_layout(&index, &[SvgPage { page: 1, svg: &svg }]).unwrap();
    let times = (0..3)
        .map(|i| MeasureTime {
            start_tick: i * 384,
            end_tick: (i + 1) * 384,
            measure: i as u32 + 1,
            signature: 0,
            start_seconds: i as f64 * 2.,
            end_seconds: (i + 1) as f64 * 2.,
        })
        .collect::<Vec<_>>();
    super::segmented(&index, &layout, &times, 96)
        .map(|order| order.into_iter().map(|v| v.bar).collect())
}

#[test]
fn ordinary_and_fragmented_staves_share_verified_repeats() {
    let regular = r"\new Staff { \repeat volta 2 { g1 } a1 | b1 }".to_owned();
    let fragments = fragment_staff("a", "c'1", 2);
    for pair in [[regular.clone(), fragments.clone()], [fragments, regular]] {
        assert_eq!(visits(&pair), Some(vec![0, 0, 1, 2]));
    }
}

#[test]
fn each_repeat_needs_a_timed_declaration() {
    let short = fragment_staff("short", "c'2", 2);
    let full = fragment_staff("full", "c'1", 2);
    assert_eq!(
        visits(&[short.clone(), fragment_staff("other", "c'1", 1)]),
        None
    );
    assert_eq!(
        visits(&[short.clone(), fragment_staff("other", "c'2", 2)]),
        None
    );
    assert_eq!(
        visits(&[short.clone(), full.clone()]),
        Some(vec![0, 0, 1, 2])
    );
    assert_eq!(visits(&[full, short]), Some(vec![0, 0, 1, 2]));
}

#[test]
fn repeat_counts_must_agree_even_when_one_voice_is_short() {
    for first in ["c'1", "c'2"] {
        assert_eq!(
            visits(&[fragment_staff("a", first, 3), fragment_staff("b", "c'1", 2)]),
            None
        );
    }
    assert_eq!(
        visits(&[fragment_staff("a", "c'1", 3)]),
        Some(vec![0, 0, 0, 1, 2])
    );
}

#[test]
fn competing_boundaries_and_excessive_counts_are_rejected() {
    let fragments = fragment_staff("a", "c'1", 2);
    for ordinary in [
        r"\new Staff { \repeat volta 2 { g1 | a1 } b1 }",
        r"\new Staff { \repeat volta 3 { g1 } a1 | b1 }",
        r"\new Staff { \repeat volta 2 { g2 } a1 | b1 }",
    ] {
        assert_eq!(visits(&[fragments.clone(), ordinary.to_owned()]), None);
    }
    assert_eq!(visits(&[fragment_staff("large", "c'1", 65537)]), None);
}

#[test]
fn adjacent_repeats_require_independent_boundary_evidence() {
    let first = fragment_staff("first", "c'1", 2);
    let second = r#"\new Staff {
      << { \context Voice = "ossia-voice-second" { c'2 } } \new Voice {} >> \bar "|"
      \repeat volta 2 { << { \context Voice = "ossia-voice-second" { d'1 } } \new Voice {} >> }
      << { \context Voice = "ossia-voice-second" { e'1 } } \new Voice {} >> \bar "|."
    }"#;
    assert_eq!(visits(&[first.clone(), second.to_owned()]), None);
    assert_eq!(
        visits(&[first, second.replace("c'2", "c'1")]),
        Some(vec![0, 0, 1, 1, 2])
    );
}

#[test]
fn spacers_fill_both_edges_only_when_the_printed_clock_matches() {
    let source = r"{ s8 <c' e'>4 r4 \skip 8*3 }";
    let syntax = super::Syntax::new(source);
    let chord = source.find("c'").unwrap();
    let rest = source.find("r4").unwrap();
    let original = super::Events::from([(chord, 48..144), (rest, 144..240)]);
    let mut events = original.clone();
    super::add_spacers(&mut events, &syntax.tokens, 96, 384).unwrap();
    assert_eq!(events[&source.find("s8").unwrap()], 0..48);
    assert_eq!(events[&source.find(r"\skip").unwrap()], 240..384);
    for end in [383, 385] {
        assert!(super::add_spacers(&mut original.clone(), &syntax.tokens, 96, end).is_none());
    }
    for wrong in [None, Some(47..144), Some(48..145)] {
        let mut events = original.clone();
        events.remove(&chord);
        if let Some(range) = wrong {
            events.insert(chord, range);
        }
        assert!(super::add_spacers(&mut events, &syntax.tokens, 96, 384).is_none());
    }
}
