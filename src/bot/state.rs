use std::sync::Arc;

use worker::{Env, Request, Response};

use crate::{
    bot::Bot,
    error::BotResult,
    models::{command::DynCommand, components::DynComponent, modals::DynModal},
};

#[allow(unused)]
pub struct BotState {
    bot: Arc<Bot>,
}

impl BotState {
    pub fn new(bot: Arc<Bot>) -> Self {
        Self { bot }
    }

    pub fn get_commands(&self) -> Vec<&Arc<DynCommand<'static>>> {
        self.bot
            .commands
            .iter()
            .map(|(_, command)| command)
            .collect()
    }

    pub fn get_components(&self) -> Vec<&Arc<DynComponent<'static>>> {
        self.bot
            .components
            .iter()
            .map(|(_, component)| component)
            .collect()
    }

    pub fn get_modals(&self) -> Vec<&Arc<DynModal<'static>>> {
        self.bot
            .modals
            .iter()
            .map(|(_, modal)| modal)
            .collect()
    }

    pub async fn send_api_request(&self, req: Request, env: Env) -> BotResult<Response> {
        self.bot.handle_api(req, env).await.map_err(|e| e.into())
    }
}
