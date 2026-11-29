use std::{process::ExitCode, sync::Arc};

use providers::{SystemClock, UuidSource};
use warehouse::Warehouse;

use crate::{
    http_settings::read_http_settings, router::router, shutdown_signal::shutdown_signal,
    start_failure::StartFailure,
};

/// Opens the warehouse and serves HTTP from required settings; does not apply domain rules.
pub fn run() -> ExitCode {
    let start = || -> Result<(), StartFailure> {
        let settings =
            read_http_settings(&|name| std::env::var(name).ok()).map_err(StartFailure::Settings)?;
        let warehouse = Warehouse::open(&settings.event_store_path, SystemClock, UuidSource)
            .map_err(StartFailure::Warehouse)?;
        let router = router(Arc::new(warehouse));
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .map_err(StartFailure::Io)?;
        runtime.block_on(async {
            let listener = tokio::net::TcpListener::bind(("0.0.0.0", settings.port))
                .await
                .map_err(StartFailure::Io)?;
            let address = listener.local_addr().map_err(StartFailure::Io)?;
            println!("warehouse_listening address={address}");
            let (shutdown_sender, shutdown_receiver) = tokio::sync::oneshot::channel();
            axum::serve(listener, router)
                .with_graceful_shutdown(async move {
                    let _ = shutdown_sender.send(shutdown_signal().await);
                })
                .await
                .map_err(StartFailure::Io)?;
            shutdown_receiver
                .await
                .map_err(|error| StartFailure::Io(std::io::Error::other(error)))?
                .map_err(StartFailure::Io)?;
            println!("warehouse_stopped");
            Ok(())
        })
    };
    match start() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("start_failed error={error}");
            ExitCode::FAILURE
        }
    }
}
