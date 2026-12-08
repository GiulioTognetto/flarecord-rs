use crate::models::command::{CommandType, SubcommandGroupType, SubcommandType};



pub trait IntoCommand {
    fn into_command(self) -> CommandType;
}

pub trait IntoSubcommand {
    fn into_subcommand(self) -> SubcommandType;
}

pub trait IntoSubcommandGroup {
    fn into_subcommand_group(self) -> SubcommandGroupType;
}