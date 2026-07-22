use crate::model::Items;
use std::path::Path;

const DATA_FILE: &str = "mel_data.json";
const TMP_FILE: &str = "mel_data.json.tmp";

pub fn load() -> Items {
    if !Path::new(DATA_FILE).exists() {
        return Items::new();
    }

    match std::fs::read_to_string(DATA_FILE) {
        Ok(content) => match serde_json::from_str(&content) {
            Ok(items) => items,
            Err(e) => {
                eprintln!("warning: failed to parse {}: {}. Starting fresh.", DATA_FILE, e);
                Items::new()
            }
        },
        Err(e) => {
            eprintln!("warning: failed to read {}: {}. Starting fresh.", DATA_FILE, e);
            Items::new()
        }
    }
}

pub fn save(items: &Items) -> Result<(), String> {
    let json =
        serde_json::to_string_pretty(items).map_err(|e| format!("serialization error: {e}"))?;
    std::fs::write(TMP_FILE, &json).map_err(|e| format!("write error: {e}"))?;
    let _ = std::fs::remove_file(DATA_FILE);
    std::fs::rename(TMP_FILE, DATA_FILE).map_err(|e| format!("rename error: {e}"))?;
    Ok(())
}
