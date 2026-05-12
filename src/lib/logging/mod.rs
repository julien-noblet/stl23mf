pub mod json;

use env_logger::Builder;
use log::LevelFilter;
use std::io::Write;

pub fn init_logger(verbose: bool) {
    let mut builder = Builder::from_default_env();
    
    let level = if verbose {
        LevelFilter::Debug
    } else {
        LevelFilter::Info
    };

    builder
        .filter(None, level)
        .format(|buf, record| {
            writeln!(
                buf,
                "{} [{}] - {}",
                chrono::Local::now().format("%Y-%m-%dT%H:%M:%S"),
                record.level(),
                record.args()
            )
        })
        .init();
}
