use std::collections::HashMap;
use std::marker::PhantomData;

use super::{AutocompleteResponse, AutocompleteValue};

mod sealed {
    pub trait ChoiceState {}
}

pub struct AutocompleteResponseBuilder<State: sealed::ChoiceState = ChoiceCount0> {
    response: AutocompleteResponse,
    _state: PhantomData<State>,
}

impl Default for AutocompleteResponseBuilder<ChoiceCount0> {
    fn default() -> Self {
        Self::new()
    }
}

impl AutocompleteResponseBuilder<ChoiceCount0> {
    pub fn new() -> Self {
        Self {
            response: AutocompleteResponse::new(),
            _state: PhantomData,
        }
    }

    /// Populates up to 25 choices from an iterator, transitioning directly to the final state.
    pub fn choices<I, N, V>(mut self, iter: I) -> AutocompleteResponseBuilder<ChoiceCount25>
    where
        I: IntoIterator<Item = (N, V, Option<HashMap<String, String>>)>,
        N: Into<String>,
        V: Into<AutocompleteValue>,
    {
        for (name, value, locals) in iter.into_iter().take(25) {
            self.response.add(name, value, locals);
        }

        AutocompleteResponseBuilder {
            response: self.response,
            _state: PhantomData,
        }
    }
}

impl<State: sealed::ChoiceState> AutocompleteResponseBuilder<State> {
    pub fn build(self) -> AutocompleteResponse {
        self.response
    }
}

macro_rules! impl_choice_states {
    ($current:ident, $next:ident $(, $rest:ident)* $(,)?) => {
        pub struct $current;
        impl sealed::ChoiceState for $current {}

        impl AutocompleteResponseBuilder<$current> {
            pub fn choice(
                mut self,
                name: impl Into<String>,
                value: impl Into<AutocompleteValue>,
                locals: Option<HashMap<String, String>>,
            ) -> AutocompleteResponseBuilder<$next> {
                self.response.add(name, value, locals);
                AutocompleteResponseBuilder {
                    response: self.response,
                    _state: PhantomData,
                }
            }
        }

        impl_choice_states!($next $(, $rest)*);
    };

    ($last:ident $(,)?) => {
        pub struct $last;
        impl sealed::ChoiceState for $last {}
    };
}

impl_choice_states!(
    ChoiceCount0,
    ChoiceCount1,
    ChoiceCount2,
    ChoiceCount3,
    ChoiceCount4,
    ChoiceCount5,
    ChoiceCount6,
    ChoiceCount7,
    ChoiceCount8,
    ChoiceCount9,
    ChoiceCount10,
    ChoiceCount11,
    ChoiceCount12,
    ChoiceCount13,
    ChoiceCount14,
    ChoiceCount15,
    ChoiceCount16,
    ChoiceCount17,
    ChoiceCount18,
    ChoiceCount19,
    ChoiceCount20,
    ChoiceCount21,
    ChoiceCount22,
    ChoiceCount23,
    ChoiceCount24,
    ChoiceCount25,
);