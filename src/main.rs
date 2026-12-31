mod pairing;

use std::process::ExitCode;

use anchor::{
    control::{self, Cli},
    host::{self, Host, HostOptions, Instance},
    platform::single_instance,
};
use clap::Parser;

fn main() -> ExitCode {
    let cli = Cli::parse();
    if let Some(request) = cli.request {
        return control::client::run(&single_instance::default_socket_path(), request, cli.json);
    }
    let Some(instance) = Instance::claim() else {
        eprintln!("Anchor is already running");
        return ExitCode::SUCCESS;
    };
    let rt = tokio::runtime::Runtime::new().expect("start Tokio");
    let options = HostOptions {
        config_dir: host::default_config_dir(),
        has_window: false,
    };
    let host = Host::start(instance, options, rt.handle().clone());
    let peers = host.core.peers.clone();
    rt.block_on(async {
        tokio::select! {
            () = host.run_until_quit() => {}
            () = async {
                // Gaming Mode doesn't show other programs' windows.
                if std::env::var("XDG_CURRENT_DESKTOP").as_deref() != Ok("gamescope") {
                    pairing::ask(peers).await;
                }
                std::future::pending().await
            } => {}
        }
    });
    ExitCode::SUCCESS
}
