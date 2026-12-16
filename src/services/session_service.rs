use crate::models::user::User;

pub struct SessionServices {
    logged_user: Option<User>,
}

impl SessionServices {
    pub fn new() -> Self {
        SessionServices { logged_user: None }
    }

    pub fn login(&mut self, user: User) {
        self.logged_user = Some(user);
    }

    pub fn logged_user(&self) -> Option<&User> {
        self.logged_user.as_ref()
    }

    pub fn is_root(&self) -> bool {
        self.logged_user.as_ref().and_then(User::id) == Some(0)
    }
}

impl Default for SessionServices {
    fn default() -> Self {
        Self::new()
    }
}
