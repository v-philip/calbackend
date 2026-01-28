-- Add migration script here
CREATE TABLE log (
    id SERIAL PRIMARY KEY,
    goal_id INTEGER REFERENCES goal(id) ON DELETE CASCADE,
    amount INTEGER NOT NULL,
    created_at TIMESTAMP DEFAULT NOW()

);