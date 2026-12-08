use venator_core::domain::{Course, Lesson, LessonStatus, SourceKind, SourceRef};
use venator_core::{unix_millis, CourseStore};
use venator_store::SqliteStore;

#[test]
fn course_and_lesson_round_trip() {
    let store = SqliteStore::open_in_memory().expect("db");
    let now = unix_millis();
    let course = Course {
        id: None,
        title: "Rust Course".into(),
        description: "desc".into(),
        tags: vec!["rust".into()],
        created_at_ms: now,
        updated_at_ms: now,
    };
    let cid = store.save_course(&course).expect("save course");
    let got = store.get_course(cid).expect("get").expect("exists");
    assert_eq!(got.title, "Rust Course");
    let courses = store.list_courses(10).expect("list");
    assert_eq!(courses.len(), 1);

    let lesson = Lesson {
        id: None,
        course_id: Some(cid),
        title: "Lesson 1".into(),
        source: SourceRef {
            kind: SourceKind::LocalFile,
            uri: "C:/tmp/a.mp4".into(),
            title: Some("a.mp4".into()),
            accessible: true,
        },
        status: LessonStatus::Ready,
        note_id: None,
        error: None,
        progress_pct: 100,
        section_id: None,
        position: 0,
        created_at_ms: now,
        updated_at_ms: now,
    };
    let lid = store.save_lesson(&lesson).expect("save lesson");
    let got = store.get_lesson(lid).expect("get").expect("exists");
    assert_eq!(got.title, "Lesson 1");
    assert_eq!(got.course_id, Some(cid));
    let lessons = store.list_lessons(Some(cid), 10).expect("list");
    assert_eq!(lessons.len(), 1);
}

#[test]
fn lesson_artifact_versioned_round_trip() {
    let store = SqliteStore::open_in_memory().expect("db");
    let now = unix_millis();
    let cid = store
        .save_course(&Course {
            id: None,
            title: "C".into(),
            description: "".into(),
            tags: vec![],
            created_at_ms: now,
            updated_at_ms: now,
        })
        .unwrap();
    let lid = store
        .save_lesson(&Lesson {
            id: None,
            course_id: Some(cid),
            title: "L".into(),
            source: SourceRef {
                kind: SourceKind::LocalFile,
                uri: "x".into(),
                title: None,
                accessible: true,
            },
            status: LessonStatus::Ready,
            note_id: None,
            error: None,
            progress_pct: 100,
            section_id: None,
            position: 0,
            created_at_ms: now,
            updated_at_ms: now,
        })
        .unwrap();
    let v1 = store
        .save_lesson_artifact(&venator_core::domain::LessonArtifact {
            id: None,
            lesson_id: lid,
            kind: "lesson_markdown".into(),
            provenance: venator_core::ContentOrigin::SourceDerived,
            version: 0,
            content: "v1".into(),
            model_name: None,
            created_at_ms: now,
            updated_at_ms: now,
        })
        .unwrap();
    let v2 = store
        .save_lesson_artifact(&venator_core::domain::LessonArtifact {
            id: None,
            lesson_id: lid,
            kind: "lesson_markdown".into(),
            provenance: venator_core::ContentOrigin::SourceDerived,
            version: 0,
            content: "v2".into(),
            model_name: None,
            created_at_ms: now,
            updated_at_ms: now,
        })
        .unwrap();
    assert_eq!(v1, 1);
    assert_eq!(v2, 2);
    let got = store
        .get_latest_lesson_artifact(lid, "lesson_markdown")
        .unwrap()
        .unwrap();
    assert_eq!(got.version, 2);
    assert_eq!(got.content, "v2");
    assert_eq!(got.provenance, venator_core::ContentOrigin::SourceDerived);
}

#[test]
fn study_items_and_progress_round_trip() {
    let store = SqliteStore::open_in_memory().expect("db");
    let now = unix_millis();
    let cid = store
        .save_course(&Course {
            id: None,
            title: "C".into(),
            description: "".into(),
            tags: vec![],
            created_at_ms: now,
            updated_at_ms: now,
        })
        .unwrap();
    let lid = store
        .save_lesson(&Lesson {
            id: None,
            course_id: Some(cid),
            title: "L".into(),
            source: SourceRef {
                kind: SourceKind::LocalFile,
                uri: "x".into(),
                title: None,
                accessible: true,
            },
            status: LessonStatus::Ready,
            note_id: None,
            error: None,
            progress_pct: 100,
            section_id: None,
            position: 0,
            created_at_ms: now,
            updated_at_ms: now,
        })
        .unwrap();
    let item = venator_core::domain::StudyItem {
        id: None,
        lesson_id: Some(lid),
        course_id: Some(cid),
        kind: "flashcard".into(),
        front: "Q".into(),
        back: "A".into(),
        options: vec![],
        answer: "".into(),
        provenance: venator_core::ContentOrigin::SourceDerived,
        status: "active".into(),
        created_at_ms: now,
        updated_at_ms: now,
    };
    let id = store.save_study_item(&item).unwrap();
    assert!(id > 0);
    let items = store
        .list_study_items(Some(lid), None, Some("flashcard"), 10)
        .unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].front, "Q");
    store
        .save_lesson_progress(&venator_core::domain::LessonProgress {
            lesson_id: lid,
            completed: true,
            last_score: Some(80),
            notes: "ok".into(),
            updated_at_ms: now,
        })
        .unwrap();
    let p = store.get_lesson_progress(lid).unwrap().unwrap();
    assert!(p.completed);
    assert_eq!(p.last_score, Some(80));

    // The lesson row must reflect completion too, because the UI lists
    // lessons (not progress records) and reads progress_pct from there.
    let lesson = store.get_lesson(lid).unwrap().unwrap();
    assert_eq!(
        lesson.progress_pct, 100,
        "completion must sync to lessons.progress_pct"
    );
    let listed = store.list_lessons(Some(cid), 10).unwrap();
    assert_eq!(listed[0].progress_pct, 100);

    // Marking incomplete must clear it again, not leave a stale 100%.
    store
        .save_lesson_progress(&venator_core::domain::LessonProgress {
            lesson_id: lid,
            completed: false,
            last_score: None,
            notes: String::new(),
            updated_at_ms: now + 1,
        })
        .unwrap();
    assert_eq!(store.get_lesson(lid).unwrap().unwrap().progress_pct, 0);
}

