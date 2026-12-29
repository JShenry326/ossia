use super::*;

#[test]
#[ignore = "requires the pinned models and a prepared real-page reference"]
fn page_recognizer_produces_parseable_draft_musicxml() {
    use ossia_models::copisteria::{PageRecognizer, ScoreAssembly, write_musicxml_draft};
    use quick_xml::{Reader, events::Event};
    let models = PathBuf::from(std::env::var_os("OSSIA_COPISTERIA_MODELS").expect("model path"));
    let gray = std::fs::read(fixture("page-1/gray.bin")).unwrap();
    let mut recognizer = PageRecognizer::load(&models).unwrap();
    let page = recognizer.recognize_page(&gray, 593, 792).unwrap();
    assert!(!page.ink_layout);
    assert_eq!(page.readings.len(), 668);
    let mut score = ScoreAssembly::default();
    score
        .append_page(
            &page.symbols,
            &page.staves,
            &page.systems,
            &page.readings,
            recognizer.metadata(),
        )
        .unwrap();
    let xml = write_musicxml_draft(&score).unwrap();
    let mut reader = Reader::from_str(&xml);
    let mut depth = 0usize;
    let mut notes = 0usize;
    loop {
        match reader.read_event().unwrap() {
            Event::Start(e) => {
                depth += 1;
                if e.name().0 == "note" {
                    notes += 1;
                }
            }
            Event::End(_) => depth = depth.checked_sub(1).unwrap(),
            Event::Eof => break,
            _ => {}
        }
    }
    assert_eq!(depth, 0);
    assert!(notes > 200);

    // Replace the opening bar on a second page with a measure-repeat sign.
    // This exercises previous-page event and rhythm evidence retention.
    let staff_index = 0;
    let bar = 0;
    let mut symbols = page.symbols.clone();
    let mut readings = page.readings.clone();
    let source = symbols
        .iter()
        .enumerate()
        .find_map(|(i, symbol)| {
            let class = readings.get(&i)?.heads.get("cls")?.value.as_str()?;
            (symbol.staff == Some(staff_index)
                && symbol.bar == Some(bar)
                && class.starts_with("note_"))
            .then_some(i)
        })
        .unwrap();
    let mut repeat_symbol = symbols[source].clone();
    repeat_symbol.class_id = recognizer.metadata().class_id("mRpt").unwrap();
    let mut repeat_reading = readings[&source].clone();
    repeat_reading.heads.get_mut("cls").unwrap().value = serde_json::json!("mRpt");
    repeat_reading.real = 1.0;
    for (i, symbol) in symbols.iter().enumerate() {
        if symbol.staff == Some(staff_index) && symbol.bar == Some(bar) {
            if let Some(reading) = readings.get_mut(&i) {
                let class = reading.heads["cls"].value.as_str().unwrap();
                if class.starts_with("note_")
                    || class.starts_with("rest_")
                    || class == "mRest"
                    || class == "multiRest"
                {
                    reading.real = 0.0;
                }
            }
        }
    }
    let repeat_id = symbols.len();
    symbols.push(repeat_symbol);
    readings.insert(repeat_id, repeat_reading);
    score
        .append_page(
            &symbols,
            &page.staves,
            &page.systems,
            &readings,
            recognizer.metadata(),
        )
        .unwrap();
    let repeat = score
        .parts
        .iter()
        .flat_map(|p| &p.measures)
        .flat_map(|m| &m.staves)
        .flatten()
        .find(|staff| staff.page == 1 && staff.annotations.repeat_bar)
        .unwrap();
    assert!(!repeat.events.is_empty());
    assert!(
        repeat
            .events
            .iter()
            .all(|event| event.copied && !event.tie && event.marks.is_empty())
    );
    assert!(repeat.events.iter().any(|event| {
        event
            .rhythm_evidence
            .as_ref()
            .is_some_and(|e| !e.beats.is_empty())
    }));
}

