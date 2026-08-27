//! Audio display helpers for the TUI.
//!
//! Audio inputs are currently surfaced as textual placeholders in the transcript
//! because the TUI has no native audio playback. This module centralizes the
//! placeholder formatting so pending-steer deduplication, display construction,
//! and history rendering stay consistent.

/// Returns the placeholder text for a given audio count.
///
/// - 0  -> `""` (no placeholder)
/// - 1  -> `"[Audio]"`
/// - n>1 -> `"[Audio xN]"`
pub(crate) fn audio_placeholder(count: usize) -> String {
    match count {
        0 => String::new(),
        1 => "[Audio]".to_string(),
        n => format!("[Audio x{n}]"),
    }
}

/// Appends the audio placeholder to `message` with a separating newline when
/// needed. Does nothing when `count` is zero.
pub(crate) fn append_audio_placeholder(message: &mut String, count: usize) {
    if count == 0 {
        return;
    }
    if !message.is_empty() {
        message.push('\n');
    }
    message.push_str(&audio_placeholder(count));
}

#[cfg(test)]
#[path = "audio_display_tests.rs"]
mod tests;
