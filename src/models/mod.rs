pub mod autocomplete;
pub mod components;
pub mod interaction;

pub mod attachment;
pub mod color;
pub mod command;
pub mod context;
pub mod embed;
pub mod message;
pub mod modals;
pub mod user;

mod re_exports {
    pub use twilight_model::channel::{AttachmentFlags, ChannelFlags, ChannelType};
    pub use twilight_model::util::ImageHash;
    pub use twilight_model::util::datetime;

    pub use twilight_model::guild::{MemberFlags, RoleFlags, SystemChannelFlags};

    pub use twilight_model::channel::message::component::SelectMenuType;

    pub use twilight_model::application::{
        EmojiList,
        command::{CommandOptionValue, CommandType},
        interaction::{
            InteractionContextType,
            //InteractionChannel,
            //InteractionMember,
            //InteractionPartialGuild,
        },
        monetization::{Entitlement, EntitlementType},
    };
    pub use twilight_model::id;
}

pub use re_exports::*;
