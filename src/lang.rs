//! The interface language, remembered in %APPDATA%\\Seshat\\language.txt.

use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq)]
pub enum Lang {
    Zh,
    En,
}

impl Lang {
    pub fn t(self, zh: &'static str, en: &'static str) -> &'static str {
        match self {
            Lang::Zh => zh,
            Lang::En => en,
        }
    }

    pub fn load() -> Self {
        let saved = file().and_then(|f| std::fs::read_to_string(f).ok());
        if saved.is_some_and(|s| s.trim() == "zh-TW") { Lang::Zh } else { Lang::En }
    }

    /// Failing only means the next start uses the old language.
    pub fn save(self) {
        if let Some(file) = file() {
            let _ = std::fs::create_dir_all(file.with_file_name(""));
            let _ = std::fs::write(file, self.t("zh-TW", "en"));
        }
    }
}

fn file() -> Option<PathBuf> {
    Some(PathBuf::from(std::env::var_os("APPDATA")?).join("Seshat").join("language.txt"))
}
