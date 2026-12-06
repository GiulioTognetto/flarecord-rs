use std::sync::Arc;

use worker::{Env, Request, Response};

use crate::{
    bot::Bot, error::BotResult, models::{command::{Command}, components::{Component}, modals::{Modal}},
};

#[allow(unused)]
pub struct BotState {
    bot: Arc<Bot>,
}

impl BotState {
    pub fn new(bot: Arc<Bot>) -> Self {
        Self { bot }
    }

    pub fn get_commands(&self) -> impl Iterator<Item = &(impl Command + ?Sized  + 'static + use<>)> {
        self.bot
            .commands
            .values()
            .map(|command| &**command)
    }

    pub fn get_components(&self) -> impl Iterator<Item = &(impl Component + ?Sized + 'static + use<>)> {
        self.bot
            .components
            .values()
            .map(|component| &**component)
    }

    pub fn get_modals(&self) -> impl Iterator<Item = &(impl Modal + ?Sized + 'static + use<>)> {
        self.bot
            .modals
            .values()
            .map(|modal| &**modal)
    }

    pub async fn send_api_request(&self, req: Request, env: Env) -> BotResult<Response> {
        self.bot.handle_api(req, env).await.map_err(|e| e.into())
    }
}
