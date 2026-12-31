use super::*;
use crate::common::{Fixture, SOURCE};

fn request() -> Request {
    Request {
        slug: "air-1".into(),
        revision: ContentHash::of(b"1"),
        snapshot: json!({}),
    }
}

fn manifest() -> Value {
    json!({"schemaVersion":1,"slug":"air-1","revision":request().revision,
        "title":{"zh":"练习","en":"Practice"},
        "import":{"source":"score.ly","sourceHash":ContentHash::of(SOURCE)}})
}

#[test]
fn slug_rejects_paths_and_other_origins() {
    for bad in [
        "",
        "/foo",
        "https://localhost",
        "%2e",
        "foo.ly",
        "-foo",
        "foo--bar",
        "foo-",
        "a?b",
        "A",
    ] {
        assert!(check_slug(bad).is_err());
    }
    assert!(check_slug("air-on-the-g-string").is_ok());
}

#[tokio::test]
async fn rejects_disabled_changed_or_corrupt_publications_before_compile() {
    let f = Fixture::new(false).await;
    for (key, val) in [
        ("import", Value::Null),
        ("slug", json!("other")),
        ("revision", json!(ContentHash::of(b"2"))),
        ("schemaVersion", json!(2)),
    ] {
        let mut m = manifest();
        m[key] = val;
        assert!(
            f.runtime
                .import_published(request(), |_, file, _| {
                    assert_eq!(file, "manifest.json");
                    Ok(m.to_string().into_bytes())
                })
                .is_err()
        );
    }
    assert!(
        f.runtime
            .import_published(request(), |_, _, _| Ok(manifest().to_string().into_bytes()))
            .is_err()
    );
    assert!(
        f.runtime
            .library
            .website_document("air-1")
            .unwrap()
            .is_none()
    );
}

