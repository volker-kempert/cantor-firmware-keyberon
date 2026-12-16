//! Translation of the PC (Windows/Linux, German layout) key codes into what
//! macOS with its German layout expects for the same result.
//!
//! The layout is written for PCs. In Mac mode every USB report is rewritten:
//! - AltGr symbols (`RAlt` + key) become the corresponding Option combinations.
//! - `Home`/`End` become Cmd+Left/Right (start/end of line).
//! - Gui + arrow becomes Ctrl+Option+Cmd + arrow, which macOS can bind to window
//!   tiling (App Shortcuts). The real Fn+Ctrl+arrow cannot be sent, as Fn is not
//!   a standard HID key.

use keyberon::key_code::KbHidReport;
use keyberon::key_code::KeyCode::{self, *};

/// More simultaneous key codes than a boot keyboard report can hold anyway.
const MAX_KEYS: usize = 16;

/// Option combination for an AltGr key on macOS: (key, needs Shift).
fn altgr_to_option(kc: KeyCode) -> (KeyCode, bool) {
    match kc {
        Kb8 => (Kb5, false),         // [
        Kb9 => (Kb6, false),         // ]
        Kb7 => (Kb8, false),         // {
        Kb0 => (Kb9, false),         // }
        NonUsBslash => (Kb7, false), // |
        Minus => (Kb7, true),        // \
        RBracket => (N, false),      // ~ (dead key on macOS)
        Q => (L, false),             // @
        kc => (kc, false),           // e.g. E for €: identical
    }
}

fn is_arrow(kc: KeyCode) -> bool {
    matches!(kc, Up | Down | Left | Right)
}

/// Build the USB report for macOS from the key codes of the PC layout.
pub fn translate<I: IntoIterator<Item = KeyCode>>(keycodes: I) -> KbHidReport {
    let mut buf = [No; MAX_KEYS];
    let mut len = 0;
    for kc in keycodes {
        if len == MAX_KEYS {
            return core::iter::once(ErrorRollOver).collect();
        }
        buf[len] = kc;
        len += 1;
    }
    let keys = &buf[..len];

    let altgr = keys.contains(&RAlt);
    let gui = keys.contains(&LGui) || keys.contains(&RGui);
    let tiling = gui && keys.iter().any(|&kc| is_arrow(kc));

    let mut report = KbHidReport::default();
    if tiling {
        report.pressed(LCtrl);
        report.pressed(LAlt);
    }
    for &kc in keys {
        match kc {
            RAlt => report.pressed(LAlt),
            Home => {
                report.pressed(LGui);
                report.pressed(Left);
            }
            End => {
                report.pressed(LGui);
                report.pressed(Right);
            }
            kc if altgr => {
                let (kc, shift) = altgr_to_option(kc);
                if shift {
                    report.pressed(LShift);
                }
                report.pressed(kc);
            }
            kc => report.pressed(kc),
        }
    }
    report
}
