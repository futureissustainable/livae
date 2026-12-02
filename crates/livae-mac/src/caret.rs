//! The search fields' caret: the system insertion point in the text colour, blinking the way macOS blinks it. The
//! glowing 3 pt bar that stood in for it (the "macOS 27 Spotlight look") was removed on 03.11.2026: Mateus found its
//! size, motion and position off, and it fit neither macOS nor our styles.

use objc2_app_kit::{NSTextField, NSTextView, NSView};
use objc2_foundation::MainThreadMarker;

use crate::ui::{self, TEXT};

pub struct Caret;

impl Caret {
    /// The field's own caret; nothing is drawn over it.
    pub fn new(_mtm: MainThreadMarker, _parent: &NSView, _height: f64) -> Caret {
        Caret
    }

    /// Give the field's caret the text colour (AppKit's default follows the accent colour).
    pub fn place(&self, field: &NSTextField) {
        if let Some(editor) = field.currentEditor().and_then(|e| e.downcast::<NSTextView>().ok()) {
            editor.setInsertionPointColor(Some(&ui::rgb(TEXT)));
        }
    }
}
