-- Add migration script here
 
CREATE TABLE goal (
    id SERIAL PRIMARY KEY,
    user_id INTEGER REFERENCES users(id) ON DELETE CASCADE,
    goal INTEGER,
    created_at TIMESTAMP DEFAULT NOW()
);