use super::*;

#[test]
#[ignore = "requires the pinned models and the prepared real-page reference"]
fn real_page_detections_match_reference_runner() {
    let models = PathBuf::from(std::env::var_os("OSSIA_COPISTERIA_MODELS").expect("model path"));
    let data = std::fs::read(fixture("copista-page-f32.bin")).unwrap();
    let reference: serde_json::Value =
        serde_json::from_slice(&std::fs::read(fixture("copista-page-ref.json")).unwrap()).unwrap();
    let pixels: Vec<f32> = data
        .as_chunks::<4>()
        .0
        .iter()
        .map(|v| f32::from_le_bytes(*v))
        .collect();
    let width = reference["width"].as_u64().unwrap() as usize;
    let height = reference["height"].as_u64().unwrap() as usize;
    let scale = reference["scale"].as_f64().unwrap();
    let gray = std::fs::read(fixture("copista-page-gray.bin")).unwrap();
    let ref_unframed = std::fs::read(fixture("copista-page-unframed.bin")).unwrap();
    assert_eq!(unframe_page(&gray, 593, 792).unwrap(), ref_unframed);
    let ref_mask = std::fs::read(fixture("copista-page-mask.bin")).unwrap();
    let mask = ink_mask(&gray, 593, 792).unwrap();
    assert_eq!(mask.data, ref_mask);
    let ref_runs: serde_json::Value =
        serde_json::from_slice(&std::fs::read(fixture("copista-inkrun.json")).unwrap()).unwrap();
    for row in ref_runs.as_array().unwrap() {
        let v = row.as_array().unwrap();
        assert!(
            (ink_run(
                &mask,
                v[0].as_f64().unwrap(),
                v[1].as_f64().unwrap(),
                v[2].as_f64().unwrap(),
                2
            ) - v[3].as_f64().unwrap())
            .abs()
                < 1e-8
        );
    }
    let expected_staves: serde_json::Value =
        serde_json::from_slice(&std::fs::read(fixture("copista-staves-ref.json")).unwrap())
            .unwrap();
    let staves = find_staves(&gray, 593, 792).unwrap();
    let reference_lines = expected_staves["lines"].as_array().unwrap();
    assert_eq!(staves.lines.len(), reference_lines.len());
    for (line, expected) in staves.lines.iter().zip(reference_lines) {
        assert!((line.y - expected["y"].as_f64().unwrap()).abs() < 1e-8);
        assert_eq!(line.x0, expected["x0"].as_u64().unwrap() as usize);
        assert_eq!(line.x1, expected["x1"].as_u64().unwrap() as usize);
    }
    let expected_groups = expected_staves["staves"].as_array().unwrap();
    assert_eq!(staves.staves.len(), expected_groups.len());
    for (staff, expected) in staves.staves.iter().zip(expected_groups) {
        assert!((staff.top - expected["top"].as_f64().unwrap()).abs() < 1e-8);
        assert!((staff.bottom - expected["bottom"].as_f64().unwrap()).abs() < 1e-8);
    }
    let prepared = prepare_gray(&gray, 593, 792, 2048).unwrap();
    assert_eq!((prepared.width, prepared.height), (width, height));
    assert_eq!(prepared.pixels, pixels);
    let actual = SymbolDetector::load(&models)
        .unwrap()
        .detect(&pixels, width, height, scale)
        .unwrap();
    assert_detections_match(&actual, reference["detections"].as_array().unwrap());
    let adaptive: serde_json::Value =
        serde_json::from_slice(&std::fs::read(fixture("copista-page-adaptive.json")).unwrap())
            .unwrap();
    let (detected, size) = SymbolDetector::load(&models)
        .unwrap()
        .detect_page(&gray, 593, 792)
        .unwrap();
    assert_eq!(size, adaptive["imgsz"].as_u64().unwrap() as usize);
    assert_detections_match(&detected, adaptive["detections"].as_array().unwrap());
    let meta = ModelMetadata::load(&models).unwrap();
    let mut merged = merge_detections(&detected, &meta).unwrap();
    let expected_merge: serde_json::Value =
        serde_json::from_slice(&std::fs::read(fixture("copista-page-merge.json")).unwrap())
            .unwrap();
    let expected_merge = expected_merge.as_array().unwrap();
    assert_eq!(merged.len(), expected_merge.len());
    let mut used = vec![false; expected_merge.len()];
    let mut mapping = Vec::new();
    for item in &merged {
        let found = expected_merge
            .iter()
            .enumerate()
            .position(|(i, e)| {
                !used[i]
                    && Some(e["cls"].as_str().unwrap()) == meta.class(item.class_id)
                    && (item.probability - e["p"].as_f64().unwrap()).abs() < 0.002
                    && item
                        .bounds
                        .iter()
                        .zip(e["box"].as_array().unwrap())
                        .all(|(a, b)| (a - b.as_f64().unwrap()).abs() < 0.15)
            })
            .unwrap_or_else(|| panic!("unmatched merged symbol {item:?}"));
        used[found] = true;
        mapping.push(found);
        assert_eq!(
            serde_json::to_value(&item.attributes).unwrap(),
            expected_merge[found]["attrs"]
        );
    }
    let box_expected: serde_json::Value =
        serde_json::from_slice(&std::fs::read(fixture("copista-box-staves.json")).unwrap())
            .unwrap();
    let mut actual_staves = box_staves(&merged, &meta).unwrap();
    let expected_staves = box_expected.as_array().unwrap();
    assert_eq!(actual_staves.len(), expected_staves.len());
    for (staff, expected) in actual_staves.iter().zip(expected_staves) {
        for (actual, key) in [
            (staff.top, "y0"),
            (staff.bottom, "y1"),
            (staff.left, "x0"),
            (staff.right, "x1"),
            (staff.spacing, "sp"),
        ] {
            assert!(
                (actual - expected[key].as_f64().unwrap()).abs() < 0.16,
                "staff {key}"
            );
        }
        let expected_bars = expected["bars"].as_array().unwrap();
        assert_eq!(staff.bars.len(), expected_bars.len());
        for (index, expected_bar) in staff.bars.iter().zip(expected_bars) {
            let e = &expected_merge[expected_bar.as_u64().unwrap() as usize]["box"];
            for (actual, expected) in merged[*index].bounds.iter().zip(e.as_array().unwrap()) {
                assert!((actual - expected.as_f64().unwrap()).abs() < 0.16);
            }
        }
    }
    assign_staff(&mut merged, &actual_staves, &meta).unwrap();
    let assignment: serde_json::Value =
        serde_json::from_slice(&std::fs::read(fixture("copista-assignment.json")).unwrap())
            .unwrap();
    let assignment = assignment.as_array().unwrap();
    for (symbol, index) in merged.iter().zip(mapping.iter().copied()) {
        let expected = &assignment[index];
        let staff = expected["staff"].as_i64().unwrap();
        let bar = expected["bar"].as_i64().unwrap();
        assert_eq!(
            symbol.staff.map(|n| n as i64).unwrap_or(-1),
            staff,
            "{:?}",
            symbol.bounds
        );
        assert_eq!(
            symbol.bar.map(|n| n as i64).unwrap_or(-1),
            bar,
            "{:?}",
            symbol.bounds
        );
    }
    fill_box_gaps(&mut merged, &mut actual_staves, &meta).unwrap();
    snap_box_bars(&mut merged, &mut actual_staves, &meta).unwrap();
    let expected_gaps: serde_json::Value =
        serde_json::from_slice(&std::fs::read(fixture("copista-gap-reference.json")).unwrap())
            .unwrap();
    assert_eq!(
        merged.len(),
        expected_gaps["symbols"].as_u64().unwrap() as usize
    );
    for (staff, expected) in actual_staves
        .iter()
        .zip(expected_gaps["staves"].as_array().unwrap())
    {
        let bars = expected["bars"].as_array().unwrap();
        assert_eq!(staff.bars.len(), bars.len());
        for (index, expected) in staff.bars.iter().zip(bars) {
            let actual = &merged[*index];
            assert_eq!(actual.synthetic, expected["synthetic"].as_bool().unwrap());
            for (a, b) in actual
                .bounds
                .iter()
                .zip(expected["box"].as_array().unwrap())
            {
                assert!((a - b.as_f64().unwrap()).abs() < 0.16);
            }
        }
    }
    let expected_links: serde_json::Value =
        serde_json::from_slice(&std::fs::read(fixture("copista-links-ref.json")).unwrap()).unwrap();
    let probabilities = system_link_probabilities(&merged, &actual_staves, &meta).unwrap();
    for (actual, expected) in probabilities
        .iter()
        .zip(expected_links["probabilities"].as_array().unwrap())
    {
        assert!((actual - expected.as_f64().unwrap()).abs() < 0.002);
    }
    let mut links = decode_system_links(&probabilities).unwrap();
    assert_eq!(
        serde_json::to_value(&links).unwrap(),
        expected_links["links"]
    );
    correct_system_links(
        &mut links,
        &merged,
        &actual_staves,
        &mask,
        &ref_unframed,
        &meta,
    )
    .unwrap();
    let expected_correction: serde_json::Value =
        serde_json::from_slice(&std::fs::read(fixture("copista-corrected-links.json")).unwrap())
            .unwrap();
    assert_eq!(
        serde_json::to_value(links).unwrap(),
        expected_correction["links"]
    );
    let systems =
        build_box_systems(&mut merged, &mut actual_staves, &mask, &ref_unframed, &meta).unwrap();
    let system_ref: serde_json::Value =
        serde_json::from_slice(&std::fs::read(fixture("copista-systems-ref.json")).unwrap())
            .unwrap();
    let expected_systems = system_ref["systems"].as_array().unwrap();
    assert_eq!(systems.len(), expected_systems.len());
    for (system, expected) in systems.iter().zip(expected_systems) {
        assert_eq!(
            serde_json::to_value(&system.staves).unwrap(),
            expected["staves"]
        );
        assert_eq!(
            serde_json::to_value(&system.columns).unwrap(),
            expected["columns"]
        );
    }
    assert_eq!(merged.len(), system_ref["count"].as_u64().unwrap() as usize);
    for (staff, expected) in actual_staves
        .iter()
        .zip(system_ref["staves"].as_array().unwrap())
    {
        let bars = expected["bars"].as_array().unwrap();
        assert_eq!(staff.bars.len(), bars.len());
        for (index, ref_bar) in staff.bars.iter().zip(bars) {
            let actual = &merged[*index];
            assert_eq!(actual.synthetic, ref_bar["synthetic"].as_bool().unwrap());
            for (a, b) in actual.bounds.iter().zip(ref_bar["box"].as_array().unwrap()) {
                assert!((a - b.as_f64().unwrap()).abs() < 0.16);
            }
        }
    }
    assign_staff(&mut merged, &actual_staves, &meta).unwrap();
    let assigned = system_ref["assigned"].as_array().unwrap();
    for (symbol, index) in merged.iter().zip(mapping.iter().copied()) {
        let reference = &assigned[index];
        assert_eq!(
            symbol.staff.map(|v| v as i64).unwrap_or(-1),
            reference["staff"].as_i64().unwrap(),
            "staff {:?}",
            symbol.bounds
        );
        assert_eq!(
            symbol.bar.map(|v| v as i64).unwrap_or(-1),
            reference["bar"].as_i64().unwrap(),
            "bar {:?}",
            symbol.bounds
        );
    }
    let batch = page_features(&merged, &actual_staves, &systems, &meta).unwrap();
    let reference: serde_json::Value =
        serde_json::from_slice(&std::fs::read(fixture("copista-features-ref.json")).unwrap())
            .unwrap();
    let items = reference["items"].as_array().unwrap();
    assert_eq!(batch.symbols.len(), items.len());
    let mut used = vec![false; items.len()];
    for (row, index) in batch.symbols.iter().copied().enumerate() {
        let symbol = &merged[index];
        let found = items
            .iter()
            .enumerate()
            .position(|(i, v)| {
                !used[i]
                    && meta.class(symbol.class_id) == v["cls"].as_str()
                    && symbol
                        .bounds
                        .iter()
                        .zip(v["box"].as_array().unwrap())
                        .all(|(a, b)| (a - b.as_f64().unwrap()).abs() < 0.16)
                    && batch.input.system[row] as i64 == reference["sys"][i].as_i64().unwrap()
                    && batch.input.column[row] as i64 == reference["col"][i].as_i64().unwrap()
            })
            .unwrap_or_else(|| panic!("unmatched token {symbol:?}"));
        used[found] = true;
        macro_rules! scalar {
            ($field:ident,$name:literal) => {
                assert!(
                    (f64::from(batch.input.$field[row])
                        - reference[$name][found].as_f64().unwrap())
                    .abs()
                        < 0.001,
                    "{} row {}",
                    $name,
                    row
                );
            };
        }
        macro_rules! array {
            ($field:ident,$name:literal,$n:expr) => {
                for j in 0..$n {
                    assert!(
                        (f64::from(batch.input.$field[row * $n + j])
                            - reference[$name][found * $n + j].as_f64().unwrap())
                        .abs()
                            < 0.001,
                        "{} row {} col {}",
                        $name,
                        row,
                        j
                    );
                }
            };
        }
        scalar!(family, "fam");
        scalar!(probability, "p");
        scalar!(staff_position, "staffpos");
        scalar!(staff_count, "nstaves");
        scalar!(position_value, "pos_v");
        scalar!(position_probability, "pos_p");
        array!(class_ids, "cls_ids", 3);
        array!(class_probabilities, "cls_p", 3);
        array!(geometry, "geo", 13);
        array!(dots, "dots_p", 4);
        array!(voice, "voice_p", 4);
        array!(grace, "grace_p", 3);
        array!(stem, "stem_p", 3);
    }
    let readings =
        read_context(&mut Evidence::load(&models).unwrap(), &batch, systems.len()).unwrap();
    assert_eq!(readings.len(), batch.symbols.len());
    assert_eq!(readings[&batch.symbols[0]]["cls"].len(), 270);
    let readings = interpret_context(&merged, &readings, &meta).unwrap();
    let expected: serde_json::Value =
        serde_json::from_slice(&std::fs::read(fixture("copista-read-ref.json")).unwrap()).unwrap();
    assert_eq!(expected["ink"], false);
    let tokens = expected["tokens"].as_array().unwrap();
    assert_eq!(readings.len(), tokens.len());
    let mut used = vec![false; tokens.len()];
    for (&index, reading) in &readings {
        let symbol = &merged[index];
        let found = tokens
            .iter()
            .enumerate()
            .position(|(i, v)| {
                !used[i]
                    && meta.class(symbol.class_id) == v["cls"].as_str()
                    && symbol.staff.map(|v| v as i64).unwrap_or(-1) == v["staff"].as_i64().unwrap()
                    && symbol.bar.map(|v| v as i64).unwrap_or(-1) == v["bar"].as_i64().unwrap()
                    && symbol
                        .bounds
                        .iter()
                        .zip(v["box"].as_array().unwrap())
                        .all(|(a, b)| (a - b.as_f64().unwrap()).abs() < 0.16)
            })
            .unwrap_or_else(|| panic!("unmatched interpreted symbol {symbol:?}"));
        used[found] = true;
        let expected = &tokens[found]["reading"];
        assert!((reading.real - expected["real"]["p"].as_f64().unwrap()).abs() < 0.002);
        for (name, head) in &reading.heads {
            assert_eq!(
                head.value, expected[name]["v"],
                "head {name} symbol {index}"
            );
            assert!(
                (head.probability - expected[name]["p"].as_f64().unwrap()).abs() < 0.002,
                "head {name} symbol {index}"
            );
        }
        for (value, name) in [
            (reading.chord, "chord"),
            (reading.tie, "tie"),
            (reading.onset, "onset"),
            (reading.onset_probability, "onset_p"),
        ] {
            if let Some(v) = value {
                assert!(
                    (v - expected[name].as_f64().unwrap()).abs() < 0.002,
                    "{name} symbol {index}"
                );
            }
        }
        for (values, name) in [
            (&reading.time_probabilities, "time_p"),
            (&reading.onset_beats, "onset_beat_p"),
            (&reading.onset_fractions, "onset_frac_p"),
            (&reading.tuplets, "tup_p"),
        ] {
            if !values.is_empty() {
                let target = expected[name].as_array().unwrap();
                assert_eq!(values.len(), target.len());
                for (a, b) in values.iter().zip(target) {
                    assert!(
                        (a - b.as_f64().unwrap()).abs() < 0.002,
                        "{name} symbol {index}"
                    );
                }
            }
        }
    }
    let event_ref: serde_json::Value =
        serde_json::from_slice(&std::fs::read(fixture("copista-events-ref.json")).unwrap())
            .unwrap();
    for sample in event_ref.as_array().unwrap() {
        let staff = sample["staff"].as_u64().unwrap() as usize;
        let bar = sample["bar"].as_u64().unwrap() as usize;
        let state = BarState {
            staff,
            bar,
            clef: sample["clef"].as_str().unwrap(),
            key: 0,
            spacing: actual_staves[staff].spacing,
        };
        let actual = bar_events(&merged, &readings, &meta, state).unwrap();
        let expected = sample["events"].as_array().unwrap();
        assert_eq!(actual.len(), expected.len(), "staff {staff} bar {bar}");
        for (a, b) in actual.iter().zip(expected) {
            assert!(
                merged[a.symbol]
                    .bounds
                    .iter()
                    .zip(b["box"].as_array().unwrap())
                    .all(|(x, y)| (x - y.as_f64().unwrap()).abs() < 0.16)
            );
            let kind = match a.kind {
                EventKind::Note => "note",
                EventKind::Rest => "rest",
                EventKind::MeasureRest => "mrest",
            };
            assert_eq!(kind, b["kind"].as_str().unwrap());
            assert_eq!(a.note_type, b["typ"].as_str().unwrap());
            assert_eq!(u64::from(a.dots), b["dots"].as_u64().unwrap());
            assert_eq!(u64::from(a.voice), b["voice"].as_u64().unwrap());
            assert_eq!(a.chord, b["chord"].as_bool().unwrap());
            assert_eq!(a.grace, b["grace"].as_str().unwrap());
            assert_eq!(a.tuplet, b["tup"].as_str().unwrap());
            assert_eq!(a.tie, b["tie"].as_bool().unwrap());
            assert_eq!(
                a.accidental.as_deref().unwrap_or(""),
                b["accidental"].as_str().unwrap()
            );
            if a.kind == EventKind::Note {
                assert_eq!(a.step.unwrap().to_string(), b["step"].as_str().unwrap());
                assert_eq!(i64::from(a.octave.unwrap()), b["octave"].as_i64().unwrap());
                assert_eq!(i64::from(a.alter), b["alter"].as_i64().unwrap());
            }
        }
    }
}

fn assert_detections_match(actual: &[Detection], expected: &[serde_json::Value]) {
    assert_eq!(actual.len(), expected.len());
    let mut matched = vec![false; expected.len()];
    for actual in actual {
        let found = expected
            .iter()
            .enumerate()
            .position(|(i, expected)| {
                !matched[i]
                    && actual.class_id == expected["id"].as_u64().unwrap() as usize
                    && (actual.score - expected["score"].as_f64().unwrap() as f32).abs() <= 0.001
                    && actual
                        .bounds
                        .iter()
                        .zip(expected["bounds"].as_array().unwrap())
                        .all(|(a, b)| (a - b.as_f64().unwrap()).abs() <= 0.15)
            })
            .unwrap_or_else(|| panic!("unmatched detection: {actual:?}"));
        matched[found] = true;
    }
}
