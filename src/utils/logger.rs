use log::{Level, LevelFilter};
use std::io::Write;

pub fn init_logger() {
    env_logger::Builder::new()
        .filter_level(LevelFilter::Info)
        .format(|buf, record| {
            let level_style = match record.level() {
                Level::Error => buf.default_level_style(Level::Error),
                Level::Warn => buf.default_level_style(Level::Warn),
                Level::Info => buf.default_level_style(Level::Info),
                Level::Debug => buf.default_level_style(Level::Debug),
                Level::Trace => buf.default_level_style(Level::Trace),
            };
            
            writeln!(
                buf,
                "[{}] [{}] {}",
                buf.timestamp(),
                level_style.value(record.level()),
                record.args()
            )
        })
        .try_init()
        .unwrap_or_else(|e| eprintln!("Failed to initialize logger: {}", e));
}
