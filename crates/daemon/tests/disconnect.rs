use std::{io::ErrorKind, time::Duration};

use conchy_portal_proto::DAEMON_BUS_NAME;
use tokio::{process::Command, time::timeout};

#[tokio::test]
async fn exits_when_bus_stops() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let address = format!("unix:path={}/bus", dir.path().display());
    let mut bus = match Command::new("dbus-daemon")
        .args(["--session", "--nofork", "--address", &address])
        .env_clear()
        .env("HOME", dir.path())
        .kill_on_drop(true)
        .spawn()
    {
        Err(err) if err.kind() == ErrorKind::NotFound => {
            eprintln!("Пропуск проверки: dbus-daemon отсутствует");
            return Ok(());
        }
        result => result?,
    };

    let connection = timeout(Duration::from_secs(5), async {
        loop {
            let builder = zbus::connection::Builder::address(address.as_str())?;
            if let Ok(conn) = builder.build().await {
                return Ok::<_, zbus::Error>(conn);
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await??;
    let proxy = zbus::fdo::DBusProxy::new(&connection).await?;
    let mut portal = Command::new(env!("CARGO_BIN_EXE_xdg-desktop-portal-conchy"))
        .env_clear()
        .env("HOME", dir.path())
        .env("XDG_CONFIG_HOME", dir.path())
        .env("XDG_DATA_HOME", dir.path())
        .env("DBUS_SESSION_BUS_ADDRESS", &address)
        .kill_on_drop(true)
        .spawn()?;

    // Отключаем шину только после регистрации портала.
    let name = zbus::names::BusName::try_from(DAEMON_BUS_NAME)?;
    timeout(Duration::from_secs(5), async {
        while !proxy.name_has_owner(name.clone()).await? {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        Ok::<_, zbus::fdo::Error>(())
    })
    .await??;
    bus.kill().await?;
    let status = timeout(Duration::from_secs(3), portal.wait()).await??;
    assert!(status.success(), "{status}");
    Ok(())
}
