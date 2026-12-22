//! Every app lives in its own folder here and is switched on in `client.toml`.
//! This file is the only place that connects them to the rest of the program.

pub mod flows;

use crate::auth::Role;
use crate::config::Config;
use crate::db::Writer;
use crate::error::Result;
use crate::{alerts, App};
use axum::Router;

/// What the apps keep in memory while the program runs.
pub struct Running {
    pub flows: flows::Engine,
}

impl Running {
    pub fn new(config: &Config) -> std::result::Result<Self, String> {
        Ok(Self {
            flows: flows::Engine::new(config)?,
        })
    }
}

pub fn create_tables(w: &Writer) -> Result<()> {
    flows::create_tables(w)?;
    Ok(())
}

pub fn routes(config: &Config) -> Router<App> {
    let mut router = Router::new();
    if config.apps.flows {
        router = router.merge(flows::routes());
    }
    if config.apps.use_alerts() {
        router = router.merge(alerts::routes());
    }
    router
}

/// Menu entries of the enabled apps: address, label and the role that sees it.
/// The first one a person may see is their start page.
pub fn menu(config: &Config) -> Vec<(&'static str, &'static str, Role)> {
    let mut menu = Vec::new();
    if config.apps.flows {
        menu.extend(flows::MENU);
    }
    if config.apps.use_alerts() {
        menu.push(alerts::MENU);
    }
    menu
}

pub fn start_jobs(app: &App) {
    if app.config.apps.flows {
        tokio::spawn(flows::run_flows(app.clone()));
    }
}

/// Runs every hour.
pub fn tidy(app: &App) -> Result<()> {
    flows::forget_old(app)?;
    Ok(())
}

/// The news that can start an automation, with words that follow "When".
pub fn events(_: &Config) -> Vec<(&'static str, &'static str)> {
    Vec::new()
}

/// Passes news on to the automations. News must never fail because of them.
pub fn heard(app: &App, event: &str, text: &str) {
    if let Err(e) = flows::heard(app, event, text) {
        eprintln!("starting an automation failed: {}", e.message);
    }
}