#[test]
#[ignore = "requires pinned ONNX models and the synthetic ink-layout reference"]
fn ink_staff_candidates_match_reference() {
    use ossia_models::copisteria::{clean_page, ink_staves, ink_staves_from};
    let directory = fixture("ink-synthetic");
    let models = PathBuf::from(std::env::var_os("OSSIA_COPISTERIA_MODELS").unwrap());
    let gray = std::fs::read(directory.join("gray.bin")).unwrap();
    let expected: serde_json::Value =
        serde_json::from_slice(&std::fs::read(directory.join("ink-reference.json")).unwrap())
            .unwrap();
    let mut detector = SymbolDetector::load(&models).unwrap();
    let (detected, _) = detector.detect_page(&gray, 1157, 1637).unwrap();
    let meta = ModelMetadata::load(&models).unwrap();
    let symbols = merge_detections(&detected, &meta).unwrap();
    let page = unframe_page(&gray, 1157, 1637).unwrap();
    let clean = clean_page(&page, 1157, 1637).unwrap();
    let candidates = [
        (
            "raw",
            ink_staves_from(&page, 1157, 1637, &symbols, &meta).unwrap(),
        ),
        (
            "cleaned",
            ink_staves_from(&clean, 1157, 1637, &symbols, &meta).unwrap(),
        ),
        (
            "selected",
            ink_staves(&page, 1157, 1637, &symbols, &meta).unwrap(),
        ),
    ];
    for (name, result) in candidates {
        let actual = result.unwrap();
        let expected = expected[name].as_array().unwrap();
        assert_eq!(actual.len(), expected.len(), "{name}");
        for (staff, reference) in actual.iter().zip(expected) {
            for (value, field) in [
                (staff.top, "top"),
                (staff.bottom, "bottom"),
                (staff.spacing, "spacing"),
                (staff.left, "left"),
                (staff.right, "right"),
            ] {
                assert!(
                    (value - reference[field].as_f64().unwrap()).abs() < 1e-7,
                    "{name} {field}: {value} != {}",
                    reference[field]
                );
            }
            assert_eq!(staff.line_left, reference["lineLeft"].as_f64(), "{name}");
            let bars = reference["bars"].as_array().unwrap();
            assert_eq!(staff.bars.len(), bars.len(), "{name}");
            for (index, expected_box) in staff.bars.iter().zip(bars) {
                assert!(
                    symbols[*index]
                        .bounds
                        .iter()
                        .zip(expected_box.as_array().unwrap())
                        .all(|(a, b)| (a - b.as_f64().unwrap()).abs() < 0.16),
                    "{name}"
                );
            }
        }
    }
    let reference: serde_json::Value =
        serde_json::from_slice(&std::fs::read(directory.join("reference.json")).unwrap()).unwrap();
    assert_eq!(reference["ink"], true);
    let ink_reference: serde_json::Value =
        serde_json::from_slice(&std::fs::read(directory.join("ink-reference.json")).unwrap())
            .unwrap();
    let mut forced_symbols = symbols.clone();
    let mut forced_staves = ink_staves(&page, 1157, 1637, &forced_symbols, &meta)
        .unwrap()
        .unwrap();
    let forced_mask = ink_mask(&page, 1157, 1637).unwrap();
    let cut = ink_reference["forcedX"].as_f64().unwrap();
    ossia_models::copisteria::segment_ink_system_with_cuts(
        &mut forced_symbols,
        &mut forced_staves,
        &[0, 1],
        &forced_mask,
        &meta,
        &[cut],
    )
    .unwrap();
    for (staff, expected) in forced_staves
        .iter()
        .take(2)
        .zip(ink_reference["forcedStaves"].as_array().unwrap())
    {
        let bars = expected["bars"].as_array().unwrap();
        assert_eq!(staff.bars.len(), bars.len(), "forced ink boundaries");
        for (index, expected_box) in staff.bars.iter().zip(bars) {
            assert!(
                forced_symbols[*index]
                    .bounds
                    .iter()
                    .zip(expected_box.as_array().unwrap())
                    .all(|(a, b)| (a - b.as_f64().unwrap()).abs() < 0.16),
                "forced ink measure {:?} vs {}",
                forced_symbols[*index].bounds,
                expected_box
            );
        }
    }
    let mut symbols = symbols;
    let mut staves = ink_staves(&page, 1157, 1637, &symbols, &meta)
        .unwrap()
        .unwrap();
    let mask = ink_mask(&page, 1157, 1637).unwrap();
    let systems =
        ossia_models::copisteria::build_ink_systems(&mut symbols, &mut staves, &mask, &page, &meta)
            .unwrap();
    let expected_systems = reference["layoutSystems"].as_array().unwrap();
    assert_eq!(systems.len(), expected_systems.len());
    for (system, expected) in systems.iter().zip(expected_systems) {
        assert_eq!(serde_json::json!(system.staves), expected["staves"]);
        assert_eq!(serde_json::json!(system.columns), expected["columns"]);
    }
    for (staff, expected) in staves
        .iter()
        .zip(reference["layoutStaves"].as_array().unwrap())
    {
        assert_eq!(
            staff.system,
            expected["system"].as_u64().map(|v| v as usize)
        );
        assert_eq!(
            staff.position,
            expected["position"].as_u64().map(|v| v as usize)
        );
        let bars = expected["bars"].as_array().unwrap();
        assert_eq!(staff.bars.len(), bars.len(), "staff {:?}", staff.top);
        for (index, expected) in staff.bars.iter().zip(bars) {
            assert_eq!(symbols[*index].synthetic, expected["synthetic"]);
            assert!(
                symbols[*index]
                    .bounds
                    .iter()
                    .zip(expected["box"].as_array().unwrap())
                    .all(|(a, b)| (a - b.as_f64().unwrap()).abs() < 0.16),
                "staff {:?}, actual {:?}, expected {}",
                staff.top,
                symbols[*index].bounds,
                expected["box"]
            );
        }
    }
    assign_staff(&mut symbols, &staves, &meta).unwrap();
    let batch = page_features(&symbols, &staves, &systems, &meta).unwrap();
    let outputs =
        read_context(&mut Evidence::load(&models).unwrap(), &batch, systems.len()).unwrap();
    let readings = interpret_context(&symbols, &outputs, &meta).unwrap();
    let expected = reference["tokens"].as_array().unwrap();
    assert_eq!(readings.len(), expected.len());
    let mut used = vec![false; expected.len()];
    for (index, reading) in readings {
        let symbol = &symbols[index];
        let found = expected
            .iter()
            .enumerate()
            .position(|(i, item)| {
                !used[i]
                    && meta.class(symbol.class_id) == item["cls"].as_str()
                    && symbol.staff.map(|v| v as i64).unwrap_or(-1)
                        == item["staff"].as_i64().unwrap()
                    && symbol.bar.map(|v| v as i64).unwrap_or(-1) == item["bar"].as_i64().unwrap()
                    && symbol
                        .bounds
                        .iter()
                        .zip(item["box"].as_array().unwrap())
                        .all(|(a, b)| (a - b.as_f64().unwrap()).abs() < 0.16)
            })
            .unwrap_or_else(|| panic!("unmatched ink token {:?}", symbol.bounds));
        used[found] = true;
        let expected = &expected[found]["reading"];
        assert!((reading.real - expected["real"]["p"].as_f64().unwrap()).abs() < 0.002);
        for (name, head) in reading.heads {
            assert_eq!(
                head.value, expected[&name]["v"],
                "ink {name} {:?}",
                symbol.bounds
            );
            assert!(
                (head.probability - expected[&name]["p"].as_f64().unwrap()).abs() < 0.002,
                "ink {name} {:?}",
                symbol.bounds
            );
        }
    }
}

