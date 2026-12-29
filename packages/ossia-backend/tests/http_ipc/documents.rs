use super::*;

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn http_document_routes_support_localhost_without_tokens_or_views() {
    let root = tempfile::tempdir().unwrap();
    let library = Library::open(root.path()).unwrap();
    let engine = Arc::new(Engine::default());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let base = format!("http://localhost:{port}");
    let ipv4 = format!("http://127.0.0.1:{port}");
    let runtime = Runtime::new(library, engine, base.clone());
    let scheduler = tokio::spawn(runtime.clone().schedule());
    let app = http::router(runtime.clone(), None, Some("http://127.0.0.1:5173".into()));
    let server = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    let client = reqwest::Client::new();
    let api = format!("{base}/api/v1");
    for origin in [&base, &ipv4] {
        assert_eq!(client.get(origin).send().await.unwrap().status(), 404);
    }
    let health: Value = client
        .get(format!("{base}/health"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(
        health,
        json!({"alive":true,"protocolVersion":PROTOCOL_VERSION})
    );
    assert_eq!(
        client
            .get(format!("{ipv4}/health"))
            .header("Host", "evil.example")
            .send()
            .await
            .unwrap()
            .status(),
        403
    );
    assert_eq!(
        client
            .get(format!("{api}/status"))
            .send()
            .await
            .unwrap()
            .status(),
        200
    );
    assert_eq!(
        client
            .get(format!("{api}/status"))
            .header("Origin", "https://evil.example")
            .send()
            .await
            .unwrap()
            .status(),
        403
    );
    let response = client
        .get(format!("{api}/status"))
        .header("Origin", "http://127.0.0.1:5173")
        .send()
        .await
        .unwrap();
    assert_eq!(
        response.headers()["access-control-allow-origin"],
        "http://127.0.0.1:5173"
    );
    assert_eq!(
        client
            .post(format!("{api}/sessions/exchange"))
            .json(&json!({"ticket":"old"}))
            .send()
            .await
            .unwrap()
            .status(),
        404
    );
    assert_eq!(
        client
            .get(format!("{api}/views/old"))
            .send()
            .await
            .unwrap()
            .status(),
        404
    );
    let multipart = reqwest::multipart::Form::new()
        .text(
            "metadata",
            json!({"title":"upload","format":"ly","author":"test"}).to_string(),
        )
        .part(
            "file",
            reqwest::multipart::Part::bytes(SOURCE.to_vec()).file_name("ignored.ly"),
        );
    let response = client
        .post(format!("{api}/documents"))
        .multipart(multipart)
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 202);
    let job: Job = response.json().await.unwrap();
    let imported = wait_job(&runtime, job.job_id).await;
    assert_eq!(imported.state, JobState::Done);
    let imported: ImportOutcome = serde_json::from_value(imported.result.unwrap()).unwrap();
    let document = imported.document.unwrap();
    assert!(!document.source_path.contains(r"\\?\"));
    assert_eq!(
        runtime
            .agent_context(document.document_id)
            .unwrap()
            .document
            .url,
        format!("{base}/scores?documentId={}", document.document_id)
    );
    document_checks::settings_and_drawing_events(&client, &api, &runtime, &document).await;
    document_checks::library_and_version_protection(&client, &api, &runtime, &document, job.job_id)
        .await;

    let mut edit: EditSession = client
        .post(format!("{api}/documents/{}/edits", document.document_id))
        .json(&json!({"action":"begin","documentId":document.document_id,"baseVersionId":document.head_version_id,"expectedSourceHash":document.source_hash}))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let status = client
        .get(format!("{api}/status"))
        .send()
        .await
        .unwrap()
        .text()
        .await
        .unwrap();
    assert!(!status.contains(&edit.edit_id.to_string()));
    let status: serde_json::Value = serde_json::from_str(&status).unwrap();
    assert!(
        !status["runtime"]["home"]
            .as_str()
            .unwrap()
            .contains(r"\\?\")
    );
    let changed = b"\\score { \\new Staff { e'1 | d'1 | } \\layout {} }";
    std::fs::write(&document.source_path, changed).unwrap();
    let hash = ContentHash::of(changed);
    let checked = client
        .post(format!("{api}/documents/{}/check", document.document_id))
        .json(&CheckArgs {
            expect: None,
            reference: None,
            document_id: Some(document.document_id),
            edit_id: Some(edit.edit_id),
            expected_source_hash: hash.clone(),
            wait_ms: None,
        })
        .send()
        .await
        .unwrap();
    assert_eq!(checked.status(), 202);
    let checked: Job = checked.json().await.unwrap();
    assert_eq!(
        wait_job(&runtime, checked.job_id).await.state,
        JobState::Done
    );
    let version: Version = client
        .post(format!("{api}/documents/{}/commit", document.document_id))
        .json(&CommitArgs {
            edit_id: edit.edit_id,
            expected_source_hash: hash.clone(),
            summary: "HTTP commit".into(),
        })
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(version.seq, 2);
    let package_job: Job = client
        .post(format!("{api}/outputs"))
        .json(&json!({
            "source": {"kind": "version", "versionId": version.version_id},
            "format": "ossia",
            "includeHistory": true,
            "outputPath": root.path().join("http-export.ossia")
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let result = wait_job(&runtime, package_job.job_id).await;
    assert_eq!(result.state, JobState::Done, "{:?}", result.error);
    let response = client
        .get(format!(
            "{api}/jobs/{}/output?filename=Export.ossia",
            package_job.job_id
        ))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap();
    assert!(
        response.headers()["content-disposition"]
            .to_str()
            .unwrap()
            .contains("Export.ossia")
    );
    let len = response.content_length().unwrap();
    let bytes = response.bytes().await.unwrap();
    assert_eq!(len, bytes.len() as u64);
    let package = ossia_library::ScorePackage::read(std::io::Cursor::new(bytes)).unwrap();
    assert_eq!(package.source(), changed);
    assert!(!package.is_basic());
    let output_path = root.path().join("http-export.ly");
    let exported = client
        .post(format!("{api}/outputs"))
        .json(&OutputArgs {
            source: OutputSource::Version {
                version_id: version.version_id,
            },
            format: OutputFormat::Ly,
            pages: None,
            width: None,
            pdf_password: None,
            pdf_outline: None,
            png_quality: None,
            png_transparent: None,
            output_path: Some(output_path.to_string_lossy().into_owned()),
            output_directory: None,
            crop: None,
            padding_staff_spaces: None,
            expand_repeats: None,
            omit_unpaired_slurs: None,
            reverb: None,
            audio_range: None,
            include_annotations: None,
            include_history: None,
            include_drawing: None,
            wait_ms: None,
        })
        .send()
        .await
        .unwrap();
    assert_eq!(exported.status(), 202);
    let exported: Job = exported.json().await.unwrap();
    assert_eq!(
        wait_job(&runtime, exported.job_id).await.state,
        JobState::Done
    );
    let downloaded = client
        .get(format!(
            "{api}/jobs/{}/output?filename={}",
            exported.job_id,
            utf8_percent_encode("export.ly", NON_ALPHANUMERIC)
        ))
        .send()
        .await
        .unwrap();
    assert_eq!(downloaded.status(), 200);
    assert_eq!(
        downloaded.headers()["content-disposition"],
        "attachment; filename=\"export.ly\"; filename*=UTF-8''export%2Ely"
    );
    assert!(
        downloaded.headers()["content-type"]
            .to_str()
            .unwrap()
            .starts_with("text/plain")
    );
    assert_eq!(downloaded.bytes().await.unwrap().as_ref(), changed);
    let encoded = client
        .get(format!(
            "{api}/jobs/{}/output?filename={}",
            exported.job_id,
            utf8_percent_encode("心湖.pdf", NON_ALPHANUMERIC)
        ))
        .send()
        .await
        .unwrap();
    assert_eq!(encoded.status(), 200);
    assert!(
        encoded.headers()["content-disposition"]
            .to_str()
            .unwrap()
            .contains("filename*=UTF-8''%E5%BF%83%E6%B9%96%2Epdf")
    );
    let spaced = client
        .get(format!(
            "{api}/jobs/{}/output?filename=My+Score.pdf",
            exported.job_id
        ))
        .send()
        .await
        .unwrap();
    assert_eq!(spaced.status(), 200);
    assert!(
        spaced.headers()["content-disposition"]
            .to_str()
            .unwrap()
            .contains("filename*=UTF-8''My%20Score%2Epdf")
    );
    assert_eq!(
        client
            .get(format!(
                "{api}/jobs/{}/output?filename={}",
                exported.job_id,
                utf8_percent_encode("bad\nname", NON_ALPHANUMERIC)
            ))
            .send()
            .await
            .unwrap()
            .status(),
        400
    );
    assert_eq!(
        client
            .get(format!("{api}/jobs/{}/output", job.job_id))
            .send()
            .await
            .unwrap()
            .status(),
        400
    );
    std::fs::write(&output_path, b"tampered").unwrap();
    assert_eq!(
        client
            .get(format!("{api}/jobs/{}/output", exported.job_id))
            .send()
            .await
            .unwrap()
            .status(),
        500
    );
    let batch_directory = root.path().join("batch");
    std::fs::create_dir(&batch_directory).unwrap();
    let batch_path = batch_directory.join("page-001.svg");
    let batch_bytes = b"<svg viewBox=\"0 0 1 1\"/>";
    std::fs::write(&batch_path, batch_bytes).unwrap();
    let batch_job = runtime
        .library
        .create_job("output", Some(document.document_id), None)
        .unwrap();
    runtime
        .library
        .transition_job(
            batch_job.job_id,
            JobState::Queued,
            JobState::Running,
            "execute",
            None,
            None,
        )
        .unwrap();
    runtime
        .library
        .transition_job(
            batch_job.job_id,
            JobState::Running,
            JobState::Done,
            "finished",
            Some(
                serde_json::to_value(OutputBatchOutcome {
                    source: OutputSource::Version {
                        version_id: version.version_id,
                    },
                    document_id: document.document_id,
                    source_hash: hash.clone(),
                    engine_build_id: "test".into(),
                    format: OutputFormat::Svg,
                    directory: batch_directory.to_string_lossy().into_owned(),
                    files: vec![OutputFile {
                        page: 1,
                        bounds: GeometryBounds {
                            x0: 0.0,
                            y0: 0.0,
                            x1: 1.0,
                            y1: 1.0,
                        },
                        path: batch_path.to_string_lossy().into_owned(),
                        bytes: batch_bytes.len() as u64,
                        sha256: ContentHash::of(batch_bytes),
                        media_type: "image/svg+xml".into(),
                    }],
                })
                .unwrap(),
            ),
            None,
        )
        .unwrap();
    let indexed = client
        .get(format!("{api}/jobs/{}/outputs/0", batch_job.job_id))
        .send()
        .await
        .unwrap();
    assert_eq!(indexed.status(), 200);
    assert_eq!(indexed.bytes().await.unwrap().as_ref(), batch_bytes);
    std::fs::write(&batch_path, b"changed").unwrap();
    assert_eq!(
        client
            .get(format!("{api}/jobs/{}/outputs/0", batch_job.job_id))
            .send()
            .await
            .unwrap()
            .status(),
        500
    );
    let restored = client
        .post(format!("{api}/documents/{}/restore", document.document_id))
        .json(&RestoreArgs {
            version_id: document.head_version_id.unwrap(),
            base_version_id: version.version_id,
            expected_source_hash: hash,
            discard_current_edit: false,
            author: Some("http".into()),
            summary: "restore".into(),
            wait_ms: None,
        })
        .send()
        .await
        .unwrap();
    assert_eq!(restored.status(), 202);
    let restored: Job = restored.json().await.unwrap();
    assert_eq!(
        wait_job(&runtime, restored.job_id).await.state,
        JobState::Done
    );
    let current = runtime.library.get_document(document.document_id).unwrap();
    edit = client
        .post(format!("{api}/documents/{}/edits", document.document_id))
        .json(&json!({"action":"begin","documentId":document.document_id,"baseVersionId":current.head_version_id,"expectedSourceHash":current.source_hash}))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let ended = client
        .post(format!("{api}/documents/{}/edits", document.document_id))
        .json(&json!({"action":"end","documentId":document.document_id,"editId":edit.edit_id,"baseVersionId":current.head_version_id,"expectedSourceHash":current.source_hash}))
        .send()
        .await
        .unwrap();
    assert_eq!(ended.status(), 200);
    let malformed = reqwest::multipart::Form::new()
        .text("metadata", "[]")
        .part("file", reqwest::multipart::Part::bytes(SOURCE.to_vec()));
    assert_eq!(
        client
            .post(format!("{api}/documents"))
            .multipart(malformed)
            .send()
            .await
            .unwrap()
            .status(),
        400
    );
    runtime.stop().unwrap();
    scheduler.await.unwrap();
    server.abort();
}
