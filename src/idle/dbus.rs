//! Idle time over D-Bus (GNOME Mutter and KDE), in milliseconds.

use std::time::Duration;

use zbus::blocking::Connection;
use zbus::blocking::connection::Builder;

use super::IdleMonitor;

pub struct Service {
    destination: &'static str,
    path: &'static str,
    interface: &'static str,
    method: &'static str,
    /// The reply is `t` (uint64) on Mutter and `u` (uint32) on KDE.
    wide: bool,
}

pub const MUTTER: Service = Service {
    destination: "org.gnome.Mutter.IdleMonitor",
    path: "/org/gnome/Mutter/IdleMonitor/Core",
    interface: "org.gnome.Mutter.IdleMonitor",
    method: "GetIdletime",
    wide: true,
};

pub const KDE: Service = Service {
    destination: "org.freedesktop.ScreenSaver",
    path: "/org/freedesktop/ScreenSaver",
    interface: "org.freedesktop.ScreenSaver",
    method: "GetSessionIdleTime",
    wide: false,
};

const TIMEOUT: Duration = Duration::from_secs(1);

fn query(connection: &Connection, service: &Service) -> Option<f64> {
    let reply = connection
        .call_method(
            Some(service.destination),
            service.path,
            Some(service.interface),
            service.method,
            &(),
        )
        .ok()?;
    let body = reply.body();
    let millis = if service.wide {
        body.deserialize::<u64>().ok()?
    } else {
        u64::from(body.deserialize::<u32>().ok()?)
    };
    Some(millis as f64 / 1000.0)
}

pub fn monitor(service: Service) -> Result<IdleMonitor, String> {
    let connection = Builder::session()
        .and_then(|builder| builder.method_timeout(TIMEOUT).build())
        .map_err(|error| error.to_string())?;
    Ok(Box::new(move || query(&connection, &service)))
}
