pub mod button;
pub mod select;

use std::future::Future;
use std::pin::Pin;

use crate::error::BotResult;
use crate::models::command::response::CommandResponse;
use crate::models::components::interaction::ComponentInteraction;
use crate::models::context::InteractionContext;

pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + 'a>>;

pub trait InteractiveComponentHandler: Send + Sync + 'static {
    fn handle(
        &self,
        int: ComponentInteraction,
        ctx: InteractionContext,
    ) -> BoxFuture<'static, BotResult<CommandResponse>>;
}

impl<F, Fut> InteractiveComponentHandler for F
where
    F: Fn(ComponentInteraction, InteractionContext) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = BotResult<CommandResponse>> + 'static,
{
    fn handle(
        &self,
        int: ComponentInteraction,
        ctx: InteractionContext,
    ) -> BoxFuture<'static, BotResult<CommandResponse>> {
        Box::pin(self(int, ctx))
    }
}

pub struct Handler<F>(pub F);

impl<F, Fut> InteractiveComponentHandler for Handler<F>
where
    F: Fn(ComponentInteraction, InteractionContext) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = BotResult<CommandResponse>> + 'static,
{
    fn handle(
        &self,
        int: ComponentInteraction,
        ctx: InteractionContext,
    ) -> BoxFuture<'static, BotResult<CommandResponse>> {
        Box::pin(self.0(int, ctx))
    }
}
