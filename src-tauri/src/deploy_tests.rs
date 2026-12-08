use super::*;
use crate::test_licence::{NOW, client, directory, token};

fn arguments(values: &[&str]) -> Vec<String> {
    std::iter::once("prep-my-windows.exe")
        .chain(values.iter().copied())
        .map(str::to_owned)
        .collect()
}

fn write_profile(directory: &Path, licence: Option<String>) -> PathBuf {
    let path = directory.join("deploy.json");
    let content = serde_json::to_string(&DeployFile {
        profile: AppConfig {
            active_hours_start: 7,
            ..AppConfig::default()
        },
        licence,
    })
    .unwrap();
    fs::write(&path, content).unwrap();
    path
}

#[test]
fn arguments_without_deploy_start_normally() {
    assert_eq!(request(&arguments(&["--background"])), None);
}

#[test]
fn deploy_arguments_need_a_path() {
    assert!(request(&arguments(&["--deploy"])).unwrap().is_err());
    assert!(
        request(&arguments(&["--deploy", "a.json", "--licence"]))
            .unwrap()
            .is_err()
    );
    assert_eq!(
        request(&arguments(&["--deploy", "a.json", "--licence", "b.jwt"])),
        Some(Ok(DeployRequest {
            profile: PathBuf::from("a.json"),
            licence: Some(PathBuf::from("b.jwt")),
        }))
    );
}

#[test]
fn embedded_licence_with_silent_deploy_applies_the_profile() {
    let directory = directory("deploy-embedded");
    let licence = client(&directory, None);
    let profile = write_profile(&directory, Some(token(&["deploy.silent"], NOW + 86_400)));
    let config = prepare(
        &arguments(&["--deploy", profile.to_str().unwrap()]),
        &licence,
    )
    .unwrap()
    .unwrap();
    assert_eq!(config.active_hours_start, 7);
    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn licence_file_overrides_the_embedded_licence() {
    let directory = directory("deploy-file");
    let licence = client(&directory, None);
    let profile = write_profile(&directory, None);
    let licence_file = directory.join("licence.jwt");
    fs::write(&licence_file, token(&["deploy.silent"], NOW + 86_400)).unwrap();
    assert!(
        prepare(
            &arguments(&[
                "--deploy",
                profile.to_str().unwrap(),
                "--licence",
                licence_file.to_str().unwrap(),
            ]),
            &licence,
        )
        .unwrap()
        .is_ok()
    );
    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn deploy_is_rejected_without_a_valid_silent_deploy_licence() {
    let directory = directory("deploy-rejected");
    let licence = client(&directory, None);
    let missing = write_profile(&directory, None);
    assert!(
        load(
            &DeployRequest {
                profile: missing,
                licence: None
            },
            &licence
        )
        .is_err()
    );
    let expired = write_profile(&directory, Some(token(&["deploy.silent"], NOW - 86_400)));
    assert!(
        load(
            &DeployRequest {
                profile: expired,
                licence: None
            },
            &licence
        )
        .is_err()
    );
    let other = write_profile(
        &directory,
        Some(token(&["profiles.multiple"], NOW + 86_400)),
    );
    assert_eq!(
        load(
            &DeployRequest {
                profile: other,
                licence: None
            },
            &licence
        )
        .unwrap_err(),
        "The licence does not include silent deploy."
    );
    fs::remove_dir_all(directory).unwrap();
}
