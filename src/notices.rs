//! Keep the same notices available offline in the GUI and either executable.
pub const DISCLAIMER: &str =
    "Independent configurator for AULA F75. Not affiliated with or endorsed by AULA.";

pub const DOCUMENTS: &[(&str, &str)] = &[
    ("Aula Studio", include_str!("../LICENSE")),
    ("F75 CLI", include_str!("../licenses/aula-f75-MIT.txt")),
    (
        "F75 protocol notes",
        include_str!("../licenses/f75-protocol-MIT.txt"),
    ),
    ("Dependencies", include_str!("../licenses/THIRD_PARTY.txt")),
    (
        "Supplemental notices",
        include_str!("../licenses/SUPPLEMENTAL-NOTICES.txt"),
    ),
];

pub fn write_all(mut out: impl std::io::Write) -> std::io::Result<()> {
    writeln!(out, "{DISCLAIMER}")?;
    for (name, text) in DOCUMENTS {
        writeln!(out, "\n{name}\n\n{text}")?;
    }
    Ok(())
}
