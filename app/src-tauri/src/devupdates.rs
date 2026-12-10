//! Development only (not built into the app): the whole app API over a test copy of the game,
//! with the app's servers in a folder of their own, for the integration harness (updates, modes,
//! orders and bots on a throwaway server) without the app's window:
//! `LS_TEST_GAME=<Half-Life copy> LS_APP_DIR=<folder> LS_SERVERS_DIR=<folder> [LS_DEV_PORT=8038]
//!  cargo test serve_updates_dev -- --ignored --nocapture`.
//! Never point it at the player's own game, app folder or servers.

#[cfg(test)]
mod tests {
    use crate::server::{AppState, Listener, Shared};
    use std::sync::{Arc, Mutex, OnceLock, RwLock};

    #[tokio::test(flavor = "multi_thread")]
    #[ignore]
    async fn serve_updates_dev() {
        let (Ok(hl), Some(_), Some(_)) = (std::env::var("LS_TEST_GAME"), std::env::var_os("LS_APP_DIR"), std::env::var_os("LS_SERVERS_DIR")) else {
            eprintln!("Set LS_TEST_GAME (a Half-Life copy), LS_APP_DIR and LS_SERVERS_DIR (folders of their own).");
            return;
        };
        let game = std::env::var("LS_TEST_MOD").unwrap_or_else(|_| "cstrike".into());
        let port: u16 = std::env::var("LS_DEV_PORT").ok().and_then(|p| p.parse().ok()).unwrap_or(8038);
        let app_dir = crate::sys::app_dir();
        let g = crate::game::Game::with_app_dir(std::path::Path::new(&hl), &game, &app_dir);
        let host = format!("127.0.0.1:{port}");
        let settings = crate::app_api::load_settings();
        let st: Shared = Arc::new(AppState {
            current: RwLock::new(None),
            hosts: RwLock::new(vec![host.clone(), format!("localhost:{port}")]),
            lan_hosts: RwLock::new(vec![]),
            token: RwLock::new(settings.token.clone()),
            app: OnceLock::new(),
            phone: Mutex::new(crate::app_api::Phone::default()),
        });
        st.set_game(Some(Arc::new(g)));
        // the servers' state kept up to date, as in the app
        crate::servers::sync_loop();
        let app = crate::server::router(st, Listener::Local);
        let l = tokio::net::TcpListener::bind(&host).await.unwrap_or_else(|e| panic!("can't listen on {host}: {e} (set LS_DEV_PORT)"));
        println!("app routes on http://{host} for {hl} ({game}), app folder {}", app_dir.display());
        axum::serve(l, app).await.unwrap();
    }
}