#[test]
fn lesson_progress_survives_reopen() {
    let dir = std::env::temp_dir().join(format!("venator-progress-{}", unix_millis()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("store.db");
    let now = unix_millis();

    let lid = {
        let store = SqliteStore::open(&path).expect("db");
        let cid = store
            .save_course(&Course {
                id: None,
                title: "C".into(),
                description: String::new(),
                tags: vec![],
                created_at_ms: now,
                updated_at_ms: now,
            })
            .unwrap();
        let lid = store
            .save_lesson(&Lesson {
                id: None,
                course_id: Some(cid),
                title: "L".into(),
                source: SourceRef {
                    kind: SourceKind::LocalFile,
                    uri: "C:/tmp/a.mp4".into(),
                    title: None,
                    accessible: true,
                },
                status: LessonStatus::Ready,
                note_id: None,
                error: None,
                progress_pct: 0,
                section_id: None,
                position: 0,
                created_at_ms: now,
                updated_at_ms: now,
            })
            .unwrap();
        store
            .save_lesson_progress(&venator_core::domain::LessonProgress {
                lesson_id: lid,
                completed: true,
                last_score: None,
                notes: "done".into(),
                updated_at_ms: now,
            })
            .unwrap();
        lid
    };

    // Re-open the same file: this is the restart-persistence check.
    let store = SqliteStore::open(&path).expect("reopen");
    let p = store
        .get_lesson_progress(lid)
        .unwrap()
        .expect("progress row");
    assert!(p.completed);
    assert_eq!(p.notes, "done");
    assert_eq!(store.get_lesson(lid).unwrap().unwrap().progress_pct, 100);

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn sections_topics_and_lesson_assignment_round_trip() {
    let store = SqliteStore::open_in_memory().expect("db");
    let now = unix_millis();
    let cid = store
        .save_course(&Course {
            id: None,
            title: "C".into(),
            description: "".into(),
            tags: vec![],
            created_at_ms: now,
            updated_at_ms: now,
        })
        .unwrap();
    let sid = store
        .save_section(&venator_core::domain::Section {
            id: None,
            course_id: cid,
            title: "S1".into(),
            position: 1,
            created_at_ms: now,
            updated_at_ms: now,
        })
        .unwrap();
    assert!(sid > 0);
    let mut lesson = Lesson {
        id: None,
        course_id: Some(cid),
        title: "L1".into(),
        source: SourceRef {
            kind: SourceKind::LocalFile,
            uri: "x".into(),
            title: None,
            accessible: true,
        },
        status: LessonStatus::Ready,
        note_id: None,
        error: None,
        progress_pct: 100,
        section_id: Some(sid),
        position: 2,
        created_at_ms: now,
        updated_at_ms: now,
    };
    let lid = store.save_lesson(&lesson).unwrap();
    lesson.id = Some(lid);
    let got_l = store.get_lesson(lid).unwrap().unwrap();
    assert_eq!(got_l.section_id, Some(sid));
    assert_eq!(got_l.position, 2);
    let tid = store
        .save_topic(&venator_core::domain::Topic {
            id: None,
            lesson_id: lid,
            title: "T1".into(),
            position: 1,
            created_at_ms: now,
            updated_at_ms: now,
        })
        .unwrap();
    let topics = store.list_topics(lid).unwrap();
    assert_eq!(topics.len(), 1);
    assert_eq!(topics[0].id, Some(tid));
    let sections = store.list_sections(cid).unwrap();
    assert_eq!(sections.len(), 1);
    assert_eq!(sections[0].title, "S1");
    // delete section keeps lesson but nulls section_id (ON DELETE SET NULL)
    assert!(store.delete_section(sid).unwrap());
    let got_after = store.get_lesson(lid).unwrap().unwrap();
    assert_eq!(got_after.section_id, None);
    assert!(store.delete_topic(tid).unwrap());
    assert!(store.list_topics(lid).unwrap().is_empty());
}
