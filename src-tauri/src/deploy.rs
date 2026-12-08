use std::fs;
use std::path::{Path, PathBuf};

use pureportal_billing::LicenceClient;
use serde::{Deserialize, Serialize};
use tauri::AppHandle;

use crate::commands::replace_profile;
use crate::models::AppConfig;
use crate::plan::{self, Licence};
use crate::state::AppState;

pub const ENTITLEMENT: &str = "deploy.silent";
pub const DEPLOY_ARGUMENT: &str = "--deploy";
pub const LICENCE_ARGUMENT: &str = "--licence";

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct DeployFile {
    profile: AppConfig,
    licence: Option<String>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct DeployRequest {
    pub profile: PathBuf,
    pub licence: Option<PathBuf>,
}

fn value_after(arguments: &[String], name: &str) -> Option<Result<PathBuf, String>> {
    let index = arguments.iter().position(|argument| argument == name)?;
    Some(
        arguments
            .get(index + 1)
            .filter(|value| !value.starts_with("--"))
            .map(PathBuf::from)
            .ok_or_else(|| format!("{name} needs a file path")),
    )
}

pub fn request(arguments: &[String]) -> Option<Result<DeployRequest, String>> {
    let profile = value_after(arguments, DEPLOY_ARGUMENT)?;
    Some((|| {
        Ok(DeployRequest {
            profile: profile?,
            licence: value_after(arguments, LICENCE_ARGUMENT).transpose()?,
        })
    })())
}

pub fn authorize(licence: &LicenceClient, token: &str) -> Result<(), String> {
    let claims = licence
        .verify(token.trim())
        .map_err(|rejection| format!("The licence was rejected: {}", rejection.as_str()))?;
    if claims.ent.iter().any(|key| key == ENTITLEMENT) {
        Ok(())
    } else {
        Err("The licence does not include silent deploy.".to_owned())
    }
}

fn read(path: &Path, kind: &str) -> Result<String, String> {
    fs::read_to_string(path).map_err(|error| format!("Could not read the {kind}: {error}"))
}

pub fn load(request: &DeployRequest, licence: &LicenceClient) -> Result<AppConfig, String> {
    let file: DeployFile = serde_json::from_str(&read(&request.profile, "profile file")?)
        .map_err(|error| format!("Could not parse the profile file: {error}"))?;
    let token = match &request.licence {
        Some(path) => read(path, "licence file")?,
        None => file
            .licence
            .ok_or("The profile file has no licence. Pass --licence with a licence file.")?,
    };
    authorize(licence, &token)?;
    Ok(file.profile)
}

pub fn prepare(arguments: &[String], licence: &LicenceClient) -> Option<Result<AppConfig, String>> {
    request(arguments).map(|request| request.and_then(|request| load(&request, licence)))
}

pub fn apply(app: AppHandle, state: AppState, profile: AppConfig) {
    tauri::async_runtime::spawn(async move {
        if let Err(error) = replace_profile(app, state.clone(), profile).await {
            state.report_problem(error);
        }
    });
}

#[tauri::command]
pub fn export_deploy_profile(
    licence: tauri::State<'_, Licence>,
    state: tauri::State<'_, AppState>,
    path: String,
) -> Result<(), String> {
    plan::require(&licence, ENTITLEMENT)?;
    let token = licence
        .stored()
        .map_err(|error| error.to_string())?
        .and_then(|stored| stored.token);
    let content = serde_json::to_string_pretty(&DeployFile {
        profile: state.config(),
        licence: token,
    })
    .map_err(|error| format!("Could not serialize profile: {error}"))?;
    fs::write(PathBuf::from(path), content)
        .map_err(|error| format!("Could not export profile: {error}"))
}

#[cfg(test)]
#[path = "deploy_tests.rs"]
mod tests;
