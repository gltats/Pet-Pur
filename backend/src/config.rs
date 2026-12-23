use std::env;
use std::fs;

pub struct DatabaseConfig {
    pub host: String,
    pub port: u16,
    pub username: String,
    pub password: String,
    pub database: String,
    pub max_connections: u32,
}

fn read_password_from_file(path: &str) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
    let password = fs::read_to_string(path)?.trim_end_matches('\n').to_string();

    Ok(password)
}

impl DatabaseConfig {
    pub fn from_env() -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        let host = env::var("POSTGRES_HOST")?;
        let port = env::var("POSTGRES_PORT")?.parse::<u16>()?;
        let username = env::var("POSTGRES_USER")?;
        let password_file = env::var("POSTGRES_PASSWORD_FILE")?;
        let password = read_password_from_file(&password_file)?;
        let database = env::var("POSTGRES_DB")?;
        let max_connections = env::var("DATABASE_MAX_CONNECTIONS")?.parse::<u32>()?;
        if !(1..=100).contains(&max_connections) {
            return Err("DATABASE_MAX_CONNECTIONS must be between 1 and 100".into());
        }
        Ok(Self {
            host,
            port,
            username,
            password,
            database,
            max_connections,
        })
    }
}
