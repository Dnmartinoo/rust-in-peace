use crate::handlers::action::Action;
use crate::services::session_service::SessionServices;

pub trait MessageHandler: Send + Sync + 'static {
    fn handle(&self, action: Action, session: &mut SessionServices) -> String;
}
