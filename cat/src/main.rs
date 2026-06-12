use clap::Parser;

mod config;
mod engine;

fn main() {
    let cli = config::Config::parse();
    let args = engine::RunArgs::new(cli);

    match engine::run(args) {
        Ok(()) => {}
        Err(e) => {
            eprintln!("{}", e);
            std::process::exit(1);
        }
    }
}
