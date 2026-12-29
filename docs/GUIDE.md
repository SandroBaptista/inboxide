# Inboxide guide

**English** | [Português](GUIDE.pt-PT.md) | [README](README.md)

Inboxide receives test emails on your computer. It does not send email to the outside.

- [Install](#install)
- [Prepare Windows](#prepare-windows)
- [Start the app](#start-the-app)
- [Change the language](#change-the-language)
- [Send a test email](#send-a-test-email)
- [Connect a project](#connect-a-project)
- [View the email as on a phone](#view-the-email-as-on-a-phone)
- [View attachments](#view-attachments)
- [Get notifications](#get-notifications)
- [Close the window and exit](#close-the-window-and-exit)
- [Change the settings](#change-the-settings)
- [Troubleshooting](#troubleshooting)
- [Limits of this version](#limits-of-this-version)
- [Build on Linux](#build-on-linux)

## Install

The easiest way is to [download](README.md#download) the installer or the portable version. You do not need Rust.

- **Installer:** open `Inboxide-Setup.exe`. To update, [exit the app](#close-the-window-and-exit) and open the new installer. To remove it, use "Installed apps" in the Windows settings.
- **Portable:** extract the ZIP file and open `inboxide.exe`. To update, exit the app and replace the files.

Both versions save the settings in `%APPDATA%\inboxide`. Uninstalling keeps them.

The next two sections are for people who want to build the app from the source code.

## Prepare Windows

1. Install [Rust](https://rustup.rs) 1.98 or later. If you already have Rust, run `rustup update stable`.
2. Install the [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) with the "Desktop development with C++" workload.
3. Make sure that the WebView2 Runtime is installed. Windows 11 already includes it.

## Start the app

1. Open PowerShell in the project folder.
2. Run this command. The first build takes a few minutes.

```powershell
cargo run --release
```

The executable is in `target\release\inboxide.exe`.

Before you build again, [exit the app](#close-the-window-and-exit). While it is in the tray, Windows does not let you replace the executable.

### Create a shortcut

The executable does not need any other project files. Exit the app and run these commands in the project folder. They copy the executable and create a Start menu shortcut.

```powershell
cargo build --release
$folder = "$env:LOCALAPPDATA\Programs\Inboxide"
New-Item -ItemType Directory -Force $folder | Out-Null
Copy-Item target\release\inboxide.exe $folder -Force

$shortcut = (New-Object -ComObject WScript.Shell).CreateShortcut("$([Environment]::GetFolderPath('Programs'))\Inboxide.lnk")
$shortcut.TargetPath = "$folder\inboxide.exe"
$shortcut.Save()
```

To update, exit the app and run the same commands.

## Change the language

The app starts in Portuguese. Click "Definições" at the bottom of the side menu. Then, in "Idioma", choose "English".

## Send a test email

1. Click "Tests" at the bottom of the side menu.
2. Click "Send" next to a sample, or "Send all".
3. Click "View" to open the received message.

The samples go through the app's SMTP server. Their content is in Portuguese.

## Connect a project

Click "Connect projects" at the bottom of the side menu. The page shows the right text for Laravel, Symfony, Django, Rails, Node.js, Spring Boot, .NET and Rust. Use the button to copy the text.

| Field | Value |
| --- | --- |
| Server | `127.0.0.1` |
| Port | `1025` |
| TLS | Off |
| User name and password | Any value, or none |

**Docker Desktop:** use the server `host.docker.internal`.

**WSL 2:** turn on mirrored mode, which needs Windows 11 22H2 or later. In the `.wslconfig` file, write these lines. Then run `wsl --shutdown`.

```ini
[wsl2]
networkingMode=mirrored
```

## View the email as on a phone

In the "HTML" tab, click "View as phone". The email appears 375 px wide and uses the styles that you set for small screens. To go back, click "View as desktop".

## View attachments

1. Open the message.
2. Click the "Attachments" tab.
3. Click the attachment. Its content appears below the list.

| Type | What you see |
| --- | --- |
| PDF | One page at a time. Use the arrows to change the page and the magnifiers to change the size. |
| Image | PNG, JPEG, GIF, WebP, AVIF, BMP, ICO and SVG. |
| Text | TXT, LOG, CSV, JSON, XML, HTML (source), EML and others. Shows the first 200 kB. |

## Get notifications

On Windows, the app shows a notification when an email arrives and the window is not in front. Click the notification to open the message. If several emails arrive in a row, you get a single notification.

To try it, open "Settings" and click "Show example".

## Close the window and exit

On Windows, when you close the window, the app leaves the taskbar and stays in the system tray, next to the clock. It keeps receiving emails and showing notifications.

- To open the window, click the icon. You can also open Inboxide again from the shortcut.
- To exit, right-click the icon and choose "Exit". The messages disappear.
- If you do not see the icon, click the arrow next to the clock.

If you want the app to end when you close the window, turn off "Keep running in the system tray" in the settings.

## Change the settings

Click "Settings" at the bottom of the side menu. The app saves each choice immediately. For the port, click "Apply".

| Setting | Values |
| --- | --- |
| SMTP port | From 1 to 65535. The server restarts on the new port and the received messages stay in the list. |
| Messages to keep | 100, 500, 1000 or 5000. |
| Keep running in the system tray | On, unless you turn it off. |
| Language | Portuguese or English. |
| Theme | Same as system, light or dark. |
| Accent color | No color, or one of the 17 Tailwind CSS colors, from Red to Rose. |
| Base tone | Neutral, Slate, Gray, Zinc, Stone, Mauve, Olive, Mist or Taupe. |
| Notifications | On, unless you turn them off. |
| Load remote content | Off, unless you turn it on. |

The "About" section, at the end of the page, shows the version, the license and the credits. In the installer and portable versions, the "View licenses" button opens the third-party licenses.

You can also set the port at startup, with `--porta` or with the `INBOXIDE_PORT` variable. That port takes priority during the session.

```powershell
cargo run --release -- --porta 2525
```

The settings are in `%APPDATA%\inboxide\definicoes.json`. To restore the defaults, exit the app and delete this file. If the folder `%APPDATA%\local-mailserver` exists, from the app's previous name, delete it too.

## Troubleshooting

**"Could not open port 1025".** Another program uses the port. Close that program and click "Try again", or choose another port in the settings.

**The email from your project does not appear.** Make sure that Inboxide is open and that the status bar shows "SMTP on 127.0.0.1:1025". Send a sample from the "Tests" page. If the sample arrives, check the server, port and TLS settings in your project.

**Notifications do not appear.** Click "Show example" in the settings. If nothing appears, check in the Windows settings that Inboxide notifications are on and that "Do not disturb" is off. When the Inboxide window is in front, new emails do not show a notification.

**The images in the email do not appear.** Remote images stay blocked until you click "Load".

## Limits of this version

- Messages are kept in memory only. They disappear when you exit the app.
- Each message can have up to 25 MB.
- The app shows attachments but does not save them to disk.
- The app does not open password-protected PDFs. You cannot select the text of a PDF.
- Links inside the HTML do not open. Use the "Links" tab.

## Build on Linux

On Ubuntu 24.04, install these libraries. Then use the same `cargo` commands.

```bash
sudo apt install build-essential pkg-config libwebkit2gtk-4.1-dev libxdo-dev libayatana-appindicator3-dev librsvg2-dev
```
