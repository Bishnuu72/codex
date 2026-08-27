use super::*;
use pretty_assertions::assert_eq;

#[test]
fn placeholder_for_zero_is_empty() {
    assert_eq!(audio_placeholder(0), "");
}

#[test]
fn placeholder_for_one() {
    assert_eq!(audio_placeholder(1), "[Audio]");
}

#[test]
fn placeholder_for_many() {
    assert_eq!(audio_placeholder(3), "[Audio x3]");
}

#[test]
fn append_with_empty_message() {
    let mut msg = String::new();
    append_audio_placeholder(&mut msg, 1);
    assert_eq!(msg, "[Audio]");
}

#[test]
fn append_with_existing_message() {
    let mut msg = "hello".to_string();
    append_audio_placeholder(&mut msg, 2);
    assert_eq!(msg, "hello\n[Audio x2]");
}

#[test]
fn append_zero_does_nothing() {
    let mut msg = "hello".to_string();
    append_audio_placeholder(&mut msg, 0);
    assert_eq!(msg, "hello");
}
