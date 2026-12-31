pub const KEYS: &[(usize, &str, u32, f32, f32, f32)] = &[
    (0, "Esc", 41, 0.00, 0.0, 1.50),
    (12, "F1", 58, 1.50, 0.0, 1.00),
    (18, "F2", 59, 2.50, 0.0, 1.00),
    (24, "F3", 60, 3.50, 0.0, 1.00),
    (30, "F4", 61, 4.50, 0.0, 1.25),
    (36, "F5", 62, 5.75, 0.0, 1.00),
    (42, "F6", 63, 6.75, 0.0, 1.00),
    (48, "F7", 64, 7.75, 0.0, 1.00),
    (54, "F8", 65, 8.75, 0.0, 1.25),
    (60, "F9", 66, 10.00, 0.0, 1.00),
    (66, "F10", 67, 11.00, 0.0, 1.00),
    (72, "F11", 68, 12.00, 0.0, 1.00),
    (78, "F12", 69, 13.00, 0.0, 1.00),
    (1, "~", 53, 0.00, 1.0, 1.00),
    (7, "1", 30, 1.00, 1.0, 1.00),
    (13, "2", 31, 2.00, 1.0, 1.00),
    (19, "3", 32, 3.00, 1.0, 1.00),
    (25, "4", 33, 4.00, 1.0, 1.00),
    (31, "5", 34, 5.00, 1.0, 1.00),
    (37, "6", 35, 6.00, 1.0, 1.00),
    (43, "7", 36, 7.00, 1.0, 1.00),
    (49, "8", 37, 8.00, 1.0, 1.00),
    (55, "9", 38, 9.00, 1.0, 1.00),
    (61, "0", 39, 10.00, 1.0, 1.00),
    (67, "-", 45, 11.00, 1.0, 1.00),
    (73, "=", 46, 12.00, 1.0, 1.00),
    (79, "Back", 42, 13.00, 1.0, 2.00),
    (85, "Del", 76, 15.00, 1.0, 1.00),
    (2, "Tab", 43, 0.00, 2.0, 1.50),
    (8, "Q", 20, 1.50, 2.0, 1.00),
    (14, "W", 26, 2.50, 2.0, 1.00),
    (20, "E", 8, 3.50, 2.0, 1.00),
    (26, "R", 21, 4.50, 2.0, 1.00),
    (32, "T", 23, 5.50, 2.0, 1.00),
    (38, "Y", 28, 6.50, 2.0, 1.00),
    (44, "U", 24, 7.50, 2.0, 1.00),
    (50, "I", 12, 8.50, 2.0, 1.00),
    (56, "O", 18, 9.50, 2.0, 1.00),
    (62, "P", 19, 10.50, 2.0, 1.00),
    (68, "[", 47, 11.50, 2.0, 1.00),
    (74, "]", 48, 12.50, 2.0, 1.00),
    (80, "\\", 49, 13.50, 2.0, 1.50),
    (86, "PgUp", 75, 15.00, 2.0, 1.00),
    (3, "Caps", 57, 0.00, 3.0, 1.75),
    (9, "A", 4, 1.75, 3.0, 1.00),
    (15, "S", 22, 2.75, 3.0, 1.00),
    (21, "D", 7, 3.75, 3.0, 1.00),
    (27, "F", 9, 4.75, 3.0, 1.00),
    (33, "G", 10, 5.75, 3.0, 1.00),
    (39, "H", 11, 6.75, 3.0, 1.00),
    (45, "J", 13, 7.75, 3.0, 1.00),
    (51, "K", 14, 8.75, 3.0, 1.00),
    (57, "L", 15, 9.75, 3.0, 1.00),
    (63, ";", 51, 10.75, 3.0, 1.00),
    (69, "'", 52, 11.75, 3.0, 1.00),
    (81, "Enter", 40, 12.75, 3.0, 2.25),
    (87, "PgDn", 78, 15.00, 3.0, 1.00),
    (4, "Shift", 131072, 0.00, 4.0, 2.25),
    (10, "Z", 29, 2.25, 4.0, 1.00),
    (16, "X", 27, 3.25, 4.0, 1.00),
    (22, "C", 6, 4.25, 4.0, 1.00),
    (28, "V", 25, 5.25, 4.0, 1.00),
    (34, "B", 5, 6.25, 4.0, 1.00),
    (40, "N", 17, 7.25, 4.0, 1.00),
    (46, "M", 16, 8.25, 4.0, 1.00),
    (52, ",", 54, 9.25, 4.0, 1.00),
    (58, ".", 55, 10.25, 4.0, 1.00),
    (64, "/", 56, 11.25, 4.0, 1.00),
    (70, "Shift", 2097152, 12.25, 4.0, 1.75),
    (82, "↑", 82, 14.00, 4.0, 1.00),
    (88, "End", 77, 15.00, 4.0, 1.00),
    (5, "Ctrl", 65536, 0.00, 5.0, 1.25),
    (11, "Win", 524288, 1.25, 5.0, 1.25),
    (17, "Alt", 262144, 2.50, 5.0, 1.25),
    (35, "Space", 44, 3.75, 5.0, 6.25),
    (53, "Fn", 218103808, 10.00, 5.0, 1.00),
    (59, "Ctrl", 1048576, 11.00, 5.0, 1.00),
    (77, "←", 80, 13.00, 5.0, 1.00),
    (83, "↓", 81, 14.00, 5.0, 1.00),
    (89, "→", 79, 15.00, 5.0, 1.00),
];
pub const EXTRA: &[(&str, u32)] = &[
    ("Disabled", 0),
    ("Task manager", 0x30029),
    ("Lock screen", 0x8000f),
    ("Run", 0x80015),
    ("Desktop", 0x80007),
    ("Zoom in", 0x1002e),
    ("Zoom out", 0x1002d),
    ("Play / pause", 0x020000cd),
    ("Next track", 0x020000b5),
    ("Previous track", 0x020000b6),
    ("Stop", 0x020000b7),
    ("Volume up", 0x020000e9),
    ("Volume down", 0x020000ea),
    ("Mute", 0x020000e2),
    ("Screen brighter", 0x0200006f),
    ("Screen dimmer", 0x02000070),
    ("Media player", 0x02000183),
    ("Email", 0x0200018a),
    ("Search", 0x02000221),
    ("Browser home", 0x02000223),
    ("Browser back", 0x02000224),
    ("Browser forward", 0x02000225),
    ("Browser refresh", 0x02000227),
    ("Browser stop", 0x02000226),
    ("Bookmarks", 0x0200022a),
    ("Computer", 0x02000194),
    ("Right Alt", 0x400000),
    ("Right Win", 0x800000),
    ("Calculator", 0x02000192),
    ("Home", 74),
    ("Insert", 73),
    ("Print screen", 70),
    ("Scroll lock", 71),
    ("Pause", 72),
    ("Num lock", 83),
    ("Numpad divide", 84),
    ("Numpad multiply", 85),
    ("Numpad minus", 86),
    ("Numpad plus", 87),
    ("Numpad Enter", 88),
    ("Numpad 1", 89),
    ("Numpad 2", 90),
    ("Numpad 3", 91),
    ("Numpad 4", 92),
    ("Numpad 5", 93),
    ("Numpad 6", 94),
    ("Numpad 7", 95),
    ("Numpad 8", 96),
    ("Numpad 9", 97),
    ("Numpad 0", 98),
    ("Numpad decimal", 99),
    ("Menu", 101),
    ("F13", 104),
    ("F14", 105),
    ("F15", 106),
    ("F16", 107),
    ("F17", 108),
    ("F18", 109),
    ("F19", 110),
    ("F20", 111),
    ("F21", 112),
    ("F22", 113),
    ("F23", 114),
    ("F24", 115),
    ("Right Ctrl", 0x100000),
    ("Right Shift", 0x200000),
    ("Copy", 0x10006),
    ("Paste", 0x10019),
    ("Cut", 0x1001b),
    ("Select all", 0x10004),
    ("Redo", 0x1001c),
    ("Find", 0x10009),
    ("New tab", 0x10017),
    ("Close tab", 0x1001a),
    ("Task switcher", 0x4002b),
    ("Left click", 0x01010100),
    ("Right click", 0x01020100),
    ("Middle click", 0x01030100),
    ("Double click", 0x01010200),
    ("Mouse back", 0x01050100),
    ("Mouse forward", 0x01040100),
    ("Scroll up", 0x01080000),
    ("Scroll down", 0x01090000),
    ("Next effect", 0x08000000),
    ("LED brighter", 0x08030100),
    ("LED dimmer", 0x08030200),
    ("Faster", 0x08040100),
    ("Slower", 0x08040200),
    ("Lock Win", 0x07000001),
    ("Undo", 0x1001d),
    ("Save", 0x10016),
    ("Close window", 0x4003d),
];
pub fn physical(id: usize) -> &'static str {
    match id {
        59 => "Right Ctrl",
        70 => "Right Shift",
        _ => KEYS
            .iter()
            .find(|key| key.0 == id)
            .map_or("Unknown", |k| k.1),
    }
}
pub fn actions() -> impl Iterator<Item = (&'static str, u32)> {
    KEYS.iter()
        .filter(|k| !matches!(k.0, 59 | 70))
        .map(|k| (k.1, k.2))
        .chain(EXTRA.iter().copied())
}
pub fn name(code: u32) -> String {
    if let Some((label, _)) = actions().find(|a| a.1 == code) {
        return label.into();
    }
    if code >> 24 == 0 && code & 0xff != 0 {
        let mut text = String::new();
        for (i, m) in [
            "Ctrl", "Shift", "Alt", "Win", "RCtrl", "RShift", "RAlt", "RWin",
        ]
        .iter()
        .enumerate()
        {
            if code & (1 << (16 + i)) != 0 {
                text += m;
                text += "+"
            }
        }
        if let Some((k, _)) = actions().find(|a| a.1 == code & 255) {
            return text + k;
        }
    }
    if code >> 24 == 3 {
        return format!("Macro slot {}", 1 + (code & 255));
    }
    format!("{code:08X}")
}
pub fn parse(spec: &str) -> anyhow::Result<u32> {
    let mut n = 0;
    for part in spec.split('+') {
        let (_, v) = actions()
            .find(|a| a.0.eq_ignore_ascii_case(part))
            .ok_or_else(|| anyhow::anyhow!("Unknown assignment: {part}"))?;
        anyhow::ensure!(
            n == 0 || (n & 0xff00ffff == 0 && v >> 24 == 0),
            "Invalid shortcut"
        );
        n |= v
    }
    Ok(n)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shortcut() {
        assert_eq!(parse("Ctrl+Z").unwrap(), 0x1001d);
        assert_eq!(parse("Alt+F4").unwrap(), 0x4003d);
        assert!(parse("A+B").is_err());
    }
    #[test]
    fn distinct_positions() {
        let ids: std::collections::BTreeSet<_> = KEYS.iter().map(|k| k.0).collect();
        assert_eq!(ids.len(), KEYS.len());
        assert!(*ids.last().unwrap() < 126);
    }
}
