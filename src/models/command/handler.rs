use crate::{error::BotResult, models::{command::{Command, interaction::CommandInteraction, response::CommandResponse}, context::InteractionContext}};





pub struct CommandHandler<F, Fut> {
    pub name: String,
    pub description: String,
    pub handler: F,
    _marker: std::marker::PhantomData<Fut>,
}

impl<F, Fut> CommandHandler<F, Fut> {
    pub fn new(name: String, description: String, handler: F) -> Self {
        Self {
            name,
            description,
            handler,
            _marker: std::marker::PhantomData,
        }
    }
}

impl<F, Fut> Command for CommandHandler<F, Fut>
where
    F: Fn(CommandInteraction, InteractionContext) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = BotResult<CommandResponse>> + Send + Sync + 'static,
{
    fn name(&self) -> String {
        self.name.clone()
    }
    fn description(&self) -> String {
        self.description.clone()
    }

    async fn execute(
        &self,
        interaction: CommandInteraction,
        ctx: InteractionContext,
    ) -> BotResult<CommandResponse> {
        (self.handler)(interaction, ctx).await
    }
}