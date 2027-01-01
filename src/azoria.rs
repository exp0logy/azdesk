//! The Azoria-branded clients, selected at build time with `AZORIA_VARIANT`.
//! Without that variable this module does nothing.

use base::config::keys;
use hbb_common::config;

/// Host name of Azoria's own RustDesk server, for example `remote.example.com`.
/// While it is empty the clients use RustDesk's public server.
const SERVER: &str = "";
/// Contents of `id_ed25519.pub` from that server. Never the private `id_ed25519`.
const SERVER_PUBLIC_KEY: &str = "";

struct Client {
    // Also the executable, install folder, service and URI scheme name, so no spaces.
    app_name: &'static str,
    hard: &'static [(&'static str, &'static str)],
    builtin: &'static [(&'static str, &'static str)],
    options: &'static [(&'static str, &'static str)],
}

/// For the person being helped: can be controlled, can never control.
const SUPPORT: Client = Client {
    app_name: "AzoriaSupport",
    hard: &[
        ("conn-type", "incoming"),
        ("disable-installation", "Y"),
        ("disable-account", "Y"),
        ("disable-ab", "Y"),
    ],
    builtin: &[
        (keys::OPTION_HIDE_SERVER_SETTINGS, "Y"),
        (keys::OPTION_DISABLE_CHANGE_PERMANENT_PASSWORD, "Y"),
    ],
    options: &[
        (keys::OPTION_VERIFICATION_METHOD, "use-temporary-password"),
        (keys::OPTION_ENABLE_LAN_DISCOVERY, "N"),
    ],
};

/// For Azoria staff: the full client, which has to be installed.
const TECHNICIAN: Client = Client {
    app_name: "AzoriaTechnician",
    hard: &[],
    builtin: &[
        (keys::OPTION_HIDE_SERVER_SETTINGS, "Y"),
        (keys::OPTION_HIDE_HELP_CARDS, "Y"),
    ],
    options: &[],
};

fn client(variant: &str) -> Option<&'static Client> {
    match variant {
        "support" => Some(&SUPPORT),
        "technician" => Some(&TECHNICIAN),
        _ => None,
    }
}

/// Returns whether this build is an Azoria client, in which case `custom.txt` is not read.
pub fn load_client() -> bool {
    let Some(client) = option_env!("AZORIA_VARIANT").and_then(client) else {
        return false;
    };
    *config::APP_NAME.write().unwrap() = client.app_name.to_owned();
    let owned = |(k, v): &(&str, &str)| (k.to_string(), v.to_string());
    config::HARD_SETTINGS
        .write()
        .unwrap()
        .extend(client.hard.iter().map(owned));
    config::BUILTIN_SETTINGS
        .write()
        .unwrap()
        .extend(client.builtin.iter().map(owned));
    let mut options = config::OVERWRITE_SETTINGS.write().unwrap();
    options.extend(client.options.iter().map(owned));
    if !SERVER.is_empty() {
        options.insert(
            keys::OPTION_CUSTOM_RENDEZVOUS_SERVER.to_owned(),
            SERVER.to_owned(),
        );
        options.insert(keys::OPTION_KEY.to_owned(), SERVER_PUBLIC_KEY.to_owned());
    }
    true
}

/// Whether a plain launch must open the installer, whatever the file is called:
/// browsers save a second download as `...-install (1).exe`.
#[cfg(windows)]
pub fn needs_install() -> bool {
    option_env!("AZORIA_VARIANT") == Some("technician")
        && !crate::platform::is_cur_exe_the_installed()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_support_client_is_receive_only() {
        let receive_only = |c: &Client| c.hard.contains(&("conn-type", "incoming"));
        assert!(receive_only(client("support").unwrap()));
        assert!(!receive_only(client("technician").unwrap()));
        assert!(client("").is_none());
    }

    #[test]
    fn server_and_public_key_are_set_together() {
        assert_eq!(SERVER.is_empty(), SERVER_PUBLIC_KEY.is_empty());
        if !SERVER_PUBLIC_KEY.is_empty() {
            // The private key is 64 bytes, so this also rejects pasting the wrong file.
            let key = crate::decode64(SERVER_PUBLIC_KEY).unwrap();
            assert_eq!(key.len(), 32);
        }
    }
}
