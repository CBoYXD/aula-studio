//! Portable JSON library shared by GUI and CLI.
use crate::{home, live::Options, macros::Sequence, model::*};
use anyhow::{Result, ensure};
use std::path::{Path, PathBuf};
#[derive(Default, Clone, Copy, PartialEq)]
pub enum Kind {
    #[default]
    Keyboard,
    Effect,
    Macro,
}
impl Kind {
    pub fn entries(self) -> Result<Vec<String>> {
        let folder = self.folder()?;
        if !folder.try_exists()? {
            return Ok(vec![]);
        }
        let mut entries: Vec<_> = folder
            .read_dir()?
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|e| e == "json") && p.is_file())
            .filter_map(|p| p.file_stem()?.to_str().map(String::from))
            .filter(|n| n != "Extended" && self.file(n).is_ok())
            .collect();
        entries.sort_by_key(|name| (reserved(name), name.to_lowercase()));
        Ok(entries)
    }
    pub fn remove(self, name: &str) -> Result<()> {
        ensure!(!reserved(name), "Automatic backups are protected");
        std::fs::remove_file(self.file(name)?)?;
        Ok(())
    }
    fn folder(self) -> Result<PathBuf> {
        Ok(match self {
            Self::Keyboard => home()?,
            Self::Effect => home()?.join("presets"),
            Self::Macro => home()?.join("macros"),
        })
    }
    pub fn file(self, name: &str) -> Result<PathBuf> {
        let path = path(name)?;
        Ok(self
            .folder()?
            .join(path.file_name().expect("validated file name")))
    }
    pub fn read(self, file: &Path) -> Result<Item> {
        Ok(match self {
            Self::Keyboard => Item::Keyboard(Profile::from_file(file)?),
            Self::Effect => Item::Effect(read_json::<Options>(file)?.validate()?),
            Self::Macro => Item::Macro(Sequence::load(file)?),
        })
    }
    pub fn save_new(self, name: &str, item: &Item) -> Result<()> {
        ensure!(!reserved(name), "This name is used for automatic backups");
        ensure!(
            matches!(
                (self, item),
                (Self::Keyboard, Item::Keyboard(_))
                    | (Self::Effect, Item::Effect(_))
                    | (Self::Macro, Item::Macro(_))
            ),
            "Wrong item type"
        );
        let file = self.file(name)?;
        std::fs::create_dir_all(self.folder()?)?;
        item.export(&file)
    }
}
pub enum Item {
    Keyboard(Profile),
    Effect(Options),
    Macro(Sequence),
}
impl Item {
    pub fn export(&self, file: &Path) -> Result<()> {
        match self {
            Self::Keyboard(p) => {
                p.valid()?;
                export_new(file, p)
            }
            Self::Effect(o) => export_new(file, &o.validate()?),
            Self::Macro(s) => {
                s.encode()?;
                export_new(file, s)
            }
        }
    }
}
