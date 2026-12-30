use dbris::VectorStore;

#[test]
fn insert_then_get_returns_the_vector() {
    let mut store = VectorStore::new(3);

    assert!(store.insert("cat".to_string(), vec![0.9, 0.1, 0.3]));

    assert_eq!(store.get("cat"), Some(&vec![0.9, 0.1, 0.3]));
}

#[test]
fn insert_rejects_a_vector_of_the_wrong_length() {
    let mut store = VectorStore::new(3);

    assert!(!store.insert("short".to_string(), vec![0.9, 0.1]));
    assert!(!store.insert("long".to_string(), vec![0.9, 0.1, 0.3, 0.7]));

    assert_eq!(store.get("short"), None);
    assert_eq!(store.get("long"), None);
}

#[test]
fn insert_replaces_a_vector_with_the_same_id() {
    let mut store = VectorStore::new(2);
    store.insert("cat".to_string(), vec![0.1, 0.2]);

    assert!(store.insert("cat".to_string(), vec![0.3, 0.4]));

    assert_eq!(store.get("cat"), Some(&vec![0.3, 0.4]));
}

#[test]
fn rejected_insert_keeps_the_old_vector() {
    let mut store = VectorStore::new(2);
    store.insert("cat".to_string(), vec![0.1, 0.2]);

    assert!(!store.insert("cat".to_string(), vec![0.3]));

    assert_eq!(store.get("cat"), Some(&vec![0.1, 0.2]));
}

#[test]
fn get_returns_none_for_an_unknown_id() {
    let store = VectorStore::new(2);

    assert_eq!(store.get("cat"), None);
}

#[test]
fn delete_removes_only_the_given_vector() {
    let mut store = VectorStore::new(2);
    store.insert("cat".to_string(), vec![0.1, 0.2]);
    store.insert("dog".to_string(), vec![0.3, 0.4]);

    assert!(store.delete("cat"));

    assert_eq!(store.get("cat"), None);
    assert_eq!(store.get("dog"), Some(&vec![0.3, 0.4]));
}

#[test]
fn delete_returns_false_for_an_unknown_id() {
    let mut store = VectorStore::new(2);

    assert!(!store.delete("cat"));
}
