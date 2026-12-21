//! The installed fonts, and Windows' names for characters.

use crate::lang::Lang;
use eframe::egui::FontData;
use fontdb::{Database, ID};
use std::sync::Arc;
use ttf_parser::Language;

pub struct Face {
    pub id: ID,
    /// The full name (family and style), in the interface language if the font has one.
    pub name: String,
    /// Every name of the font in lower case, for the search box.
    pub search: String,
}

/// Every installed font face, sorted by name.
pub fn list(db: &Database, lang: Lang) -> Vec<Face> {
    let mut faces: Vec<Face> = db
        .faces()
        .map(|info| {
            // (language, name) of the full names (name ID 4).
            let names: Vec<(Language, String)> = db
                .with_face_data(info.id, |data, index| {
                    let face = ttf_parser::Face::parse(data, index).ok()?;
                    let full = face.names().into_iter().filter(|n| n.name_id == ttf_parser::name_id::FULL_NAME);
                    Some(full.filter_map(|n| Some((n.language(), n.to_string()?))).collect())
                })
                .flatten()
                .unwrap_or_default();
            let find = |language| names.iter().find(|(l, _)| *l == language);
            let name = (lang == Lang::Zh)
                .then(|| find(Language::Chinese_Taiwan))
                .flatten()
                .or_else(|| find(Language::English_UnitedStates))
                .or_else(|| names.first())
                .map_or_else(|| info.post_script_name.clone(), |(_, name)| name.clone());
            let all = names.iter().map(|(_, n)| n).chain(info.families.iter().map(|(n, _)| n));
            let search = all.fold(name.to_lowercase(), |s, n| s + "\n" + &n.to_lowercase());
            Face { id: info.id, name, search }
        })
        .collect();
    faces.sort_by_cached_key(|f| f.name.to_lowercase());
    faces
}

pub fn data(db: &Database, id: ID) -> Option<FontData> {
    db.with_face_data(id, |data, index| FontData::from_blob(Arc::new(data.to_vec()), index))
}

// What Windows' own Character Map uses.
#[link(name = "getuname", kind = "raw-dylib")]
unsafe extern "system" {
    fn GetUName(ch: u16, buffer: *mut u16) -> i32;
}

/// "U+0041"
pub fn char_code(c: char) -> String {
    format!("U+{:04X}", c as u32)
}

/// "U+0041 Latin Capital Letter A", the name in whatever language Windows gives.
pub fn char_name(c: char) -> String {
    let code = char_code(c);
    // shortcut: GetUName only knows U+0000..=U+FFFF, use the unicode_names2 crate if emoji need names.
    let Ok(ch) = u16::try_from(c as u32) else { return code };
    let mut buffer = [0u16; 1024];
    // SAFETY: writes one NUL-terminated name; the longest Unicode name is under 100 characters.
    unsafe { GetUName(ch, buffer.as_mut_ptr()) };
    let len = buffer.iter().position(|&u| u == 0).unwrap_or(0);
    format!("{code} {}", String::from_utf16_lossy(&buffer[..len]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn installed_fonts_and_names() {
        let mut db = Database::new();
        db.load_system_fonts();
        let faces = list(&db, Lang::Zh);
        assert!(faces.iter().all(|f| !f.name.is_empty()));
        let bold = faces.iter().find(|f| f.search.contains("arial bold italic")).expect("Arial ships with Windows");
        assert!(!data(&db, bold.id).unwrap().bytes().is_empty());

        let has = |lang, name| list(&db, lang).iter().any(|f| f.name == name);
        assert!(has(Lang::Zh, "微軟正黑體") && has(Lang::En, "Microsoft JhengHei"));

        assert!(char_name('A').starts_with("U+0041 ") && char_name('A').len() > 8);
        assert_eq!(char_name('😀'), "U+1F600");
        println!("{} faces, {}, {}", faces.len(), char_name('A'), char_name('永'));
    }
}
