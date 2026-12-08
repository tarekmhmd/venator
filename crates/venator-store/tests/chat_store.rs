use venator_core::domain::{ContentOrigin, Conversation, ConversationKind, Message, MessageRole};
use venator_core::{unix_millis, ChatStore};
use venator_store::SqliteStore;

#[test]
fn conversation_and_messages_round_trip() {
    let store = SqliteStore::open_in_memory().expect("db");
    let now = unix_millis();
    let c = Conversation {
        id: None,
        title: "Test".into(),
        kind: ConversationKind::General,
        course_id: None,
        pinned: false,
        archived: false,
        created_at_ms: now,
        updated_at_ms: now,
    };
    let cid = store.save_conversation(&c).expect("save");
    let got = store.get_conversation(cid).expect("get").expect("exists");
    assert_eq!(got.title, "Test");
    let m = Message {
        id: None,
        conversation_id: cid,
        role: MessageRole::User,
        content: "hello".into(),
        provenance: ContentOrigin::UserProvided,
        created_at_ms: now,
    };
    store.save_message(&m).expect("msg");
    let msgs = store.list_messages(cid, 100).expect("list");
    assert_eq!(msgs.len(), 1);
    assert_eq!(msgs[0].content, "hello");
}
