use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::commands::replace_profile;
use crate::models::AppConfig;
use crate::plan::{self, Licence};
use crate::state::AppState;

pub const ENTITLEMENT: &str = "profiles.multiple";

pub struct ProfileLibrary {
    directory: PathBuf,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SavedProfile {
    pub id: Uuid,
    pub name: String,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ProfileFile {
    name: String,
    profile: AppConfig,
}

impl ProfileLibrary {
    pub fn new(config_directory: &Path) -> Self {
        Self {
            directory: config_directory.join("profiles"),
        }
    }

    fn path(&self, id: Uuid) -> PathBuf {
        self.directory.join(format!("{id}.json"))
    }

    pub fn list(&self) -> Result<Vec<SavedProfile>, String> {
        let entries = match fs::read_dir(&self.directory) {
            Ok(entries) => entries,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(error) => return Err(format!("Could not read profiles: {error}")),
        };
        let mut profiles = Vec::new();
        for entry in entries {
            let path = entry
                .map_err(|error| format!("Could not read profiles: {error}"))?
                .path();
            let Some(id) = path
                .file_stem()
                .and_then(|stem| stem.to_str())
                .and_then(|stem| Uuid::parse_str(stem).ok())
            else {
                continue;
            };
            profiles.push(SavedProfile {
                id,
                name: self.read(id)?.name,
            });
        }
        profiles.sort_by_key(|profile| profile.name.to_lowercase());
        Ok(profiles)
    }

    fn read(&self, id: Uuid) -> Result<ProfileFile, String> {
        let content = fs::read_to_string(self.path(id))
            .map_err(|error| format!("Could not read profile: {error}"))?;
        serde_json::from_str(&content).map_err(|error| format!("Could not parse profile: {error}"))
    }

    pub fn save(&self, name: &str, profile: AppConfig) -> Result<SavedProfile, String> {
        let name = name.trim();
        if name.is_empty() || name.chars().count() > 80 {
            return Err("Use 1–80 characters.".to_owned());
        }
        fs::create_dir_all(&self.directory)
            .map_err(|error| format!("Could not save profile: {error}"))?;
        let saved = SavedProfile {
            id: Uuid::new_v4(),
            name: name.to_owned(),
        };
        let content = serde_json::to_string_pretty(&ProfileFile {
            name: saved.name.clone(),
            profile,
        })
        .map_err(|error| format!("Could not serialize profile: {error}"))?;
        fs::write(self.path(saved.id), content)
            .map_err(|error| format!("Could not save profile: {error}"))?;
        Ok(saved)
    }

    pub fn profile(&self, id: Uuid) -> Result<AppConfig, String> {
        Ok(self.read(id)?.profile)
    }

    pub fn delete(&self, id: Uuid) -> Result<(), String> {
        fs::remove_file(self.path(id)).map_err(|error| format!("Could not delete profile: {error}"))
    }
}

#[tauri::command]
pub fn list_profiles(
    library: tauri::State<'_, ProfileLibrary>,
) -> Result<Vec<SavedProfile>, String> {
    library.list()
}

#[tauri::command]
pub fn save_profile(
    library: tauri::State<'_, ProfileLibrary>,
    licence: tauri::State<'_, Licence>,
    state: tauri::State<'_, AppState>,
    name: String,
) -> Result<SavedProfile, String> {
    plan::require(&licence, ENTITLEMENT)?;
    library.save(&name, state.config())
}

#[tauri::command]
pub async fn switch_profile(
    app: tauri::AppHandle,
    library: tauri::State<'_, ProfileLibrary>,
    licence: tauri::State<'_, Licence>,
    state: tauri::State<'_, AppState>,
    id: Uuid,
) -> Result<(), String> {
    plan::require(&licence, ENTITLEMENT)?;
    let profile = library.profile(id)?;
    replace_profile(app, state.inner().clone(), profile).await
}

#[tauri::command]
pub fn delete_profile(library: tauri::State<'_, ProfileLibrary>, id: Uuid) -> Result<(), String> {
    library.delete(id)
}
