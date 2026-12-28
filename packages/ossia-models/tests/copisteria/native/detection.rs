use super::*;

#[test]
fn page_preparation_matches_reference_lanczos_samples() {
    let page = prepare_gray(&[0, 50, 220, 255, 100, 20], 3, 2, 32).unwrap();
    assert_eq!((page.width, page.height), (32, 32));
    let indices = [0, 1, 10, 15, 16, 20, 31, 32, 100, 320, 640, 672, 700, 1023];
    let expected = [0, 0, 0, 24, 50, 163, 255, 0, 0, 36, 204, 219, 48, 0];
    for (index, value) in indices.into_iter().zip(expected) {
        assert_eq!((page.pixels[index] * 255.0).round() as u8, value);
    }
}

#[test]
#[ignore = "requires the generated ink-layout reference"]
fn ink_shading_cleanup_matches_reference() {
    let directory = fixture("ink-synthetic");
    let source = std::fs::read(directory.join("gray.bin")).unwrap();
    let reference = std::fs::read(directory.join("clean.bin")).unwrap();
    let unframed = unframe_page(&source, 1157, 1637).unwrap();
    let actual = ossia_models::copisteria::clean_page(&unframed, 1157, 1637).unwrap();
    assert_eq!(actual.len(), reference.len());
    let mismatch = actual
        .iter()
        .zip(&reference)
        .filter(|(a, b)| a != b)
        .count();
    assert_eq!(mismatch, 0, "cleaned page pixels differ");
}

#[test]
fn local_maxima_are_sorted_and_ties_are_stable() {
    let map = Array {
        shape: vec![1, 1, 3, 4],
        values: vec![
            2.0, 0.0, -10.0, 1.0, 0.0, 0.0, -10.0, 0.0, 2.0, 0.0, -10.0, 1.0,
        ],
    };
    assert_eq!(
        objectness_peaks(&map, 3, 0.6).unwrap(),
        [(0, 0), (2, 0), (0, 3)]
    );
    assert!(objectness_peaks(&map, 3, f32::NAN).is_err());
}

#[test]
fn rhythm_matches_copisteria_reference_cases() {
    let reference: serde_json::Value =
        serde_json::from_str(include_str!("../fixtures/rhythm.json")).unwrap();
    for case in reference.as_array().unwrap() {
        let inputs = case["inputs"].as_array().unwrap();
        let samples = case["events"].as_array().unwrap();
        let array = |value: &serde_json::Value| {
            value
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_f64().unwrap())
                .collect()
        };
        let mut events: Vec<RhythmEvent> = inputs
            .iter()
            .map(|v| RhythmEvent {
                note_type: v["typ"].as_str().unwrap().into(),
                dots: v["dots"].as_u64().unwrap() as u8,
                tuplet: v["tup"].as_str().unwrap().into(),
                beat_probabilities: array(&v["dist"]["beat"]),
                fraction_probabilities: array(&v["dist"]["frac"]),
                tuplet_probabilities: Some(array(&v["dist"]["tup"])),
                onset: None,
                onset_probability: 0.0,
            })
            .collect();
        let score = decode_rhythm(
            &mut events,
            case["strict"].as_bool().unwrap(),
            Some(case["len"].as_u64().unwrap() as usize * 48),
        )
        .unwrap()
        .unwrap();
        assert!((score - case["score"].as_f64().unwrap()).abs() < 1e-9);
        for (actual, expected) in events.iter().zip(samples) {
            assert_eq!(actual.onset, expected["onset"].as_f64());
            assert_eq!(actual.tuplet, expected["tup"].as_str().unwrap());
        }
    }
}

#[test]
#[ignore = "requires the pinned Copisteria ONNX models"]
fn detector_runs_on_cpu_and_validates_candidates() {
    let path = PathBuf::from(std::env::var_os("OSSIA_COPISTERIA_MODELS").expect("model path"));
    let mut detector = Detector::load(&path).unwrap();
    let page = vec![1.0; 640 * 512];
    let features = detector.features(&page, 512, 640).unwrap();
    assert_eq!(features.features.shape, [1, 192, 160, 128]);
    let output = detector.verify(&features, &[10, 30], &[20, 40]).unwrap();
    assert_eq!(output.classes.shape, [1, 2, 271]);
    assert_eq!(output.attributes.shape, [1, 2, 71]);
    assert!(detector.verify(&features, &[160], &[0]).is_err());
    assert!(detector.features(&page, 511, 640).is_err());
}

#[test]
#[ignore = "requires the pinned Copisteria ONNX models"]
fn detected_staff_matches_reference_onnx_runner() {
    let path = PathBuf::from(std::env::var_os("OSSIA_COPISTERIA_MODELS").expect("model path"));
    let mut detector = SymbolDetector::load(&path).unwrap();
    let mut page = vec![1.0; 640 * 512];
    for y in [100, 110, 120, 130, 140] {
        for x in 40..470 {
            page[y * 512 + x] = 0.0;
        }
    }
    let found = detector.detect(&page, 512, 640, 1.0).unwrap();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].class_id, 132);
    assert!((found[0].score - 0.610).abs() < 0.002);
    for (actual, reference) in found[0].bounds.iter().zip([50.3, 101.0, 458.6, 138.8]) {
        assert!((actual - reference).abs() < 0.15);
    }
}

#[test]
#[ignore = "requires the pinned Copisteria ONNX models"]
fn evidence_runs_on_cpu_with_dynamic_sequence_lengths() {
    let path = PathBuf::from(std::env::var_os("OSSIA_COPISTERIA_MODELS").expect("model path"));
    let mut evidence = Evidence::load(&path).unwrap();
    for n in [3, 17] {
        let input = EvidenceInput {
            family: vec![0; n],
            class_ids: vec![0; n * 3],
            class_probabilities: vec![1.0 / 3.0; n * 3],
            probability: vec![0.5; n],
            geometry: vec![0.0; n * 13],
            staff_position: vec![0; n],
            staff_count: vec![1; n],
            system: vec![0; n],
            column: (0..n as i32).collect(),
            position_value: vec![0; n],
            position_probability: vec![0.5; n],
            dots: vec![0.25; n * 4],
            voice: vec![0.25; n * 4],
            grace: vec![1.0 / 3.0; n * 3],
            stem: vec![1.0 / 3.0; n * 3],
            class_mask: vec![0; n],
            attribute_mask: vec![0; n],
            padding: vec![false; n],
        };
        let output = evidence.infer(input).unwrap();
        assert_eq!(output["cls"].shape, [1, n, 270]);
        assert_eq!(output["onset_beat"].shape, [1, n, 16]);
    }
}
