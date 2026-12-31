use super::*;

fn archive(source: &[u8]) -> tempfile::NamedTempFile {
    let mut file = tempfile::Builder::new()
        .suffix(".ossia")
        .tempfile()
        .unwrap();
    ScorePackage::basic(
        source.to_vec(),
        "草稿".into(),
        "Draft".into(),
        Default::default(),
    )
    .unwrap()
    .write(file.as_file_mut())
    .unwrap();
    file
}

fn open(rt: &Runtime, path: &Path, confirm: Option<ContentHash>) -> Result<Value> {
    crate::ipc::dispatch(
        rt,
        "score-package.open",
        json!({"path":path,"confirm":confirm}),
    )
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn file_confirmation_binds_the_whole_zip_and_duplicate_opens_share_a_document() {
    let f = crate::common::Fixture::new(true).await;
    let file = archive(b"% new draft");
    let path = file.path();
    let preview = open(&f.runtime, path, None).unwrap();
    let digest: ContentHash = decode(preview["digest"].clone()).unwrap();
    assert!(
        open(
            &f.runtime,
            archive(b"% changed").path(),
            Some(digest.clone())
        )
        .is_err()
    );
    let submit = || {
        let rt = f.runtime.clone();
        let path = path.to_owned();
        let confirm = digest.clone();
        tokio::task::spawn_blocking(move || open(&rt, &path, Some(confirm)).unwrap())
    };
    let (a, b) = tokio::join!(submit(), submit());
    let result = a.unwrap();
    assert_eq!(result, b.unwrap());
    let id: DocumentId = decode(result["documentId"].clone()).unwrap();
    let doc = f.runtime.library.get_document(id).unwrap();
    assert!(doc.head_version_id.is_some());
    assert_eq!(open(&f.runtime, path, None).unwrap(), result);
    std::fs::write(doc.source_path, b"% local edit").unwrap();
    assert!(open(&f.runtime, path, None).unwrap()["digest"].is_string());
    f.finish().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "requires OSSIA_TEST_LILYPOND_ROOT with the locked LilyPond distribution"]
async fn native_broken_zip_source_survives_as_editable_draft() {
    let home = tempfile::tempdir().unwrap();
    let root = PathBuf::from(std::env::var_os("OSSIA_TEST_LILYPOND_ROOT").unwrap());
    let engine = Arc::new(
        ossia_engine::Engine::verify(&root, &home.path().join("scratch"), &RunContext::default())
            .unwrap(),
    );
    let path = home.path().join("library");
    let rt = Runtime::new(
        Library::open(&path).unwrap(),
        engine,
        "http://127.0.0.1:3211".into(),
    );
    let scheduler = tokio::spawn(rt.clone().schedule());
    let source = b"\\version \"2.27.6\"\n\\score { \\undefinedCommand";
    let file = archive(source);
    let digest = decode(open(&rt, file.path(), None).unwrap()["digest"].clone()).unwrap();
    let importer = rt.clone();
    let result = tokio::task::spawn_blocking(move || open(&importer, file.path(), Some(digest)))
        .await
        .unwrap()
        .unwrap();
    let id: DocumentId = decode(result["documentId"].clone()).unwrap();
    let doc = rt.library.get_document(id).unwrap();
    assert!(doc.head_version_id.is_none());
    assert_eq!(doc.last_check.unwrap().state, JobState::Error);
    rt.stop().unwrap();
    scheduler.await.unwrap();
    drop(rt);
    let library = Library::open(&path).unwrap();
    assert_eq!(library.source_snapshot(id).unwrap().bytes(), source);
}

#[tokio::test]
async fn package_errors_distinguish_legacy_versions_corruption_and_confirmation() {
    use std::io::Write;
    let f = crate::common::Fixture::new(true).await;
    let file = archive(b"% draft");
    let path = file.path();
    let changed = open(&f.runtime, path, Some(ContentHash::of(b"other"))).unwrap_err();
    assert!(changed.detail.is_none());
    for (v, reason) in [(0, "packageTooOld"), (2, "packageTooNew")] {
        let mut gzip = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
        write!(gzip, "{}", json!({"v":v,"differentSchema":true})).unwrap();
        std::fs::write(path, gzip.finish().unwrap()).unwrap();
        let error = open(&f.runtime, path, None).unwrap_err();
        assert_eq!(error.code, ErrorCode::UnsupportedSource);
        assert_eq!(
            error.detail,
            Some(json!({"reason":reason,"version":v,"supportedVersion":1}))
        );
    }
    for bytes in [b"".as_slice(), b"PK\x03\x04", b"\x1f\x8b", b"garbage"] {
        std::fs::write(path, bytes).unwrap();
        let error = open(&f.runtime, path, None).unwrap_err();
        assert!(matches!(
            error.code,
            ErrorCode::InvalidInput | ErrorCode::InvalidRequest
        ));
        assert_eq!(error.detail, Some(json!({"reason":"packageInvalid"})));
    }
    f.finish().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn agent_import_previews_confirms_and_reuses_local_packages() {
    let f = crate::common::Fixture::new(true).await;
    let file = archive(b"% agent draft");
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("test.OSSIA");
    std::fs::copy(file.path(), &path).unwrap();
    let import = |args: Value| {
        let result = crate::ipc::dispatch(&f.runtime, "import", args.clone())?;
        crate::agent_response::compact("import", &args, result)
    };
    let args = json!({"path":path});
    let preview = import(args.clone()).unwrap();
    assert_eq!(preview["kind"], "score-package");
    assert_eq!(preview["state"], "needs-confirmation");
    assert!(preview.get("documentId").is_none());
    assert_eq!(
        preview["confirmation"],
        open(&f.runtime, &path, None).unwrap()["digest"]
    );
    let confirmation = preview["confirmation"].as_str().unwrap();
    assert!(import(json!({"path":path,"format":"ly"})).is_err());
    assert!(import(json!({"path":path,"waitMs":0})).is_err());
    assert!(
        import(json!({"path":archive(b"% changed").path(),"confirmation":confirmation})).is_err()
    );
    let result = import(json!({"path":path,"confirmation":confirmation})).unwrap();
    assert_eq!(result["state"], "done");
    assert_eq!(
        result["documentId"],
        open(&f.runtime, &path, None).unwrap()["documentId"]
    );
    assert!(result["documentId"].is_string());
    assert_eq!(import(args).unwrap(), result);
    f.finish().await;
}
