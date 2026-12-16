use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct User {
    id: Option<i64>,
    name: Option<String>,
    username: Option<String>,
    password: Option<String>,
    last_login: Option<String>,
    is_admin: Option<bool>,
}

impl User {
    pub fn new(
        id: i64,
        name: Option<String>,
        username: Option<String>,
        password: Option<String>,
        last_login: Option<String>,
        is_admin: Option<bool>,
    ) -> Self {
        User {
            id: Some(id),
            name,
            username,
            password,
            last_login,
            is_admin,
        }
    }

    pub fn id(&self) -> Option<i64> {
        self.id
    }

    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    pub fn username(&self) -> Option<&str> {
        self.username.as_deref()
    }

    pub fn is_admin(&self) -> Option<bool> {
        self.is_admin
    }
}