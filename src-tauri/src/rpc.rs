pub use discord_sdk as ds;
use std::time::Duration;
use tokio::time::timeout;

pub struct Client {
    pub discord: ds::Discord,
    pub wheel: ds::wheel::Wheel,
    pub user: ds::user::User,
}

pub async fn make_client(app_id: ds::AppId, subs: ds::Subscriptions) -> Result<Client, String> {
    let (wheel, handler) = ds::wheel::Wheel::new(Box::new(|err| {
        eprintln!("Discord wheel error: {:?}", err);
    }));

    let mut user_rx = wheel.user();

    let discord = ds::Discord::new(ds::DiscordApp::PlainId(app_id), subs, Box::new(handler))
        .map_err(|e| format!("Failed to initialize Discord SDK client: {}", e))?;

    timeout(Duration::from_secs(10), user_rx.0.changed())
        .await
        .map_err(|_| "Timed out waiting for Discord RPC connection".to_string())?
        .map_err(|e| format!("Discord user state channel closed: {}", e))?;

    let user = match &*user_rx.0.borrow() {
        ds::wheel::UserState::Connected(user) => user.clone(),
        ds::wheel::UserState::Disconnected(err) => {
            return Err(format!("Failed to connect to Discord: {}", err));
        }
    };

    Ok(Client {
        discord,
        wheel,
        user,
    })
}