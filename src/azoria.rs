//! The Azoria-branded clients, selected at build time with `AZORIA_VARIANT`.
//! Without that variable this module does nothing.

use base::config::keys;
use hbb_common::config;

/// Host name of Azoria's own RustDesk server, for example `remote.example.com`.
/// While it is empty the clients use RustDesk's public server.
const SERVER: &str = "";
/// Contents of `id_ed25519.pub` from that server. Never the private `id_ed25519`.
const SERVER_PUBLIC_KEY: &str = "";

// Set in flutter/lib/common/azoria.dart.
const TECHNICIAN_NAME: &str = "azoria-technician-name";
// Read in flutter/lib/common/azoria.dart.
const DISPLAY_NAME: &str = "azoria-display-name";

struct Client {
    // Also the executable, install folder, service and URI scheme name, so no spaces.
    app_name: &'static str,
    // What people see: window titles, messages and shortcuts.
    display_name: &'static str,
    hard: &'static [(&'static str, &'static str)],
    builtin: &'static [(&'static str, &'static str)],
    options: &'static [(&'static str, &'static str)],
}

/// For the person being helped: can be controlled, can never control.
const SUPPORT: Client = Client {
    app_name: "AzoriaSupport",
    display_name: "Azoria Support",
    hard: &[
        ("conn-type", "incoming"),
        ("disable-installation", "Y"),
        ("disable-settings", "Y"),
        ("disable-account", "Y"),
        ("disable-ab", "Y"),
    ],
    builtin: &[
        (keys::OPTION_HIDE_SERVER_SETTINGS, "Y"),
        (keys::OPTION_DISABLE_CHANGE_PERMANENT_PASSWORD, "Y"),
        (keys::OPTION_HIDE_TOOLBAR_VOICE_CALL, "Y"),
    ],
    options: &[
        (keys::OPTION_VERIFICATION_METHOD, "use-temporary-password"),
        // Otherwise clicking Accept lets in anyone who has the ID.
        (keys::OPTION_APPROVE_MODE, "password"),
        // A saved "full" would override the permissions below.
        (keys::OPTION_ACCESS_MODE, "custom"),
        (keys::OPTION_ENABLE_CAMERA, "N"),
        (keys::OPTION_ENABLE_TUNNEL, "N"),
        // Nothing reopens the portable app after a restart.
        (keys::OPTION_ENABLE_REMOTE_RESTART, "N"),
        (keys::OPTION_ENABLE_LAN_DISCOVERY, "N"),
    ],
};

/// For Azoria staff: can control, can never be controlled. Has to be installed.
const TECHNICIAN: Client = Client {
    app_name: "AzoriaTechnician",
    display_name: "Azoria Technician",
    hard: &[
        ("conn-type", "outgoing"),
        ("disable-account", "Y"),
        ("disable-ab", "Y"),
    ],
    builtin: &[
        (keys::OPTION_HIDE_SERVER_SETTINGS, "Y"),
        (keys::OPTION_HIDE_HELP_CARDS, "Y"),
        // The customer could not connect back.
        (keys::OPTION_HIDE_TOOLBAR_SWITCH_SIDES, "Y"),
        // The support app refuses these.
        (keys::OPTION_HIDE_VIEW_CAMERA_MENU, "Y"),
        (keys::OPTION_HIDE_TCP_TUNNELING_MENU, "Y"),
        (keys::OPTION_HIDE_TOOLBAR_VOICE_CALL, "Y"),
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
    let mut builtin = config::BUILTIN_SETTINGS.write().unwrap();
    builtin.extend(client.builtin.iter().map(owned));
    builtin.insert(DISPLAY_NAME.to_owned(), client.display_name.to_owned());
    drop(builtin);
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

/// The app name with spaces, or the plain app name outside the Azoria clients.
pub fn display_name() -> String {
    option_env!("AZORIA_VARIANT")
        .and_then(client)
        .map_or_else(crate::get_app_name, |c| c.display_name.to_owned())
}

/// Whether this is an Azoria client. RustDesk reads a server from the name of the executable,
/// so a renamed copy could send customers to the server of someone else.
#[cfg(windows)]
pub fn ignores_server_in_file_name() -> bool {
    option_env!("AZORIA_VARIANT").and_then(client).is_some()
}

/// The name to show the customer, or `None` outside the technician app.
pub fn technician_name() -> Option<String> {
    (option_env!("AZORIA_VARIANT") == Some("technician"))
        .then(|| name_or_default(&config::LocalConfig::get_option(TECHNICIAN_NAME)))
}

// Never falls back to the Windows account name, which the customer should not see.
fn name_or_default(name: &str) -> String {
    match name.trim() {
        "" => "Azoria technician".to_owned(),
        name => name.to_owned(),
    }
}

/// Whether a plain launch must open the installer, whatever the file is called:
/// browsers save a second download as `...-install (1).exe`.
#[cfg(windows)]
pub fn needs_install() -> bool {
    option_env!("AZORIA_VARIANT") == Some("technician")
        && !crate::platform::is_cur_exe_the_installed()
}

/// Whether to ask for administrator rights at startup. The app still opens without them.
#[cfg(windows)]
pub fn asks_for_admin() -> bool {
    option_env!("AZORIA_VARIANT") == Some("support")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_client_connects_one_way_only() {
        let has = |variant, direction| {
            let client = client(variant).unwrap();
            client.hard.contains(&("conn-type", direction))
        };
        assert!(has("support", "incoming"));
        assert!(has("technician", "outgoing"));
        assert!(client("").is_none());
    }

    #[test]
    fn customers_are_only_reachable_with_the_password() {
        for option in [
            (keys::OPTION_APPROVE_MODE, "password"),
            (keys::OPTION_ACCESS_MODE, "custom"),
            (keys::OPTION_ENABLE_CAMERA, "N"),
            (keys::OPTION_ENABLE_TUNNEL, "N"),
            (keys::OPTION_ENABLE_REMOTE_RESTART, "N"),
        ] {
            assert!(SUPPORT.options.contains(&option), "{option:?}");
        }
    }

    #[test]
    fn only_the_display_name_has_spaces() {
        for client in [&SUPPORT, &TECHNICIAN] {
            assert!(!client.app_name.contains(' '));
            assert_eq!(client.display_name.replace(' ', ""), client.app_name);
        }
    }

    #[test]
    fn customers_see_the_preferred_name_as_typed() {
        assert_eq!(name_or_default(" Sam de Silva "), "Sam de Silva");
        assert_eq!(name_or_default("  "), "Azoria technician");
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