#[test]
#[ignore = "requires pinned ONNX models and the synthetic ink-layout reference"]
fn page_recognizer_selects_ink_layout() {
    use ossia_models::copisteria::{PageRecognizer, ScoreAssembly, write_musicxml_draft};
    let models = PathBuf::from(std::env::var_os("OSSIA_COPISTERIA_MODELS").unwrap());
    let gray = std::fs::read(fixture("ink-synthetic/gray.bin")).unwrap();
    let mut recognizer = PageRecognizer::load(&models).unwrap();
    let page = recognizer.recognize_page(&gray, 1157, 1637).unwrap();
    assert!(page.ink_layout);
    assert_eq!(page.systems.len(), 3);
    assert_eq!(page.staves.len(), 6);
    assert_eq!(page.readings.len(), 139);
    let mut score = ScoreAssembly::default();
    score
        .append_page(
            &page.symbols,
            &page.staves,
            &page.systems,
            &page.readings,
            recognizer.metadata(),
        )
        .unwrap();
    let xml = write_musicxml_draft(&score).unwrap();
    assert!(xml.contains("<note>"));
    if let Some(path) = std::env::var_os("OSSIA_COPISTERIA_INK_DRAFT") {
        std::fs::write(PathBuf::from(path), xml).unwrap();
    }
}

#[test]
#[ignore = "requires pinned ONNX models and the original photo references"]
fn automatic_recognizer_processes_all_original_pages() {
    use ossia_models::copisteria::{PageRecognizer, ScoreAssembly, write_musicxml_draft};
    let models = PathBuf::from(std::env::var_os("OSSIA_COPISTERIA_MODELS").unwrap());
    let mut recognizer = PageRecognizer::load(&models).unwrap();
    let mut combined = ScoreAssembly::default();
    for number in 1..=3 {
        let directory = fixture(&format!("page-{number}"));
        let gray = std::fs::read(directory.join("gray.bin")).unwrap();
        let reference: serde_json::Value =
            serde_json::from_slice(&std::fs::read(directory.join("reference.json")).unwrap())
                .unwrap();
        let page = recognizer
            .recognize_page(
                &gray,
                reference["width"].as_u64().unwrap() as usize,
                reference["height"].as_u64().unwrap() as usize,
            )
            .unwrap();
        assert_eq!(page.ink_layout, reference["ink"]);
        assert_eq!(
            page.readings.len(),
            reference["tokens"].as_array().unwrap().len()
        );
        combined
            .append_page(
                &page.symbols,
                &page.staves,
                &page.systems,
                &page.readings,
                recognizer.metadata(),
            )
            .unwrap();
        let mut single = ScoreAssembly::default();
        single
            .append_page(
                &page.symbols,
                &page.staves,
                &page.systems,
                &page.readings,
                recognizer.metadata(),
            )
            .unwrap();
        let xml = write_musicxml_draft(&single).unwrap();
        if let Some(directory) = std::env::var_os("OSSIA_COPISTERIA_DRAFT_DIR") {
            std::fs::write(
                PathBuf::from(directory).join(format!(
                    "Rondo-MuzioClementi-original-{}.musicxml",
                    number - 1
                )),
                xml,
            )
            .unwrap();
        }
    }
    assert_eq!(combined.page_count, 3);
    assert!(combined.parts.iter().all(|part| {
        let pages: std::collections::BTreeSet<_> = part
            .measures
            .iter()
            .flat_map(|measure| &measure.staves)
            .flatten()
            .map(|staff| staff.page)
            .collect();
        pages == std::collections::BTreeSet::from([0, 1, 2])
    }));
    let xml = write_musicxml_draft(&combined).unwrap();
    assert!(xml.contains("<score-partwise version=\"4.0\">"));
}