#[tokio::test]
async fn existing_source_does_not_bypass_publication_integrity_checks() {
    let f = Fixture::new(false).await;
    let mut zip = std::io::Cursor::new(Vec::new());
    ScorePackage::basic(
        SOURCE.to_vec(),
        "练习".into(),
        "Practice".into(),
        Default::default(),
    )
    .unwrap()
    .write(&mut zip)
    .unwrap();
    let bytes = zip.into_inner();
    let mut m = manifest();
    m["import"] =
        json!({"package":"score.ossia","bytes":bytes.len(),"sha256":ContentHash::of(&bytes)});
    m["render"] = json!({"manifest":{"sourceHash":ContentHash::of(SOURCE)}});
    for field in ["sha256", "render", "title", "snapshot", "size"] {
        let mut m = m.clone();
        let mut request = request();
        let wrong = json!(ContentHash::of(b"wrong"));
        match field {
            "sha256" => m["import"]["sha256"] = wrong,
            "render" => m["render"]["manifest"]["sourceHash"] = wrong,
            "title" => m["title"]["zh"] = json!("different"),
            "snapshot" => request.snapshot["sourceHash"] = wrong,
            "size" => m["import"]["bytes"] = json!(ossia_library::MAX_WEBSITE_PACKAGE_BYTES + 1),
            _ => unreachable!(),
        }
        let err = f
            .runtime
            .import_published(request, |_, file, _| {
                Ok(match file {
                    "manifest.json" => m.to_string().into_bytes(),
                    "score.ossia" if field != "size" => bytes.clone(),
                    _ => panic!("unexpected publication download"),
                })
            })
            .unwrap_err();
        assert_eq!(err.code, ErrorCode::InvalidRequest, "{field}");
    }
    f.finish().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn imports_once_even_when_browser_requests_arrive_together() {
    let f = Fixture::new(true).await;
    f.save(b"edited locally");
    let run = || {
        let rt = f.runtime.clone();
        tokio::task::spawn_blocking(move || {
            rt.import_published(request(), |_, file, _| {
                Ok(match file {
                    "manifest.json" => manifest().to_string().into_bytes(),
                    "score.ly" => SOURCE.to_vec(),
                    _ => panic!(),
                })
            })
            .unwrap()
        })
    };
    let (a, b) = tokio::join!(run(), run());
    let (a, b) = (a.unwrap(), b.unwrap());
    assert_eq!(a["documentId"], b["documentId"]);
    assert_ne!(a["existing"], b["existing"]);
    let id: DocumentId = decode(a["documentId"].clone()).unwrap();
    assert_eq!(
        f.runtime.library.score_settings(id).unwrap().reverb,
        Some(Reverb::RecitalHall)
    );
    let result =
        crate::ipc::dispatch(&f.runtime, "website.lookup", json!({"slug":"air-1"})).unwrap();
    assert!(result["documentId"].is_null());
    assert!(
        f.runtime
            .library
            .website_document("air-1")
            .unwrap()
            .unwrap()
            .pending
            .is_none()
    );
}

fn legacy_file(package: &Value) -> std::fs::File {
    use std::io::Write;
    let mut writer =
        flate2::write::GzEncoder::new(tempfile::tempfile().unwrap(), flate2::Compression::fast());
    writer.write_all(package.to_string().as_bytes()).unwrap();
    writer.finish().unwrap()
}

fn legacy_payload() -> Value {
    serde_json::from_str(include_str!(
        "../../../../tests/fixtures/contracts/website-score.json"
    ))
    .unwrap()
}

#[tokio::test]
async fn offline_import_rejects_changed_source_without_network() {
    let f = Fixture::new(false).await;
    let mut package = legacy_payload();
    package["embedded"]["ly"] = json!("changed");
    assert_eq!(
        f.runtime
            .open_package(legacy_file(&package), None)
            .unwrap_err()
            .code,
        ErrorCode::InvalidRequest
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "requires OSSIA_TEST_LILYPOND_ROOT with the locked LilyPond distribution"]
async fn native_offline_package_restores_practice_without_network() {
    verify_reopened_import(true).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "requires OSSIA_TEST_LILYPOND_ROOT with the locked LilyPond distribution"]
async fn native_website_import_preserves_practice_after_reopening_library() {
    verify_reopened_import(false).await;
}

async fn verify_reopened_import(offline: bool) {
    let home = tempfile::tempdir().unwrap();
    let root = std::path::PathBuf::from(std::env::var_os("OSSIA_TEST_LILYPOND_ROOT").unwrap());
    let library_path = home.path().join("library");
    let engine = Arc::new(
        ossia_engine::Engine::verify(&root, &home.path().join("scratch"), &RunContext::default())
            .unwrap(),
    );
    let library = Library::open(&library_path).unwrap();
    // Keep this exact input in sync with the browser package fixture and its source hash.
    const SCORE: &[u8] = br#"\version "2.27.6"
\score { \new Staff { c'1 | d'1 | } \layout {} \midi {} }
"#;
    let runtime = Runtime::new(library, engine, "http://127.0.0.1:3211".into());
    let mut package: Value = serde_json::from_str(include_str!(
        "../../../../tests/fixtures/contracts/website-import.json"
    ))
    .unwrap();
    assert_eq!(package.as_object_mut().unwrap().remove("v"), Some(json!(1)));
    let mut request: Request = decode(package).unwrap();
    request.snapshot["tempo"]["reverb"] = json!("concertHall");
    let mut publication = manifest();
    publication["slug"] = json!(request.slug);
    publication["revision"] = json!(request.revision);
    publication["import"]["sourceHash"] = json!(ContentHash::of(SCORE));
    let scheduler = tokio::spawn(runtime.clone().schedule());
    let rt = runtime.clone();
    let result = tokio::task::spawn_blocking(move || {
        if offline {
            let mut data = legacy_payload();
            data["snapshot"]["tempo"]["reverb"] = json!("concertHall");
            let preview = rt.open_package(legacy_file(&data), None)?;
            let result =
                rt.open_package(legacy_file(&data), Some(decode(preview["digest"].clone())?))?;
            data["snapshot"]["annotations"] = json!([]);
            assert_eq!(
                rt.open_package(legacy_file(&data), None)?["documentId"],
                result["documentId"]
            );
            return Ok(result);
        }
        let mut data = std::io::Cursor::new(Vec::new());
        ScorePackage::basic(
            SCORE.to_vec(),
            "练习".into(),
            "Practice".into(),
            Default::default(),
        )?
        .write(&mut data)?;
        let data = data.into_inner();
        publication["import"] =
            json!({"package":"score.ossia","bytes":data.len(),"sha256":ContentHash::of(&data)});
        publication["render"] = json!({"manifest":{"sourceHash":ContentHash::of(SCORE)}});
        rt.import_published(request, |_, file, _| {
            Ok(match file {
                "manifest.json" => publication.to_string().into_bytes(),
                "score.ossia" => data.clone(),
                _ => panic!("unexpected website fetch"),
            })
        })
    })
    .await
    .unwrap()
    .unwrap();
    let id: DocumentId = decode(result["documentId"].clone()).unwrap();
    if !offline {
        let existing = runtime
            .import_published(
                Request {
                    slug: "memory-check".into(),
                    revision: ContentHash::of(b"updated publication"),
                    snapshot: json!({"minimap": false, "annotations": []}),
                },
                |_, file, _| {
                    Ok(match file {
                        "manifest.json" => {
                            let mut m = manifest();
                            m["slug"] = json!("memory-check");
                            m["revision"] = json!(ContentHash::of(b"updated publication"));
                            m["import"]["sourceHash"] = json!(ContentHash::of(SCORE));
                            m.to_string().into_bytes()
                        }
                        "score.ly" => SCORE.to_vec(),
                        _ => panic!(),
                    })
                },
            )
            .unwrap();
        assert_eq!(existing["existing"], true);
        assert_eq!(existing["documentId"], result["documentId"]);
    }
    let context = runtime.context(id).unwrap();
    assert_eq!(
        context.selection.unwrap().annotations[0].text,
        "Practice here"
    );
    let render = context.render.unwrap().render_key;
    runtime.stop().unwrap();
    scheduler.await.unwrap();
    drop(runtime);
    let reopened = Library::open(&library_path).unwrap();
    assert_eq!(
        reopened
            .score_memory(id, render.as_str(), &["annotations"])
            .unwrap()["annotations"][0]["text"],
        "Practice here"
    );
    let state = reopened
        .score_memory(id, render.as_str(), &["tempo", "view", "minimap", "loop"])
        .unwrap();
    assert_eq!(state["tempo"]["rate"], 0.75);
    assert!(state["tempo"].get("reverb").is_none());
    assert_eq!(
        reopened.score_settings(id).unwrap().reverb,
        Some(Reverb::ConcertHall)
    );
    assert_eq!(state["minimap"], true);
    assert_eq!(state["view"]["zoom"], 120);
    assert_eq!(state["loop"]["active"], false);
    assert_eq!(state["loop"]["last"], json!([1, 2, 2]));
    assert_eq!(reopened.drawing(id).unwrap().strokes.len(), 1);
    let website = reopened.website_document("memory-check").unwrap();
    assert_eq!(website.is_none(), offline);
    assert!(website.is_none_or(|copy| copy.pending.is_none()));
}

#[cfg(all(debug_assertions, any(target_os = "macos", windows)))]
#[test]
fn local_publications_are_exclusive_to_the_project_library() {
    let project = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .unwrap();
    assert_eq!(development_root(&project.join(".ossia")), Some(project));
    let canonical = project.canonicalize().unwrap().join(".ossia");
    assert_eq!(development_root(&canonical), Some(project));
    assert_eq!(
        development_root(Path::new(&path_text(&canonical))),
        Some(project)
    );
    assert!(development_root(&project.join(".ossia-dev")).is_none());
    let other = tempfile::tempdir().unwrap();
    assert!(development_root(&other.path().join(".ossia")).is_none());
}

#[cfg(all(debug_assertions, any(target_os = "macos", windows)))]
#[test]
fn development_publications_only_read_bounded_local_score_assets() {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("website/public/scores/air-1");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("score.ly"), SOURCE).unwrap();
    std::fs::write(dir.join("private.ly"), SOURCE).unwrap();
    let read = |slug, file, limit| development_file(root.path(), slug, file, limit);
    assert_eq!(
        read("air-1", "score.ly", SOURCE.len() as u64).unwrap(),
        SOURCE
    );
    assert!(read("air-1", "score.ly", 1).is_err());
    assert!(read("air-1", "private.ly", 65536).is_err());
    assert!(read("../scores/air-1", "score.ly", 65536).is_err());
}

#[tokio::test]
async fn unknown_reverb_is_rejected_before_fetching_a_score() {
    let f = Fixture::new(false).await;
    let mut import = request();
    import.snapshot = json!({"tempo":{"rate":1,"accents":[0],"reverb":"unknown"}});
    let err = f
        .runtime
        .import_published(import, |_, _, _| panic!("unexpected fetch"))
        .unwrap_err();
    assert_eq!(err.code, ErrorCode::InvalidRequest);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn import_keeps_reverb_off_without_instrument_overrides() {
    let f = Fixture::new(true).await;
    f.save(b"edited locally");
    let rt = f.runtime.clone();
    let result = tokio::task::spawn_blocking(move || {
        let mut import = request();
        import.snapshot = json!({"tempo":{"rate":1,"accents":[0],"reverb":null}});
        rt.import_published(import, |_, file, _| {
            Ok(match file {
                "manifest.json" => manifest().to_string().into_bytes(),
                "score.ly" => SOURCE.to_vec(),
                _ => panic!(),
            })
        })
    })
    .await
    .unwrap()
    .unwrap();
    let id: DocumentId = decode(result["documentId"].clone()).unwrap();
    assert_eq!(f.runtime.library.score_settings(id).unwrap().reverb, None);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn published_open_matches_current_source_across_entry_points() {
    let f = Fixture::new(true).await;
    let rt = f.runtime.clone();
    let publish = move |source: &'static [u8]| {
        let rt = rt.clone();
        tokio::task::spawn_blocking(move || {
            let mut request = request();
            request.revision = ContentHash::of(source);
            request.snapshot = json!({"tempo":{"rate":1,"accents":[0],"reverb":null}});
            let mut publication = manifest();
            let mut bytes = std::io::Cursor::new(Vec::new());
            ScorePackage::basic(
                source.to_vec(),
                "练习".into(),
                "Practice".into(),
                Default::default(),
            )
            .unwrap()
            .write(&mut bytes)
            .unwrap();
            let data = bytes.into_inner();
            publication["revision"] = json!(request.revision);
            publication["render"] = json!({"manifest":{"sourceHash":ContentHash::of(source)}});
            publication["import"] =
                json!({"package":"score.ossia","bytes":data.len(),"sha256":ContentHash::of(&data)});
            let result = rt
                .import_published(request, |_, file, _| {
                    Ok(match file {
                        "manifest.json" => publication.to_string().into_bytes(),
                        "score.ossia" => data.clone(),
                        _ => panic!("unexpected asset"),
                    })
                })
                .unwrap();
            let mut file = tempfile::tempfile().unwrap();
            std::io::Write::write_all(&mut file, &data).unwrap();
            assert_eq!(
                rt.open_package(file, None).unwrap()["documentId"],
                result["documentId"]
            );
            decode::<DocumentId>(result["documentId"].clone()).unwrap()
        })
    };
    let id = publish(SOURCE).await.unwrap();
    assert_eq!(id, f.doc.document_id);
    assert_eq!(
        f.runtime.library.score_settings(id).unwrap().reverb,
        Some(Reverb::RecitalHall)
    );
    f.save(b"edited locally");
    let second = publish(SOURCE).await.unwrap();
    assert_ne!(second, id);
    assert_eq!(
        f.runtime.library.score_settings(second).unwrap().reverb,
        None
    );
    assert_eq!(publish(SOURCE).await.unwrap(), second);
    let third = publish(b"BROKEN changed publication").await.unwrap();
    assert_ne!(third, second);
    let draft = f.runtime.library.get_document(third).unwrap();
    assert!(draft.head_version_id.is_none());
    assert_eq!(
        draft.source_hash,
        ContentHash::of(b"BROKEN changed publication")
    );
    assert_eq!(publish(SOURCE).await.unwrap(), second);
    f.finish().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn file_confirmation_and_browser_open_share_one_import() {
    let f = Fixture::new(true).await;
    f.save(b"edited locally");
    let mut file = tempfile::tempfile().unwrap();
    ScorePackage::basic(
        SOURCE.to_vec(),
        "练习".into(),
        "Practice".into(),
        Default::default(),
    )
    .unwrap()
    .write(&mut file)
    .unwrap();
    let preview = f
        .runtime
        .open_package(file.try_clone().unwrap(), None)
        .unwrap();
    let confirm = decode(preview["digest"].clone()).unwrap();
    let rt = f.runtime.clone();
    let offline =
        tokio::task::spawn_blocking(move || rt.open_package(file, Some(confirm)).unwrap());
    let rt = f.runtime.clone();
    let online = tokio::task::spawn_blocking(move || {
        rt.import_published(request(), |_, file, _| {
            Ok(match file {
                "manifest.json" => manifest().to_string().into_bytes(),
                "score.ly" => SOURCE.to_vec(),
                _ => panic!(),
            })
        })
        .unwrap()
    });
    assert_eq!(
        online.await.unwrap()["documentId"],
        offline.await.unwrap()["documentId"]
    );
    f.finish().await;
}
