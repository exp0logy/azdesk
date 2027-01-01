# Azoria remote support apps

| App | For | What it does |
| --- | --- | --- |
| `Azoria Support.exe` | Customers | Shows an ID and a one-time password. Can only receive a connection, runs without installing. Asks for administrator rights when it opens, and still works with limits if they are refused. Has no settings screen, so a proxy cannot be entered in it. |
| `Azoria Technician Install.exe` | Azoria staff | Installs the connecting app: enter a customer's ID and password to connect. Nobody can connect to it, and it does not run without installing. It asks the technician for a preferred name, which the customer sees on connection. |

Both come from the same source. `AZORIA_VARIANT=support` or `technician` selects one at build time; with neither set, the app keeps RustDesk's name and behaviour (the Azoria colours and icons apply to every build). Their settings are in [`src/azoria.rs`](../src/azoria.rs). People see the names with spaces; the install folder, process and link names have none (`AzoriaSupport`, `AzoriaTechnician`).

## Set the server

Until this is done, both apps use RustDesk's public server, so don't hand them to customers.

1. Run a [RustDesk server](https://rustdesk.com/docs/en/self-host/) (`hbbs` and `hbbr`) on a host with a public DNS name.
2. In `src/azoria.rs`, set `SERVER` to that host name and `SERVER_PUBLIC_KEY` to the contents of `id_ed25519.pub`. The file `id_ed25519` is the private key: keep it on the server and never commit it.
3. Rebuild. The server is compiled in, so copies already handed out keep the old one.

## Build

Push to a branch under `azoria/`. The **Azoria Windows apps** workflow builds both, opens each one, and attaches the apps and screenshots to the run.

The apps are not code-signed, so Windows SmartScreen warns when a customer opens one. Signing them needs a code-signing certificate.

## Licence

RustDesk is licensed under the AGPL-3.0. Anyone given these apps must be able to get the source they were built from, so keep this fork public and up to date with what you ship.
