mod common;

use common::{until, Fixture};
use ossia_backend::*;
use std::{path::Path, time::Duration};

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn watcher_debounces_atomic_saves_and_recovers_deleted_file() {
    let f = Fixture::new(true).await;
    let watcher = tokio::spawn(f.runtime.clone().watch());
    tokio::time::sleep(Duration::from_millis(100)).await;
    if watcher.is_finished() {
        panic!("watcher exited: {:?}", watcher.await);
    }
    for i in 0..4 {
        let path = Path::new(&f.doc.source_path).with_file_name("save.tmp");
        std::fs::write(&path, format!("\\score {{ {{ c'1 }} }} % {i}")).unwrap();
        std::fs::rename(path, &f.doc.source_path).unwrap();
    }
    let hash = ContentHash::of(&std::fs::read(&f.doc.source_path).unwrap());
    until(|| {
        f.runtime
            .library
            .get_document(f.doc.document_id)
            .unwrap()
            .last_successful_render
            .is_some_and(|r| r.source_hash == hash)
    })
    .await;
    std::fs::remove_file(&f.doc.source_path).unwrap();
    tokio::time::sleep(Duration::from_millis(400)).await;
    let hash = f.save(b"\\score { { g'1 } }");
    until(|| {
        f.runtime
            .library
            .get_document(f.doc.document_id)
            .unwrap()
            .last_successful_render
            .is_some_and(|r| r.source_hash == hash)
    })
    .await;
    f.runtime.stop().unwrap();
    watcher.await.unwrap().unwrap();
    f.finish().await;
}
