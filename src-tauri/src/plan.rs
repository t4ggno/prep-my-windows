use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use pureportal_billing::catalog::{self, Channel, ChannelOffer, Plan};
use pureportal_billing::{
    CHECKOUT_POLL_INTERVAL, CHECKOUT_POLL_TIMEOUT, DEFAULT_HUB_URL, DESKTOP_REFRESH_INTERVAL,
    Environment, FileCredentialStore, HubClient, LicenceClient, LicenceClientConfig, LicenceState,
};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, State};
use tauri_plugin_opener::OpenerExt;

pub const SLUG: &str = "prep-my-windows";
const RESTORE_POLL_INTERVAL: Duration = Duration::from_secs(10);
const RESTORE_POLL_TIMEOUT: Duration = Duration::from_secs(120);

pub type Licence = Arc<LicenceClient>;

pub(crate) fn hub_url() -> &'static str {
    option_env!("PUREPORTAL_ACCOUNT_URL").unwrap_or(DEFAULT_HUB_URL)
}

fn environment() -> Environment {
    match option_env!("PUREPORTAL_ACCOUNT_ENV") {
        Some("test") => Environment::Test,
        _ => Environment::Live,
    }
}

pub fn licence_client(config_directory: &Path) -> Result<LicenceClient, String> {
    let app = catalog::app(SLUG).ok_or("The billing catalogue does not list prep-my-windows.")?;
    let name = std::env::var("COMPUTERNAME").unwrap_or_else(|_| app.name.clone());
    let mut config = LicenceClientConfig::new(
        app,
        name,
        Channel::Web,
        environment(),
        Arc::new(FileCredentialStore::in_data_dir(config_directory)),
    )
    .map_err(|error| error.to_string())?;
    config.hub = HubClient::new(hub_url()).map_err(|error| error.to_string())?;
    LicenceClient::new(config).map_err(|error| error.to_string())
}

pub fn start_refreshing(licence: Licence) {
    tauri::async_runtime::spawn(async move {
        loop {
            if licence.stored().is_ok_and(|stored| stored.is_some())
                && let Err(error) = licence.refresh().await
            {
                eprintln!("Licence refresh failed: {error}");
            }
            tokio::time::sleep(DESKTOP_REFRESH_INTERVAL).await;
        }
    });
}

pub fn require(licence: &LicenceClient, entitlement: &str) -> Result<(), String> {
    licence
        .current()
        .map_err(|error| error.to_string())?
        .snapshot
        .require(entitlement)
        .map_err(|_| "This feature needs Plus.".to_owned())
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanView {
    plan: Plan,
    entitlements: Vec<String>,
    offers: Vec<ChannelOffer>,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PlanLink {
    Manage,
    Terms,
    Privacy,
    Eula,
    DeleteAccount,
    Product,
}

impl PlanLink {
    fn url(self) -> String {
        let hub = hub_url();
        match self {
            PlanLink::Manage => format!("{hub}/apps/{SLUG}"),
            PlanLink::Terms => format!("{hub}/legal/terms/{SLUG}"),
            PlanLink::Privacy => format!("{hub}/legal/privacy/{SLUG}"),
            PlanLink::Eula => format!("{hub}/legal/eula/{SLUG}"),
            PlanLink::DeleteAccount => format!("{hub}/legal/delete-account/{SLUG}"),
            PlanLink::Product => format!("{hub}/legal/product/{SLUG}"),
        }
    }
}

fn plan_view(licence: &LicenceClient, state: LicenceState) -> PlanView {
    PlanView {
        plan: state.snapshot.plan,
        entitlements: state.snapshot.entitlements,
        offers: licence.app().offers(Channel::Web).to_vec(),
    }
}

fn current(licence: &LicenceClient) -> Result<PlanView, String> {
    Ok(plan_view(
        licence,
        licence.current().map_err(|error| error.to_string())?,
    ))
}

#[tauri::command]
pub fn plan_state(licence: State<'_, Licence>) -> Result<PlanView, String> {
    current(&licence)
}

#[tauri::command]
pub async fn plan_refresh(licence: State<'_, Licence>) -> Result<PlanView, String> {
    if licence
        .stored()
        .map_err(|error| error.to_string())?
        .is_some()
    {
        licence.refresh().await.map_err(|error| error.to_string())?;
    }
    current(&licence)
}

#[tauri::command]
pub async fn plan_upgrade(
    app: AppHandle,
    licence: State<'_, Licence>,
    offer_id: String,
) -> Result<PlanView, String> {
    let intent = licence
        .checkout(&offer_id, &PlanLink::Manage.url())
        .await
        .map_err(|error| error.to_string())?;
    app.opener()
        .open_url(&intent.url, None::<&str>)
        .map_err(|error| error.to_string())?;
    licence
        .await_checkout(&intent.id, CHECKOUT_POLL_TIMEOUT, CHECKOUT_POLL_INTERVAL)
        .await
        .map_err(|error| error.to_string())?;
    current(&licence)
}

#[tauri::command]
pub async fn plan_restore(app: AppHandle, licence: State<'_, Licence>) -> Result<PlanView, String> {
    let link = licence
        .restore(None)
        .await
        .map_err(|error| error.to_string())?;
    app.opener()
        .open_url(&link.url, None::<&str>)
        .map_err(|error| error.to_string())?;
    let deadline = tokio::time::Instant::now() + RESTORE_POLL_TIMEOUT;
    while tokio::time::Instant::now() < deadline {
        tokio::time::sleep(RESTORE_POLL_INTERVAL).await;
        let state = licence.refresh().await.map_err(|error| error.to_string())?;
        if state.snapshot.plan != Plan::Free {
            break;
        }
    }
    current(&licence)
}

#[tauri::command]
pub fn plan_open(app: AppHandle, link: PlanLink) -> Result<(), String> {
    app.opener()
        .open_url(link.url(), None::<&str>)
        .map_err(|error| error.to_string())
}

#[cfg(test)]
#[path = "plan_tests.rs"]
mod tests;
