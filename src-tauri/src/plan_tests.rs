use super::*;
use crate::test_licence::{NOW, client, directory, token};

#[test]
fn free_plan_locks_paid_features() {
    let directory = directory("plan-free");
    let licence = client(&directory, None);
    assert_eq!(
        require(&licence, "profiles.multiple").unwrap_err(),
        "This feature needs Plus."
    );
    let view = plan_view(&licence, licence.current().unwrap());
    assert_eq!(view.plan, Plan::Free);
    assert!(!view.offers.is_empty());
    std::fs::remove_dir_all(directory).unwrap();
}

#[test]
fn granted_token_unlocks_paid_features() {
    let directory = directory("plan-granted");
    let licence = client(
        &directory,
        Some(token(&["profiles.multiple", "deploy.silent"], NOW + 86_400)),
    );
    require(&licence, "profiles.multiple").unwrap();
    require(&licence, "deploy.silent").unwrap();
    assert_eq!(
        plan_view(&licence, licence.current().unwrap()).plan,
        Plan::Plus
    );
    std::fs::remove_dir_all(directory).unwrap();
}

#[test]
fn expired_token_falls_back_to_free_and_keeps_the_holder() {
    let directory = directory("plan-expired");
    let licence = client(
        &directory,
        Some(token(&["profiles.multiple"], NOW - 86_400)),
    );
    assert!(require(&licence, "profiles.multiple").is_err());
    assert_eq!(
        plan_view(&licence, licence.current().unwrap()).plan,
        Plan::Free
    );
    assert_eq!(licence.stored().unwrap().unwrap().holder_id, "hld_test");
    std::fs::remove_dir_all(directory).unwrap();
}

#[test]
fn links_point_to_the_hub_pages_of_prep_my_windows() {
    assert_eq!(
        PlanLink::Eula.url(),
        "https://account.pureportal.io/legal/eula/prep-my-windows"
    );
    assert_eq!(
        PlanLink::Manage.url(),
        "https://account.pureportal.io/apps/prep-my-windows"
    );
}
