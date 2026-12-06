use std::collections::HashMap;

use twilight_model::{
    application::command::CommandOptionChoice,
    http::interaction::{InteractionResponse, InteractionResponseData, InteractionResponseType},
};

use crate::models::autocomplete::value::AutocompleteValue;

pub mod builder;

pub struct AutocompleteResponse {
    choices: Vec<CommandOptionChoice>,
}

impl Default for AutocompleteResponse {
    fn default() -> Self {
        Self::new()
    }
}

impl AutocompleteResponse {
    pub fn new() -> Self {
        Self {
            choices: Vec::new(),
        }
    }

    /// Adds a new choice to the autocomplete response.
    /// Returns `true` if the choice was added, `false` if the maximum number of choices (25) has been reached.
    pub fn add(
        &mut self,
        name: impl Into<String>,
        value: impl Into<AutocompleteValue>,
        locals: Option<HashMap<String, String>>,
    ) -> bool {
        if self.choices.len() >= 25 {
            return false;
        }

        self.choices.push(CommandOptionChoice {
            name: name.into(),
            name_localizations: locals,
            value: value.into().into(),
        });

        true
    }
}

impl From<AutocompleteResponse> for InteractionResponse {
    fn from(val: AutocompleteResponse) -> Self {
        InteractionResponse {
            kind: InteractionResponseType::ApplicationCommandAutocompleteResult,
            data: Some(InteractionResponseData {
                choices: Some(val.choices),
                ..Default::default()
            }),
        }
    }
}
