use super::*;

pub(super) async fn settings_and_drawing_events(
    client: &reqwest::Client,
    api: &str,
    runtime: &Runtime,
    document: &DocumentState,
) {
    let context: DocumentContext = client
        .get(format!("{api}/documents/{}/context", document.document_id))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(context.document.document_id, document.document_id);
    let settings_url = format!("{api}/documents/{}/settings", document.document_id);
    let empty: ScoreSettings = client
        .get(&settings_url)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(empty.revision, 0);
    let mut settings = empty.clone();
    settings
        .instruments
        .insert("staff:guitar".into(), SampleInstrument::Guitar);
    let saved: ScoreSettings = client
        .put(&settings_url)
        .json(&settings)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(saved.revision, 1);
    assert_eq!(
        client
            .get(&settings_url)
            .send()
            .await
            .unwrap()
            .json::<ScoreSettings>()
            .await
            .unwrap(),
        saved
    );
    assert_eq!(
        client
            .put(&settings_url)
            .json(&settings)
            .send()
            .await
            .unwrap()
            .status(),
        409
    );
    let drawing_url = format!("{api}/documents/{}/drawing", document.document_id);
    let empty: Drawing = client
        .get(&drawing_url)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(empty.revision, 0);
    let drawing = Drawing {
        revision: 0,
        strokes: vec![DrawingStroke {
            page: 1,
            width: 0.01,
            color: DrawingColor::Black,
            points: vec![DrawingPoint { x: 0.25, y: 0.5 }],
        }],
    };
    let saved: Drawing = client
        .put(&drawing_url)
        .json(&drawing)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(saved.revision, 1);
    assert_eq!(
        client
            .put(&drawing_url)
            .json(&drawing)
            .send()
            .await
            .unwrap()
            .status(),
        409
    );
    let events = runtime
        .events(
            Some(document.document_id),
            &context.instance_id,
            context.seq,
        )
        .unwrap();
    assert!(
        events
            .iter()
            .any(|event| event.r#type == "drawing-changed" && event.payload["revision"] == 1)
    );
    let agent_saved = runtime
        .write_drawing(WriteDrawingArgs {
            document_id: document.document_id,
            expected_revision: 1,
            change: DrawingChange::Edit {
                edits: vec![DrawingEdit::Add {
                    stroke: drawing.strokes[0].clone(),
                }],
            },
        })
        .unwrap();
    assert_eq!(agent_saved.revision, 2);
    let via_http: Drawing = client
        .get(&drawing_url)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(via_http.revision, 2);
    assert_eq!(via_http.strokes.len(), 2);
    let agent_events = runtime
        .events(
            Some(document.document_id),
            &context.instance_id,
            events.last().unwrap().seq,
        )
        .unwrap();
    assert!(
        agent_events
            .iter()
            .any(|event| event.r#type == "drawing-changed" && event.payload["revision"] == 2)
    );
    let drawing_cursor = agent_events.last().unwrap().seq;
    let key = ossia_library::render_key(
        document.document_id,
        document.last_successful_render.as_ref().unwrap(),
    );
    let page = client
        .get(format!("{api}/renders/{key}/pages/1"))
        .send()
        .await
        .unwrap();
    assert_eq!(page.status(), 200);
    assert_eq!(page.headers()["cache-control"], "private, no-cache");
    let etag = page.headers()["etag"].clone();
    let cached = client
        .get(format!("{api}/renders/{key}/pages/1"))
        .header("If-None-Match", etag)
        .send()
        .await
        .unwrap();
    assert_eq!(cached.status(), 304);
    assert!(cached.bytes().await.unwrap().is_empty());
    assert_eq!(
        client
            .get(format!("{api}/renders/{key}/pages/999"))
            .header("If-None-Match", "*")
            .send()
            .await
            .unwrap()
            .status(),
        404
    );
    let located = client
        .post(format!("{api}/documents/{}/locate", document.document_id))
        .json(&LocateArgs {
            source_hash: document.source_hash.clone(),
            page: 1,
            x: -1.0,
            y: -1.0,
        })
        .send()
        .await
        .unwrap();
    let located: LocateOutcome = located.json().await.unwrap();
    assert_eq!(located.capability, LocationCapability::None);
    let mut stream = client
        .get(format!(
            "{api}/events?instanceId={}&after={}&documentId={}",
            context.instance_id, drawing_cursor, document.document_id
        ))
        .send()
        .await
        .unwrap();
    assert_eq!(stream.status(), 200);
    runtime.emit("test-event", Some(document.document_id), None, json!({}));
    let bytes = tokio::time::timeout(Duration::from_secs(2), stream.chunk())
        .await
        .unwrap()
        .unwrap()
        .unwrap();
    assert!(String::from_utf8_lossy(&bytes).contains("test-event"));
    drop(stream);
}

pub(super) async fn library_and_version_protection(
    client: &reqwest::Client,
    api: &str,
    runtime: &Runtime,
    document: &DocumentState,
    job_id: JobId,
) {
    for route in [
        format!("documents/{}", document.document_id),
        format!("documents/{}/versions", document.document_id),
        format!("jobs/{}", job_id),
        "documents".into(),
    ] {
        assert_eq!(
            client
                .get(format!("{api}/{route}"))
                .send()
                .await
                .unwrap()
                .status(),
            200
        );
    }
    let documents: DocumentPage = client
        .get(format!("{api}/documents?limit=1&offset=0"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(documents.items.len() <= 1);
    let scores: ManagementScorePage = client
        .get(format!("{api}/library/scores?limit=1&offset=0"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(scores.items[0].document_id, document.document_id);
    let preview: ManagementScorePreview = client
        .post(format!(
            "{api}/library/scores/{}/preview",
            document.document_id
        ))
        .json(&json!({"retry": false}))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(matches!(
        preview,
        ManagementScorePreview::Ready { .. }
            | ManagementScorePreview::Pending { .. }
            | ManagementScorePreview::Missing
    ));
    let versions: VersionPage = client
        .get(format!(
            "{api}/documents/{}/versions?limit=1&offset=0",
            document.document_id
        ))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(versions.items.len(), 1);
    let pending = runtime
        .library
        .create_job("version-render", Some(document.document_id), None)
        .unwrap();
    let blocked = client
        .post(format!(
            "{api}/documents/{}/versions/delete",
            document.document_id
        ))
        .json(&json!({"versionIds": [document.head_version_id]}))
        .send()
        .await
        .unwrap();
    assert_eq!(blocked.status(), 409);
    let error: Value = blocked.json().await.unwrap();
    assert!(
        error["error"]["message"]
            .as_str()
            .unwrap()
            .contains("active version tasks")
    );
    runtime
        .library
        .transition_job(
            pending.job_id,
            JobState::Queued,
            JobState::Cancelled,
            "cancelled",
            None,
            None,
        )
        .unwrap();
    let protected = client
        .post(format!(
            "{api}/documents/{}/versions/delete",
            document.document_id
        ))
        .json(&json!({"versionIds": [document.head_version_id]}))
        .send()
        .await
        .unwrap();
    assert_eq!(protected.status(), 409);
}
