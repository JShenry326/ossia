use super::*;

#[test]
#[ignore = "requires the pinned models and additional real-page references"]
fn additional_real_pages_match_context_readings() {
    let models = PathBuf::from(std::env::var_os("OSSIA_COPISTERIA_MODELS").expect("model path"));
    let mut combined_score = ossia_models::copisteria::ScoreAssembly::default();
    for page_name in ["page-1", "page-2", "page-3"] {
        let dir = fixture(page_name);
        let gray = std::fs::read(dir.join("gray.bin")).unwrap();
        let reference: serde_json::Value =
            serde_json::from_slice(&std::fs::read(dir.join("reference.json")).unwrap()).unwrap();
        assert_eq!(reference["ink"], false, "fixture requires box layout");
        let width = reference["width"].as_u64().unwrap() as usize;
        let height = reference["height"].as_u64().unwrap() as usize;
        let (detected, size) = SymbolDetector::load(&models)
            .unwrap()
            .detect_page(&gray, width, height)
            .unwrap();
        assert_eq!(
            size,
            reference["detectorSize"].as_u64().unwrap() as usize,
            "{page_name}"
        );
        let meta = ModelMetadata::load(&models).unwrap();
        let mut symbols = merge_detections(&detected, &meta).unwrap();
        let mut staves = box_staves(&symbols, &meta).unwrap();
        fill_box_gaps(&mut symbols, &mut staves, &meta).unwrap();
        snap_box_bars(&mut symbols, &mut staves, &meta).unwrap();
        let unframed = unframe_page(&gray, width, height).unwrap();
        let mask = ink_mask(&unframed, width, height).unwrap();
        let systems =
            build_box_systems(&mut symbols, &mut staves, &mask, &unframed, &meta).unwrap();
        assign_staff(&mut symbols, &staves, &meta).unwrap();
        assert_eq!(
            staves.len(),
            reference["staves"].as_u64().unwrap() as usize,
            "{page_name}"
        );
        assert_eq!(
            systems.len(),
            reference["systems"].as_u64().unwrap() as usize,
            "{page_name}"
        );
        let batch = page_features(&symbols, &staves, &systems, &meta).unwrap();
        let features: serde_json::Value =
            serde_json::from_slice(&std::fs::read(dir.join("features.json")).unwrap()).unwrap();
        let items = features["items"].as_array().unwrap();
        let mut used_features = vec![false; items.len()];
        for (row, &index) in batch.symbols.iter().enumerate() {
            let symbol = &symbols[index];
            let found = items
                .iter()
                .enumerate()
                .position(|(i, v)| {
                    !used_features[i]
                        && meta.class(symbol.class_id) == v["cls"].as_str()
                        && symbol
                            .bounds
                            .iter()
                            .zip(v["box"].as_array().unwrap())
                            .all(|(a, b)| (a - b.as_f64().unwrap()).abs() < 0.16)
                        && batch.input.system[row] as i64 == features["sys"][i].as_i64().unwrap()
                        && batch.input.column[row] as i64 == features["col"][i].as_i64().unwrap()
                })
                .unwrap_or_else(|| {
                    let nearby: Vec<_> = items
                        .iter()
                        .enumerate()
                        .filter(|(_, v)| {
                            meta.class(symbol.class_id) == v["cls"].as_str()
                                && symbol
                                    .bounds
                                    .iter()
                                    .zip(v["box"].as_array().unwrap())
                                    .all(|(a, b)| (a - b.as_f64().unwrap()).abs() < 3.0)
                        })
                        .map(|(i, v)| (i, v, &features["sys"][i], &features["col"][i]))
                        .collect();
                    panic!(
                        "{page_name} unmatched feature {:?} sys {} col {} nearby {nearby:?}",
                        symbol.bounds, batch.input.system[row], batch.input.column[row]
                    )
                });
            used_features[found] = true;
            macro_rules! feature {
                ($field:ident, $name:literal, $width:expr) => {
                    for j in 0..$width {
                        let actual = f64::from(batch.input.$field[row * $width + j]);
                        let expected = features[$name][found * $width + j].as_f64().unwrap();
                        assert!((actual - expected).abs() < 0.001,
                            "{page_name} {} {:?} reference {} bar {:?} reference {} element {j}: {actual} != {expected}",
                            $name, symbol.bounds, items[found]["box"], symbols[staves[symbol.staff.unwrap()].bars[symbol.bar.unwrap()]].bounds, items[found]["barBox"]);
                    }
                };
            }
            feature!(family, "fam", 1);
            feature!(class_ids, "cls_ids", 3);
            feature!(class_probabilities, "cls_p", 3);
            feature!(probability, "p", 1);
            feature!(geometry, "geo", 13);
            feature!(staff_position, "staffpos", 1);
            feature!(staff_count, "nstaves", 1);
            feature!(position_value, "pos_v", 1);
            feature!(position_probability, "pos_p", 1);
            feature!(dots, "dots_p", 4);
            feature!(voice, "voice_p", 4);
            feature!(grace, "grace_p", 3);
            feature!(stem, "stem_p", 3);
        }
        let outputs =
            read_context(&mut Evidence::load(&models).unwrap(), &batch, systems.len()).unwrap();
        let readings = interpret_context(&symbols, &outputs, &meta).unwrap();
        combined_score
            .append_page(&symbols, &staves, &systems, &readings, &meta)
            .unwrap();
        let mut score = ossia_models::copisteria::ScoreAssembly::default();
        score
            .append_page(&symbols, &staves, &systems, &readings, &meta)
            .unwrap();
        let first_state = score
            .parts
            .iter()
            .flat_map(|p| &p.measures)
            .flat_map(|m| &m.staves)
            .flatten()
            .next()
            .unwrap();
        assert_eq!(
            first_state.state.time, reference["openingMeter"],
            "{page_name} inferred opening meter"
        );
        if page_name == "page-1" {
            let mut altered_readings = readings.clone();
            let probabilities: Vec<f64> = reference["alternativeMeterProbabilities"]
                .as_array()
                .unwrap()
                .iter()
                .map(|p| p.as_f64().unwrap())
                .collect();
            for &staff in &systems[0].staves {
                if let Some(symbol) = staves[staff].bars.first() {
                    if let Some(reading) = altered_readings.get_mut(symbol) {
                        reading.time_probabilities.clone_from(&probabilities);
                    }
                }
            }
            let mut altered_score = ossia_models::copisteria::ScoreAssembly::default();
            altered_score
                .append_page(&symbols, &staves, &systems, &altered_readings, &meta)
                .unwrap();
            let chosen = altered_score
                .parts
                .iter()
                .flat_map(|p| &p.measures)
                .flat_map(|m| &m.staves)
                .flatten()
                .next()
                .unwrap();
            assert_eq!(
                chosen.state.time, reference["alternativeMeter"],
                "meter must combine model probability with rhythmic fit"
            );
        }
        let draft = ossia_models::copisteria::write_musicxml_draft(&score).unwrap();
        assert!(draft.contains("<score-partwise version=\"4.0\">"));
        assert!(draft.contains("<note>"));
        if let Some(directory) = std::env::var_os("OSSIA_COPISTERIA_DRAFT_DIR") {
            let page_index = page_name
                .strip_prefix("page-")
                .unwrap()
                .parse::<usize>()
                .unwrap()
                - 1;
            let filename = format!("Rondo-MuzioClementi-original-{page_index}.musicxml");
            std::fs::write(PathBuf::from(directory).join(filename), draft).unwrap();
        }
        let first_page_measures: Vec<_> = score.parts.iter().map(|p| p.measures.len()).collect();
        assert!(first_page_measures.iter().all(|count| *count > 0));
        score
            .append_page(&symbols, &staves, &systems, &readings, &meta)
            .unwrap();
        assert_eq!(score.page_count, 2);
        for (part, first) in score.parts.iter().zip(first_page_measures) {
            assert_eq!(part.measures.len(), first * 2);
            assert!(
                part.measures[first..]
                    .iter()
                    .flat_map(|m| &m.staves)
                    .flatten()
                    .all(|s| s.page == 1)
            );
        }
        assert!(
            score
                .append_page(&symbols, &staves, &[], &readings, &meta)
                .is_err()
        );
        assert_eq!(score.page_count, 2);
        let part_layout =
            ossia_models::copisteria::plan_parts(&symbols, &staves, &systems, &readings).unwrap();
        let actual_plans: Vec<_> = part_layout.plans.iter().map(|p| &p.staves).collect();
        assert_eq!(
            serde_json::to_value(actual_plans).unwrap(),
            reference["plans"],
            "{page_name} parts"
        );
        assert_eq!(
            serde_json::to_value(part_layout.placements).unwrap(),
            reference["placements"],
            "{page_name} staff alignment"
        );
        for (staff_index, staff) in staves.iter().enumerate() {
            let mut state = ossia_models::copisteria::MeasureState::default();
            for (bar, symbol) in staff.bars.iter().enumerate() {
                state.advance(readings.get(symbol)).unwrap();
                let expected = &reference["measureStates"][staff_index][bar];
                assert_eq!(
                    serde_json::json!({"key": state.key, "time": state.time, "clef": state.clef}),
                    *expected,
                    "{page_name} staff {staff_index} bar {bar}"
                );
                let annotations = ossia_models::copisteria::measure_annotations(
                    &symbols,
                    &readings,
                    staff_index,
                    staff,
                    bar,
                )
                .unwrap();
                let expected_annotations = &reference["measureAnnotations"][staff_index][bar];
                assert_eq!(
                    annotations.left_repeat,
                    expected_annotations["left"] == "repeat_start"
                );
                assert_eq!(
                    serde_json::json!(annotations.right_bar),
                    expected_annotations["right"]
                );
                assert_eq!(
                    annotations.multirest,
                    !expected_annotations["multirest"].is_null()
                );
                assert_eq!(annotations.repeat_bar, expected_annotations["repeatBar"]);
                assert_eq!(annotations.has_meter, expected_annotations["meter"]);
                assert_eq!(
                    serde_json::json!(annotations.end_clef),
                    expected_annotations["endClef"]
                );
                let expected_endings: Vec<_> = expected_annotations["endings"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|e| e[0].as_str().unwrap())
                    .collect();
                assert_eq!(annotations.endings, expected_endings);
                let directions = expected_annotations["directions"].as_array().unwrap();
                assert_eq!(
                    annotations.directions.len(),
                    directions.len(),
                    "{page_name} staff {staff_index} bar {bar}"
                );
                for (direction, expected) in annotations.directions.iter().zip(directions) {
                    assert!((direction.x - expected[0].as_f64().unwrap()).abs() < 0.16);
                    assert_eq!(direction.kind, expected[1]);
                    assert_eq!(direction.value, expected[2]);
                    assert_eq!(serde_json::json!(direction.below), expected[3]);
                }
                let mut events = bar_events(
                    &symbols,
                    &readings,
                    &meta,
                    BarState {
                        staff: staff_index,
                        bar,
                        clef: &state.clef,
                        key: state.key,
                        spacing: staff.spacing,
                    },
                )
                .unwrap();
                let voices = ossia_models::copisteria::assemble_voices(
                    &mut events,
                    &readings,
                    staff.spacing,
                    true,
                    None,
                )
                .unwrap();
                let expected = &reference["measureVoices"][staff_index][bar];
                assert_eq!(
                    voices.items.len(),
                    expected.as_object().unwrap().len(),
                    "{page_name} staff {staff_index} bar {bar}"
                );
                for (voice, items) in voices.items {
                    let target = expected[voice.to_string()].as_array().unwrap();
                    assert_eq!(
                        items.len(),
                        target.len(),
                        "{page_name} staff {staff_index} bar {bar} voice {voice}"
                    );
                    for (item, reference_item) in items.iter().zip(target) {
                        assert_eq!(
                            [*item.duration.numer(), *item.duration.denom()],
                            [
                                reference_item["duration"][0].as_i64().unwrap(),
                                reference_item["duration"][1].as_i64().unwrap()
                            ],
                            "{page_name} staff {staff_index} bar {bar} voice {voice}"
                        );
                        assert_eq!(
                            item.tuplet_mark.unwrap_or(""),
                            reference_item["tupletMark"].as_str().unwrap()
                        );
                        if let Some(i) = item.event {
                            let event = &events[i];
                            assert!(
                                symbols[event.symbol]
                                    .bounds
                                    .iter()
                                    .zip(reference_item["box"].as_array().unwrap())
                                    .all(|(a, b)| (a - b.as_f64().unwrap()).abs() < 0.16),
                                "{page_name} staff {staff_index} bar {bar} voice {voice}"
                            );
                            assert_eq!(event.chord, reference_item["chord"].as_bool().unwrap());
                            assert_eq!(event.tuplet, reference_item["tuplet"].as_str().unwrap());
                            assert_eq!(
                                serde_json::json!(event.marks),
                                reference_item["marks"],
                                "{page_name} staff {staff_index} bar {bar} voice {voice}"
                            );
                        } else {
                            assert_eq!(reference_item["kind"], "gap");
                        }
                    }
                }
            }
        }
        let expected = reference["tokens"].as_array().unwrap();
        assert_eq!(readings.len(), expected.len(), "{page_name}");
        let mut used = vec![false; expected.len()];
        for (index, reading) in readings {
            let symbol = &symbols[index];
            let found = expected
                .iter()
                .enumerate()
                .position(|(i, v)| {
                    !used[i]
                        && meta.class(symbol.class_id) == v["cls"].as_str()
                        && symbol.staff.map(|v| v as i64).unwrap_or(-1)
                            == v["staff"].as_i64().unwrap()
                        && symbol.bar.map(|v| v as i64).unwrap_or(-1) == v["bar"].as_i64().unwrap()
                        && symbol
                            .bounds
                            .iter()
                            .zip(v["box"].as_array().unwrap())
                            .all(|(a, b)| (a - b.as_f64().unwrap()).abs() < 0.16)
                })
                .unwrap_or_else(|| panic!("{page_name} unmatched {symbol:?}"));
            used[found] = true;
            let expected = &expected[found]["reading"];
            assert!(
                (reading.real - expected["real"]["p"].as_f64().unwrap()).abs() < 0.002,
                "{page_name}"
            );
            for (name, head) in reading.heads {
                assert_eq!(head.value, expected[&name]["v"], "{page_name} {name}");
                assert!(
                    (head.probability - expected[&name]["p"].as_f64().unwrap()).abs() < 0.002,
                    "{page_name} {name}, class {:?}, bounds {:?}, actual {}, expected {}",
                    meta.class(symbol.class_id),
                    symbol.bounds,
                    head.probability,
                    expected[&name]["p"]
                );
            }
        }
    }
    assert_eq!(combined_score.page_count, 3);
    assert!(combined_score.parts.iter().all(|part| {
        let pages: std::collections::BTreeSet<_> = part
            .measures
            .iter()
            .flat_map(|measure| &measure.staves)
            .flatten()
            .map(|staff| staff.page)
            .collect();
        pages == std::collections::BTreeSet::from([0, 1, 2])
    }));
}
