use super::*;

#[test]
fn overlapping_intervals_share_only_free_voices() {
    let measure = parse_measure(
        r#"<measure>
            <attributes><divisions>1</divisions></attributes>
            <note><rest/><duration>4</duration><voice>1</voice></note>
            <backup><duration>4</duration></backup>
            <note><rest/><duration>2</duration><voice>1</voice></note>
            <backup><duration>1</duration></backup>
            <note><rest/><duration>1</duration><voice>1</voice></note>
            <note><rest/><duration>2</duration><voice>1</voice></note>
            <backup><duration>4</duration></backup>
            <note><rest/><duration>4</duration><voice>2</voice></note>
        </measure>"#,
    )
    .unwrap();
    let (stream, _) = build_measure(measure);
    let voices = measure_voices(&stream);
    assert_eq!(voices.len(), 4);
    assert_eq!(voices[0].id(), Some("1"));
    assert_eq!(voices[1].id(), Some("2"));
    let ids: std::collections::HashSet<_> = voices.iter().map(|voice| voice.id()).collect();
    assert_eq!(ids.len(), 4);
    for voice in voices {
        assert!(
            voice
                .events()
                .windows(2)
                .all(|pair| pair[0].offset() + pair[0].element().quarter_length()
                    <= pair[1].offset())
        );
    }
}

#[test]
fn a_continuing_line_stays_together_when_the_original_voice_becomes_free() {
    let measure = parse_measure(
        r#"<measure>
            <attributes><divisions>1</divisions></attributes>
            <note><rest/><duration>2</duration><voice>top</voice></note>
            <backup><duration>2</duration></backup>
            <note><rest/><duration>2</duration><voice>top</voice></note>
            <note><rest/><duration>1</duration><voice>top</voice></note>
            <backup><duration>3</duration></backup>
            <note><rest/><duration>3</duration><voice>top-parallel-1</voice></note>
        </measure>"#,
    )
    .unwrap();
    let (stream, _) = build_measure(measure);
    let voices = measure_voices(&stream);
    assert_eq!(voices.len(), 3);
    assert_eq!(voices[0].events().len(), 1);
    assert_eq!(voices[1].id(), Some("top-parallel-1"));
    assert_ne!(voices[2].id(), voices[1].id());
    assert_eq!(voices[2].events().len(), 2);
    assert_eq!(voices[2].events()[1].offset(), 2.0);
}

fn measure_voices(measure: &Stream) -> Vec<&Stream> {
    measure
        .events()
        .iter()
        .filter_map(|event| match event.element() {
            StreamElement::Stream(voice) if voice.kind() == StreamKind::Voice => {
                Some(voice.as_ref())
            }
            _ => None,
        })
        .collect()
}
