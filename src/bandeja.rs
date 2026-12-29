//! Ícone na bandeja do sistema, para continuar a receber com a janela fechada. Só existe em Windows.

use std::{error::Error, rc::Rc};

use dioxus::{
    desktop::{
        WindowCloseBehaviour,
        trayicon::{
            Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent,
            menu::{Menu, MenuEvent, MenuItem},
        },
        use_muda_event_handler, use_tray_icon_event_handler, use_tray_menu_event_handler, window,
    },
    prelude::*,
};
use dioxus_i18n::t;

use crate::preferencias::Preferencias;

pub const DISPONIVEL: bool = cfg!(windows);

const ABRIR: &str = "abrir";
const SAIR: &str = "sair";

struct Bandeja {
    icone: TrayIcon,
    abrir: MenuItem,
    sair: MenuItem,
}

pub fn usar_bandeja(preferencias: Preferencias) {
    let bandeja = use_hook(|| {
        // O Dioxus espera que a página desenhe cada alteração antes de continuar. Uma janela
        // escondida pode não desenhar, e isso parava as notificações. Assim, não espera.
        let _ = window()
            .webview
            .evaluate_script("window.interpreter.headless = true");
        if !DISPONIVEL {
            return None;
        }
        Bandeja::criar().ok().map(Rc::new)
    });

    use_effect(move || {
        // Sem ícone não havia como voltar à janela, por isso fechar termina a aplicação.
        let mut ao_fechar = WindowCloseBehaviour::WindowCloses;
        if let Some(bandeja) = &bandeja {
            let ativa = preferencias.valor.read().bandeja;
            bandeja.abrir.set_text(t!("bandeja-abrir"));
            bandeja.sair.set_text(t!("bandeja-sair"));
            if bandeja.icone.set_visible(ativa).is_ok() && ativa {
                ao_fechar = WindowCloseBehaviour::WindowHides;
            }
        }
        window().set_close_behavior(ao_fechar);
    });

    use_tray_icon_event_handler(|evento| {
        if let TrayIconEvent::Click {
            button: MouseButton::Left,
            button_state: MouseButtonState::Up,
            ..
        } = evento
        {
            mostrar_janela();
        }
    });
    // No Dioxus 0.7.10, os cliques neste menu chegam como os de um menu da janela.
    // O outro evento fica para quando isso for corrigido.
    use_muda_event_handler(escolher);
    use_tray_menu_event_handler(escolher);
}

/// Mostra a janela, mesmo que esteja escondida ou minimizada.
pub fn mostrar_janela() {
    let janela = window();
    janela.set_visible(true);
    janela.set_minimized(false);
    janela.set_focus();
}

fn escolher(evento: &MenuEvent) {
    if evento.id() == ABRIR {
        mostrar_janela();
    } else if evento.id() == SAIR {
        let janela = window();
        janela.set_close_behavior(WindowCloseBehaviour::WindowCloses);
        janela.close();
    }
}

impl Bandeja {
    fn criar() -> Result<Self, Box<dyn Error>> {
        let abrir = MenuItem::with_id(ABRIR, "", true, None);
        let sair = MenuItem::with_id(SAIR, "", true, None);
        let menu = Menu::with_items(&[&abrir, &sair])?;
        let icone = TrayIconBuilder::new()
            .with_tooltip("Inboxide")
            .with_icon(icone()?)
            .with_menu(Box::new(menu))
            .with_menu_on_left_click(false)
            .build()?;
        Ok(Self { icone, abrir, sair })
    }
}

/// O ícone do executável, no tamanho que a bandeja usa.
#[cfg(windows)]
fn icone() -> Result<Icon, Box<dyn Error>> {
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_CXSMICON};

    // SAFETY: a função só recebe um número e devolve outro.
    let lado = unsafe { GetSystemMetrics(SM_CXSMICON) }.unsigned_abs();
    Ok(Icon::from_resource(32512, Some((lado, lado)))?)
}

#[cfg(not(windows))]
fn icone() -> Result<Icon, Box<dyn Error>> {
    Err("Só disponível em Windows".into())
}
