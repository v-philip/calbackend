#[derive(sqlx::FromRow)]
pub struct UserEntity {
    pub(crate) id: i32,
    pub(crate) username: String,
    pub(crate) password_hash: String, // Visible to your backend, hidden from everyone else
    pub(crate) created_at: chrono::DateTime<chrono::Utc>,
}

#[derive(sqlx::FromRow)]
pub struct GoalEntity {
    pub(crate) id: i32,
    pub(crate) userId: i32,
    pub(crate) goal: i32,
    pub(crate) created_at: chrono::DateTime<chrono::Utc>,
} 

#[derive(sqlx::FromRow)]
pub struct LogEntity {
    pub(crate) id: i32,
    pub(crate) userId: i32,
    pub(crate) log: i32, // Visible to your backend, hidden from everyone else
    pub(crate) created_at: chrono::DateTime<chrono::Utc>,
}

