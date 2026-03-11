mod echo;
mod files;
mod user_agent;

pub use echo::handle_echo;
pub use files::{handle_get_file, handle_post_file};
pub use user_agent::handle_user_agent;
