use std::env;
use tracing_subscriber::EnvFilter;

pub fn init() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let filter = match env::var("RUST_LOG") {
        Ok(value) => value,
        Err(env::VarError::NotPresent) => "warn".to_string(),
        Err(error) => return Err(error.into()),
    };
    let env_filter = EnvFilter::try_new(filter)?;
    tracing_subscriber::fmt()
        .with_env_filter(env_filter)
        .try_init()?;

    Ok(())
}
